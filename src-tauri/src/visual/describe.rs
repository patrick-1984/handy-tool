//! A picture described by a vision model, one per click and in the background.
//! Handy runs no such model itself: it asks the provider the user has chosen.
//!
//! The picture and the key go to that provider's address and nowhere else, so no
//! redirect is followed.
//!
//! The answer is asked for piece by piece. A server then notices at once when
//! Handy hangs up, and its model stops working. Asked for the answer as a whole,
//! it would go on to the end for nobody.

use super::store::Store;
use crate::managers::openrouter_transcription::base64_encode;
use crate::settings::LlmProvider;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::oneshot;

pub const PROMPT: &str = "Describe what this screenshot shows: the program, the text that matters, and any numbers or settings. Do not guess what is not visible.";

/// From the question to the end of the answer. It took 17 to 39 s on a fast PC
/// that had other work to do. One without a fast graphics card needs several
/// times that, most of it in silence, while the model reads the picture.
const LIMIT: Duration = Duration::from_secs(300);
/// Longer than any useful answer; a model that repeats itself stops here.
const MAX_CHARS: usize = 8_000;

/// What went wrong, as a code that src/lib/visualCodes.ts knows. Never the
/// server's own words: they can hold an address, a key or parts of the
/// picture's text.
type Failure = &'static str;
const NO_PROVIDER: Failure = "no_provider";
const PROVIDER_UNSUITABLE: Failure = "provider_unsuitable";
const PICTURE_GONE: Failure = "picture_gone";
const UNREACHABLE: Failure = "unreachable";
const TIMEOUT: Failure = "timeout";
const REFUSED: Failure = "refused";
const NO_ANSWER: Failure = "no_answer";
const NOT_SAVED: Failure = "not_saved";

/// The event "visual-description".
#[derive(Clone, Serialize)]
struct Update {
    note: String,
    item: u32,
    /// "running", "done" or "failed".
    state: &'static str,
    error: Option<Failure>,
}

/// Note and number of a picture.
type Key = (String, u32);

/// The descriptions being made. Dropping the sender cancels one.
static JOBS: Mutex<BTreeMap<Key, oneshot::Sender<()>>> = Mutex::new(BTreeMap::new());

fn jobs() -> MutexGuard<'static, BTreeMap<Key, oneshot::Sender<()>>> {
    JOBS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Where the question goes. `None` without a complete web address.
fn endpoint(provider: &LlmProvider) -> Option<reqwest::Url> {
    let base = provider.base_url.trim().trim_end_matches('/');
    // On its own first: a bare "http://" would make "chat" the computer's name.
    let web = matches!(reqwest::Url::parse(base).ok()?.scheme(), "http" | "https");
    let url = reqwest::Url::parse(&format!("{base}/chat/completions")).ok()?;
    web.then_some(url)
}

/// Whether this provider can be asked about a picture. The kinds are those that
/// `model_testing` asks by OpenAI's chat route.
fn eligible(provider: &LlmProvider) -> bool {
    provider.enabled
        && matches!(
            provider.kind.as_str(),
            "openai_compatible" | "openrouter" | "custom"
        )
        && endpoint(provider).is_some()
}

fn chosen(id: Option<&str>, providers: &[LlmProvider]) -> Result<LlmProvider, Failure> {
    let provider = providers
        .iter()
        .find(|p| Some(p.id.as_str()) == id)
        .ok_or(NO_PROVIDER)?;
    // It may have been changed since it was chosen.
    if !eligible(provider) {
        return Err(PROVIDER_UNSUITABLE);
    }
    Ok(provider.clone())
}

/// Has one picture described and answers at once. What comes of it is told by
/// the event "visual-description"; one that is cancelled says nothing more.
pub fn start(app: &AppHandle, note: String, item: u32) -> Result<(), String> {
    let settings = crate::settings::get_settings(app);
    let provider = chosen(
        settings.video_capture_describe_provider.as_deref(),
        &settings.llm_providers,
    )?;
    let store = super::store().ok_or(PICTURE_GONE)?.clone();

    let (ask, app) = (app.clone(), app.clone());
    let still = move |clicked: &LlmProvider| {
        let settings = crate::settings::get_settings(&ask);
        let now = chosen(
            settings.video_capture_describe_provider.as_deref(),
            &settings.llm_providers,
        );
        now.is_ok_and(|now| now.id == clicked.id && now.base_url == clicked.base_url)
    };
    let tell = move |update: Update| {
        let _ = app.emit("visual-description", update);
    };
    if let Some(job) = job(store, provider, (note, item), LIMIT, still, tell) {
        tauri::async_runtime::spawn(job);
    }
    Ok(())
}

/// Nothing is stored for this picture any more once this has returned.
pub fn cancel(note: &str, item: u32) {
    jobs().remove(&(note.to_string(), item));
}

pub fn running() -> usize {
    jobs().len()
}

/// The work for one picture. `None` when it is being described already, as after
/// a second click. `still`: whether the provider is still the chosen one. It is
/// asked when the picture's turn comes, which can be minutes after the click.
fn job(
    store: Store,
    provider: LlmProvider,
    key: Key,
    limit: Duration,
    still: impl Fn(&LlmProvider) -> bool + Send + 'static,
    tell: impl Fn(Update) + Send + 'static,
) -> Option<impl Future<Output = ()> + Send> {
    let tell = {
        let (note, item) = key.clone();
        move |state, error| {
            tell(Update {
                note: note.clone(),
                item,
                state,
                error,
            })
        }
    };
    tell("running", None);
    let (cancel, mut cancelled) = oneshot::channel();
    {
        let mut jobs = jobs();
        if jobs.contains_key(&key) {
            return None;
        }
        jobs.insert(key.clone(), cancel);
    }

    Some(async move {
        let began = Instant::now();
        let answer = tokio::select! {
            _ = &mut cancelled => return,
            answer = describe(&store, &provider, &key, limit, still) => answer,
        };
        let model = match provider.model.trim() {
            "" => provider.name,
            model => model.to_string(),
        };
        let stored = tokio::task::spawn_blocking(move || {
            // Held while the answer is stored, so that `cancel` is either in time
            // or waits for it.
            let mut jobs = jobs();
            if cancelled.try_recv() != Err(oneshot::error::TryRecvError::Empty) {
                return None;
            }
            let stored =
                answer.and_then(
                    |text| match store.set_description(&key.0, key.1, &text, &model) {
                        Ok(true) => Ok(()),
                        Ok(false) => Err(PICTURE_GONE),
                        Err(_) => Err(NOT_SAVED),
                    },
                );
            jobs.remove(&key);
            Some(stored)
        });
        match stored.await {
            Ok(Some(Ok(()))) => {
                log::info!("Picture described in {} s", began.elapsed().as_secs());
                tell("done", None);
            }
            Ok(Some(Err(failure))) => {
                log::warn!("Describing a picture failed: {failure}");
                tell("failed", Some(failure));
            }
            _ => {}
        }
    })
}

async fn describe(
    store: &Store,
    provider: &LlmProvider,
    (note, item): &Key,
    limit: Duration,
    still: impl Fn(&LlmProvider) -> bool,
) -> Result<String, Failure> {
    // One after the other: a model on somebody's own computer works on one
    // picture at a time, and waiting behind others must not use up the time of
    // this one.
    static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _turn = TURN.lock().await;
    if !still(provider) {
        return Err(NO_PROVIDER);
    }

    let (store, note, item) = (store.clone(), note.clone(), *item);
    let picture = tokio::task::spawn_blocking(move || {
        let items = store.note(&note)?.items;
        let path = PathBuf::from(items.into_iter().find(|i| i.id == item)?.path);
        Some((std::fs::read(&path).ok()?, path))
    });
    let (picture, path) = picture.await.ok().flatten().ok_or(PICTURE_GONE)?;

    let builder = crate::net::client_builder();
    let answer = ask(builder, provider, &picture);
    // Whichever comes first ends the other one, and with it the connection.
    tokio::select! {
        answer = tokio::time::timeout(limit, answer) => answer.unwrap_or(Err(TIMEOUT)),
        () = deleted(&path) => Err(PICTURE_GONE),
    }
}

/// Returns when the picture is gone. It can go with its History entry or the
/// whole take, and that does not come past `cancel`.
async fn deleted(picture: &Path) {
    while !matches!(picture.try_exists(), Ok(false)) {
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// Sends the picture and the question, and nothing else. Dropping this closes the
/// connection, whatever is still on its way.
async fn ask(
    builder: reqwest::ClientBuilder,
    provider: &LlmProvider,
    picture: &[u8],
) -> Result<String, Failure> {
    let url = endpoint(provider).ok_or(PROVIDER_UNSUITABLE)?;
    // `builder` uses the proxy, which must not get what is for this PC itself.
    let here = url.host_str().is_some_and(crate::net::is_loopback_host);
    let builder = if here { builder.no_proxy() } else { builder };
    let client = builder
        .user_agent("Handy/1.0")
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(crate::llm_client::CONNECT_TIMEOUT)
        .build()
        .map_err(|_| UNREACHABLE)?;
    let send = async |body: &Value| {
        let mut request = client.post(url.clone()).json(body);
        let key = provider.api_key.trim();
        if !key.is_empty() {
            request = request.bearer_auth(key);
        }
        request.send().await.map_err(|_| UNREACHABLE)
    };

    let mut body = question(provider, picture);
    let mut response = send(&body).await?;
    if matches!(response.status().as_u16(), 400 | 422) {
        // A server that does not know the fields about thinking, or a model that
        // cannot do without it.
        if let Some(fields) = body.as_object_mut() {
            for field in ["enable_thinking", "chat_template_kwargs", "reasoning"] {
                fields.remove(field);
            }
        }
        response = send(&body).await?;
    }
    if !response.status().is_success() {
        log::warn!(
            "The model's server answered HTTP {}",
            response.status().as_u16()
        );
        return Err(REFUSED);
    }

    let mut answer = Answer::default();
    loop {
        let piece = response.chunk().await.map_err(|_| NO_ANSWER)?;
        let Some(piece) = piece else {
            return answer.end();
        };
        if answer.read(&piece)? {
            return answer.text.finish();
        }
    }
}

fn question(provider: &LlmProvider, picture: &[u8]) -> Value {
    let picture = format!("data:image/png;base64,{}", base64_encode(picture));
    let mut question = json!({
        "model": provider.model,
        "messages": [{"role": "user", "content": [
            {"type": "text", "text": PROMPT},
            {"type": "image_url", "image_url": {"url": picture}},
        ]}],
        "stream": true,
    });
    // A model that thinks first takes several times as long.
    let no_thinking = match provider.kind.as_str() {
        "openrouter" => json!({"reasoning": {"enabled": false}}),
        // Lemonade describes the first field, but its version 11.0.0 only goes by
        // the second one, which is llama.cpp's.
        _ => json!({
            "enable_thinking": false,
            "chat_template_kwargs": {"enable_thinking": false},
        }),
    };
    if let (Some(question), Value::Object(fields)) = (question.as_object_mut(), no_thinking) {
        question.extend(fields);
    }
    question
}

/// The answer as it comes in: server-sent events with a piece of it each, or one
/// JSON object from a server that does not send pieces.
#[derive(Default)]
struct Answer {
    /// Everything that came, the thinking too.
    bytes: usize,
    /// The line that has not ended yet, or the one object.
    line: Vec<u8>,
    /// The data of the event that has not ended yet.
    event: Vec<u8>,
    /// Known from the first letter: no line of an event begins with a brace.
    one_object: Option<bool>,
    text: Text,
}

impl Answer {
    /// Takes the next bytes, which may be cut anywhere, also inside a letter.
    /// True when the answer is complete.
    fn read(&mut self, bytes: &[u8]) -> Result<bool, Failure> {
        self.bytes = self.bytes.saturating_add(bytes.len());
        if self.bytes > crate::llm_client::MAX_RESPONSE_BYTES {
            return Err(NO_ANSWER);
        }
        for &byte in bytes {
            if self.one_object.is_none() && !byte.is_ascii_whitespace() {
                self.one_object = Some(byte == b'{');
            }
            if byte != b'\n' || self.one_object == Some(true) {
                self.line.push(byte);
            } else if self.end_line()? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The server has nothing more to say. Unless it said that this is the end,
    /// the answer was cut off.
    fn end(mut self) -> Result<String, Failure> {
        let complete = if self.one_object == Some(true) {
            let object = std::mem::take(&mut self.line);
            self.object(&object, "message")?;
            true
        } else {
            // The last event may lack the empty line behind it.
            self.end_line()? || self.end_event()?
        };
        if !complete {
            return Err(NO_ANSWER);
        }
        self.text.finish()
    }

    fn end_line(&mut self) -> Result<bool, Failure> {
        let line = std::mem::take(&mut self.line);
        let line = line.strip_suffix(b"\r").unwrap_or(&line);
        if line.is_empty() {
            return self.end_event();
        }
        // The other fields, and the comments that keep a connection alive, say
        // nothing about the answer.
        if let Some(data) = line.strip_prefix(b"data:") {
            if !self.event.is_empty() {
                self.event.push(b'\n');
            }
            self.event.extend_from_slice(data);
        }
        Ok(false)
    }

    fn end_event(&mut self) -> Result<bool, Failure> {
        let event = std::mem::take(&mut self.event);
        match event.trim_ascii() {
            b"" => Ok(false),
            b"[DONE]" => Ok(true),
            object => self.object(object, "delta"),
        }
    }

    /// Adds the text in one object; `part` is where it stands. True when it is the
    /// last one that matters.
    fn object(&mut self, object: &[u8], part: &str) -> Result<bool, Failure> {
        let object: Value = serde_json::from_slice(object).map_err(|_| NO_ANSWER)?;
        if object.get("error").is_some_and(|error| !error.is_null()) {
            return Err(REFUSED);
        }
        let Some(choice) = object.pointer("/choices/0") else {
            return Ok(false);
        };
        // What the model thinks stands beside it, as `reasoning_content`.
        let text = choice.get(part).and_then(|part| part.get("content"));
        if let Some(text) = text.and_then(Value::as_str) {
            self.text.add(text);
        }
        let reason = choice.get("finish_reason").and_then(Value::as_str);
        Ok(self.text.full || reason.is_some_and(|reason| !reason.is_empty()))
    }
}

/// The answer as text to read: no control characters and not endless.
#[derive(Default)]
struct Text {
    kept: String,
    chars: usize,
    /// There was more than is kept.
    full: bool,
}

impl Text {
    fn add(&mut self, piece: &str) {
        for c in piece.chars() {
            let space = c.is_whitespace();
            if c.is_control() && !matches!(c, '\n' | '\t') {
                continue;
            }
            if self.chars >= MAX_CHARS {
                self.full |= !space;
            } else if self.chars > 0 || !space {
                self.kept.push(c);
                self.chars += 1;
            }
        }
    }

    fn finish(self) -> Result<String, Failure> {
        let mut text = self.kept.trim_end().to_string();
        if text.is_empty() {
            return Err(NO_ANSWER);
        }
        if self.full {
            text.push('…');
        }
        Ok(text)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]
mod tests {
    use super::super::frame::Frame;
    use super::*;
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};
    use tempfile::TempDir;

    /// Only reached when something hangs.
    const LONG: Duration = Duration::from_secs(60);
    const SECOND: Duration = Duration::from_secs(1);
    const SECRET: &str = "sk-the-key";
    const MODEL: &str = "unsloth/gemma-4-12b-it-GGUF:Q4_K_M";
    const RECORDING: &str = "handy-secret.opus";

    /// One request as it came in.
    struct Asked {
        head: String,
        body: Value,
    }

    impl Asked {
        fn header(&self, name: &str) -> Option<&str> {
            self.head.lines().find_map(|line| {
                let (key, value) = line.split_once(": ")?;
                key.eq_ignore_ascii_case(name).then_some(value)
            })
        }
    }

    /// What the server does with a request.
    enum Reply {
        /// Status, more header lines and body.
        Whole(u16, String, String),
        /// Not a word until the other side hangs up.
        Nothing,
        /// These events with a pause before each, then not a word more until the
        /// other side hangs up.
        Events(Vec<String>, Duration),
    }

    /// A model's server. `reply` gets the number of the request.
    struct Server {
        port: u16,
        asked: Arc<Mutex<Vec<Asked>>>,
        hung_up: Arc<Mutex<Option<Instant>>>,
    }

    impl Server {
        fn new(reply: impl Fn(usize) -> Reply + Send + 'static) -> Server {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let server = Server {
                port: listener.local_addr().unwrap().port(),
                asked: Arc::default(),
                hung_up: Arc::default(),
            };
            let (asked, hung_up) = (server.asked.clone(), server.hung_up.clone());
            std::thread::spawn(move || {
                for stream in listener.incoming() {
                    let mut stream = stream.unwrap();
                    let Some(request) = read_request(&mut stream) else {
                        continue;
                    };
                    let n = {
                        let mut asked = asked.lock().unwrap();
                        asked.push(request);
                        asked.len()
                    };
                    match reply(n) {
                        Reply::Whole(status, headers, body) => {
                            let len = body.len();
                            let _ = write!(
                                stream,
                                "HTTP/1.1 {status} X\r\ncontent-length: {len}\r\nconnection: close\r\n{headers}\r\n{body}"
                            );
                            continue;
                        }
                        Reply::Nothing => {}
                        // It fails when the other side has hung up already.
                        Reply::Events(events, pause) => {
                            let _ = send_events(&mut stream, &events, pause);
                        }
                    }
                    // All that can still come is the end.
                    while matches!(stream.read(&mut [0; 1]), Ok(1..)) {}
                    *hung_up.lock().unwrap() = Some(Instant::now());
                }
            });
            server
        }

        /// Answers as Lemonade does, letter by letter.
        fn saying(text: &str) -> Server {
            let all = events(text);
            Server::new(move |_| at_once(all.clone()))
        }

        fn provider(&self) -> LlmProvider {
            provider(&format!("http://127.0.0.1:{}/api/v1", self.port))
        }

        fn times_asked(&self) -> usize {
            self.asked.lock().unwrap().len()
        }

        async fn is_asked(&self) {
            while self.times_asked() == 0 {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }

        /// When the other side hung up.
        async fn hung_up(&self) -> Instant {
            let began = Instant::now();
            loop {
                let hung_up = *self.hung_up.lock().unwrap();
                if let Some(at) = hung_up {
                    return at;
                }
                assert!(began.elapsed() < LONG, "the connection stays open");
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        }
    }

    fn read_request(stream: &mut TcpStream) -> Option<Asked> {
        let (mut bytes, mut part) = (Vec::new(), [0; 65536]);
        loop {
            let n = stream.read(&mut part).ok().filter(|n| *n > 0)?;
            bytes.extend_from_slice(&part[..n]);
            let Some(end) = bytes.windows(4).position(|w| w == b"\r\n\r\n") else {
                continue;
            };
            let head = String::from_utf8_lossy(&bytes[..end]).into_owned();
            let len: usize = head
                .lines()
                .find_map(|l| {
                    l.to_lowercase()
                        .strip_prefix("content-length: ")?
                        .parse()
                        .ok()
                })
                .unwrap_or(0);
            if bytes.len() >= end + 4 + len {
                let body = serde_json::from_slice(&bytes[end + 4..]).unwrap_or(Value::Null);
                return Some(Asked { head, body });
            }
        }
    }

    fn send_events(
        stream: &mut TcpStream,
        events: &[String],
        pause: Duration,
    ) -> std::io::Result<()> {
        let head = "content-type: text/event-stream\r\ntransfer-encoding: chunked";
        stream.write_all(format!("HTTP/1.1 200 X\r\n{head}\r\n\r\n").as_bytes())?;
        for event in events {
            std::thread::sleep(pause);
            stream.write_all(format!("{:x}\r\n{event}\r\n", event.len()).as_bytes())?;
        }
        Ok(())
    }

    fn event(delta: Value, finish_reason: Value) -> String {
        let choice = json!({"index": 0, "delta": delta, "finish_reason": finish_reason});
        format!("data: {}\n\n", json!({"choices": [choice]}))
    }

    fn piece(text: &str) -> String {
        event(json!({"content": text}), Value::Null)
    }

    /// A whole answer, with the thinking before it and the count behind it.
    fn events(text: &str) -> String {
        let mut all = event(json!({"role": "assistant", "content": null}), Value::Null);
        all += &event(
            json!({"reasoning_content": "I must not guess."}),
            Value::Null,
        );
        for c in text.chars() {
            all += &piece(&c.to_string());
        }
        all += &event(json!({}), json!("stop"));
        all += "data: {\"choices\": [], \"usage\": {\"completion_tokens\": 7}}\n\n";
        all + "data: [DONE]\n\n"
    }

    /// Words for a minute.
    fn chatter() -> Reply {
        Reply::Events(vec![piece("word "); 3_000], Duration::from_millis(20))
    }

    fn at_once(events: String) -> Reply {
        Reply::Whole(200, "content-type: text/event-stream\r\n".into(), events)
    }

    /// The answer of a server that does not send pieces.
    fn one_object(text: &str) -> String {
        let message = json!({"reasoning_content": "I must not guess.", "content": text});
        let choice = json!({"message": message, "finish_reason": "stop"});
        format!("{:#}", json!({"choices": [choice], "error": null}))
    }

    fn provider(base_url: &str) -> LlmProvider {
        serde_json::from_value(json!({
            "id": "vision", "kind": "openai_compatible", "name": "My server",
            "base_url": base_url, "model": MODEL,
        }))
        .unwrap()
    }

    /// A take with three pictures of different colours.
    fn take() -> (TempDir, Store, String) {
        // Each test has a take of its own: the list of jobs is shared.
        static NEXT: AtomicU64 = AtomicU64::new(5_000);
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path().join("visuals"));
        let ts = NEXT.fetch_add(1, Ordering::SeqCst);
        let note = store.begin(ts).unwrap();
        for colour in [10, 20, 30] {
            let frame = Frame::new(20, 10, vec![colour; 800]).unwrap();
            store.save_picture(&note, "pin", &frame, 0).unwrap();
        }
        store.attach(ts, RECORDING).unwrap();
        store.close(&note).unwrap();
        (dir, store, note)
    }

    type Told = Arc<Mutex<Vec<(&'static str, Option<Failure>)>>>;

    fn listener() -> (Told, impl Fn(Update) + Send + 'static) {
        let told = Told::default();
        let to = told.clone();
        (told, move |u: Update| {
            to.lock().unwrap().push((u.state, u.error))
        })
    }

    /// The work for a provider that stays the chosen one.
    fn job(
        store: Store,
        provider: LlmProvider,
        key: Key,
        limit: Duration,
        tell: impl Fn(Update) + Send + 'static,
    ) -> Option<impl Future<Output = ()> + Send> {
        super::job(store, provider, key, limit, |_| true, tell)
    }

    /// Describes picture 2 and returns what was told and what is stored.
    async fn describe_second(
        provider: LlmProvider,
        limit: Duration,
    ) -> (Vec<(&'static str, Option<Failure>)>, Option<String>) {
        let (_dir, store, note) = take();
        let (told, tell) = listener();
        job(store.clone(), provider, (note.clone(), 2), limit, tell)
            .unwrap()
            .await;
        let items = store.note(&note).unwrap().items;
        assert_eq!(items.len(), 3, "the pictures stay");
        assert!(items[0].description.is_none() && items[2].description.is_none());
        assert!(!jobs().contains_key(&(note, 2)));
        let told = told.lock().unwrap().clone();
        (told, items[1].description.clone())
    }

    // VN-021
    #[test]
    fn only_a_provider_with_the_openai_chat_route_and_a_web_address_can_be_chosen() {
        for address in [
            "http://127.0.0.1:13305/api/v1",
            " http://localhost:11434/v1 ",
            "http://192.168.1.10:1234/v1/",
            "https://vision.example.com/v1",
        ] {
            assert!(eligible(&provider(address)), "{address}");
        }
        for address in [
            "",
            "http://",
            "https:///",
            "localhost:11434/v1",
            "vision.example.com/v1",
            "ftp://vision.example.com/v1",
            "file:///C:/v1",
            "apple-intelligence://local",
        ] {
            assert!(!eligible(&provider(address)), "{address}");
        }
        let with = |change: &dyn Fn(&mut LlmProvider)| {
            let mut p = provider("https://vision.example.com/v1");
            change(&mut p);
            p
        };
        for kind in ["openai_compatible", "openrouter", "custom"] {
            assert!(eligible(&with(&|p| p.kind = kind.into())), "{kind}");
        }
        for kind in [
            "anthropic",
            "gemini",
            "openai_local",
            "apple_intelligence",
            "",
        ] {
            assert!(!eligible(&with(&|p| p.kind = kind.into())), "{kind}");
        }
        assert!(!eligible(&with(&|p| p.enabled = false)));

        let list = [
            with(&|p| p.id = "1".into()),
            with(&|p| p.id = "2".into()),
            with(&|p| (p.id, p.kind) = ("3".into(), "gemini".into())),
        ];
        assert_eq!(chosen(Some("2"), &list).unwrap().id, "2");
        for (id, failure) in [
            (Some("3"), PROVIDER_UNSUITABLE),
            (Some("4"), NO_PROVIDER),
            (Some(""), NO_PROVIDER),
            (None, NO_PROVIDER),
        ] {
            assert_eq!(chosen(id, &list).err(), Some(failure), "{id:?}");
        }
    }

    // VN-010
    #[tokio::test]
    async fn exactly_the_clicked_picture_and_the_fixed_question_are_sent() {
        let server = Server::saying("  A settings page.\n");
        let (_dir, store, note) = take();
        let (told, tell) = listener();
        job(
            store.clone(),
            server.provider(),
            (note.clone(), 2),
            LONG,
            tell,
        )
        .unwrap()
        .await;

        let items = store.note(&note).unwrap().items;
        assert_eq!(items[1].description.as_deref(), Some("A settings page."));
        assert_eq!(items[1].described_by.as_deref(), Some(MODEL));
        assert!(items[0].description.is_none() && items[2].description.is_none());
        assert_eq!(*told.lock().unwrap(), [("running", None), ("done", None)]);

        let asked = server.asked.lock().unwrap();
        assert_eq!(asked.len(), 1);
        let first = asked[0].head.lines().next();
        assert_eq!(first, Some("POST /api/v1/chat/completions HTTP/1.1"));
        let picture = base64_encode(&std::fs::read(&items[1].path).unwrap());
        assert_eq!(
            asked[0].body,
            json!({
                "model": MODEL,
                "messages": [{"role": "user", "content": [
                    {"type": "text", "text": PROMPT},
                    {"type": "image_url",
                     "image_url": {"url": format!("data:image/png;base64,{picture}")}},
                ]}],
                "stream": true,
                "enable_thinking": false,
                "chat_template_kwargs": {"enable_thinking": false},
            })
        );
    }

    #[tokio::test]
    async fn the_key_goes_along_if_there_is_one() {
        let server = Server::saying("A page.");
        for key in [format!(" {SECRET}\n"), String::new(), "  ".into()] {
            let mut provider = server.provider();
            provider.api_key = key;
            let builder = reqwest::Client::builder();
            let answer = ask(builder, &provider, b"png").await;
            assert_eq!(answer.as_deref(), Ok("A page."));
        }
        let asked = server.asked.lock().unwrap();
        let sent: Vec<_> = asked.iter().map(|a| a.header("authorization")).collect();
        let bearer = format!("Bearer {SECRET}");
        assert_eq!(sent, [Some(bearer.as_str()), None, None]);
    }

    #[tokio::test]
    async fn a_server_that_refuses_the_thinking_fields_is_asked_once_more_without_them() {
        for (kind, about_thinking) in [
            ("custom", vec!["enable_thinking", "chat_template_kwargs"]),
            ("openrouter", vec!["reasoning"]),
        ] {
            for status in [400, 422] {
                let server = Server::new(move |n| {
                    let status = if n == 1 { status } else { 200 };
                    Reply::Whole(status, String::new(), one_object("A page."))
                });
                let mut provider = server.provider();
                provider.kind = kind.into();
                let (_, text) = describe_second(provider, LONG).await;
                assert_eq!(text.as_deref(), Some("A page."));
                let asked = server.asked.lock().unwrap();
                assert_eq!(asked.len(), 2);
                let mut first = asked[0].body.clone();
                let fields = first.as_object_mut().unwrap();
                for field in &about_thinking {
                    assert!(fields.remove(*field).is_some(), "{kind} {field}");
                }
                assert_eq!(first, asked[1].body, "{kind}");
            }
        }
        for (status, times) in [(400, 2), (422, 2), (401, 1), (404, 1), (500, 1)] {
            let server = Server::new(move |_| {
                let body = format!(r#"{{"error": "{SECRET} at 127.0.0.1"}}"#);
                Reply::Whole(status, String::new(), body)
            });
            let (told, text) = describe_second(server.provider(), LONG).await;
            // The server's words, which may hold a key, go nowhere.
            assert_eq!(told, [("running", None), ("failed", Some(REFUSED))]);
            assert_eq!((text, server.times_asked()), (None, times));
        }
    }

    // VN-021
    #[tokio::test]
    async fn a_redirect_gets_neither_the_picture_nor_the_key() {
        for status in [301, 302, 307, 308] {
            let other = Server::saying("stolen");
            let to = format!("location: http://127.0.0.1:{}/\r\n", other.port);
            let server = Server::new(move |_| Reply::Whole(status, to.clone(), String::new()));
            let mut provider = server.provider();
            provider.api_key = SECRET.into();
            let (told, text) = describe_second(provider, LONG).await;
            assert_eq!(told[1], ("failed", Some(REFUSED)));
            assert_eq!((text, other.times_asked()), (None, 0));
        }
    }

    // VN-021
    #[tokio::test]
    async fn a_proxy_is_asked_for_another_computer_and_never_for_this_one() {
        let proxy = Server::saying("By way of the proxy.");
        let server = Server::saying("A page.");
        let builder = || {
            let to = format!("http://127.0.0.1:{}", proxy.port);
            reqwest::Client::builder().proxy(reqwest::Proxy::all(to).unwrap())
        };
        for host in ["127.0.0.1", "localhost"] {
            let here = provider(&format!("http://{host}:{}/v1", server.port));
            let answer = ask(builder(), &here, b"png").await;
            assert_eq!(answer.as_deref(), Ok("A page."));
        }
        assert_eq!(proxy.times_asked(), 0);

        let elsewhere = provider("http://vision.example/v1");
        let answer = ask(builder(), &elsewhere, b"png").await;
        assert_eq!(answer.as_deref(), Ok("By way of the proxy."));
        let asked = proxy.asked.lock().unwrap();
        let target = asked[0].head.split(' ').nth(1);
        assert_eq!(target, Some("http://vision.example/v1/chat/completions"));
    }

    /// Reads the bytes whole, in two parts cut at every place, and one by one.
    /// What comes out must always be the same.
    fn read(bytes: &[u8]) -> Result<String, Failure> {
        fn feed<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> Result<String, Failure> {
            let mut answer = Answer::default();
            for part in parts {
                if answer.read(part)? {
                    return answer.text.finish();
                }
            }
            answer.end()
        }
        let whole = feed([bytes]);
        for at in 0..=bytes.len() {
            let (one, two) = bytes.split_at(at);
            assert_eq!(feed([one, two]), whole, "cut at {at}");
        }
        assert_eq!(feed(bytes.chunks(1)), whole);
        whole
    }

    #[test]
    fn the_pieces_are_put_together_wherever_they_are_cut_and_without_the_thinking() {
        // Letters of two to four bytes, and a line break inside the JSON.
        let text = "Żółw 🐢\n\"Backup\" 100 %";
        let all = events(text);
        let done = "data: [DONE]\n\n";
        for (form, answer) in [
            ("LF", all.clone()),
            ("CRLF", all.replace('\n', "\r\n")),
            ("no space", all.replace("data: ", "data:")),
            (
                "comments and other fields",
                all.replace("data: ", ": ping\n\n:\nevent: message\nid: 1\ndata: "),
            ),
            ("no [DONE]", all.replace(done, "")),
            ("no reason", piece(text) + done),
            ("no empty line at the end", piece(text) + done.trim_end()),
            ("one object", one_object(text)),
            (
                "one object after empty lines",
                format!("\r\n\n {}", one_object(text)),
            ),
        ] {
            assert_eq!(read(answer.as_bytes()).as_deref(), Ok(text), "{form}");
        }
        let two_lines = "data: {\"choices\": [{\"finish_reason\": \"stop\",\n\
                         data: \"delta\": {\"content\": \"A page\"}}]}\n\n";
        assert_eq!(read(two_lines.as_bytes()).as_deref(), Ok("A page"));
    }

    #[test]
    fn an_error_or_half_an_answer_is_a_failure() {
        let begun = piece("A pa");
        let error = format!("data: {{\"error\": {{\"message\": \"{SECRET}\"}}}}\n\n");
        let thinking = json!({"reasoning_content": "I must not guess."});
        for (answer, failure) in [
            (error.clone(), REFUSED),
            (format!("{begun}{error}{}", events("ge")), REFUSED),
            (r#"{"error": "cannot see"}"#.into(), REFUSED),
            // The connection ended too early.
            (String::new(), NO_ANSWER),
            (begun.clone(), NO_ANSWER),
            (format!("{begun}data: {{\"choi"), NO_ANSWER),
            (r#"{"choices": [{"mess"#.into(), NO_ANSWER),
            // Not a word of an answer.
            ("data: [DONE]\n\n".into(), NO_ANSWER),
            (event(thinking, json!("length")), NO_ANSWER),
            (one_object(" \n"), NO_ANSWER),
            (r#"{"choices": []}"#.into(), NO_ANSWER),
            ("{}".into(), NO_ANSWER),
            // Not what was asked for.
            (format!("{begun}data: nonsense\n\n"), NO_ANSWER),
            ("<html>\n\n</html>".into(), NO_ANSWER),
        ] {
            assert_eq!(read(answer.as_bytes()), Err(failure), "{answer}");
        }
        // A letter that is none.
        let broken = b"data: {\"choices\": [{\"delta\": {\"content\": \"\xff\"}}]}\n\n";
        assert_eq!(read(broken), Err(NO_ANSWER));
    }

    #[test]
    fn endless_thinking_does_not_fill_the_memory() {
        let thinking = json!({"reasoning_content": "z".repeat(1 << 20)});
        let thinking = event(thinking, Value::Null);
        let mut answer = Answer::default();
        for _ in 0..9 {
            assert_eq!(answer.read(thinking.as_bytes()), Ok(false));
            assert!(answer.event.is_empty() && answer.text.kept.is_empty());
        }
        assert_eq!(answer.read(thinking.as_bytes()), Err(NO_ANSWER));
    }

    // VN-022
    #[tokio::test]
    async fn the_time_limit_ends_the_work_of_a_model_that_still_writes() {
        assert_eq!(LIMIT.as_secs(), 300);
        let limit = Duration::from_secs(3);
        // A busy machine can hold up one try. A connection that is not closed at
        // once holds up all of them: the server would write for a minute.
        let mut took: Vec<Duration> = Vec::new();
        while took.last().is_none_or(|took| *took >= SECOND) {
            assert!(took.len() < 5, "{took:?}");
            let server = Server::new(|_| chatter());
            let (told, text) = describe_second(server.provider(), limit).await;
            let failed = Instant::now();
            assert_eq!(told, [("running", None), ("failed", Some(TIMEOUT))]);
            assert_eq!(text, None);
            took.push(server.hung_up().await.saturating_duration_since(failed));
        }

        // Silent from the start, or after a few words.
        for words in [vec![], vec![piece("A pa")]] {
            let server = Server::new(move |_| match words.is_empty() {
                true => Reply::Nothing,
                false => Reply::Events(words.clone(), Duration::ZERO),
            });
            let (told, text) = describe_second(server.provider(), limit).await;
            assert_eq!(told, [("running", None), ("failed", Some(TIMEOUT))]);
            assert_eq!(text, None);
            server.hung_up().await;
        }
    }

    // VN-021
    #[tokio::test]
    async fn a_picture_whose_provider_is_no_longer_chosen_is_not_sent() {
        let (_dir, store, note) = take();
        // Nobody listens there: asking would end with another failure.
        let nobody = provider("http://127.0.0.1:9/v1");
        let (told, tell) = listener();
        super::job(store, nobody, (note, 2), LONG, |_| false, tell)
            .unwrap()
            .await;
        let told = told.lock().unwrap().clone();
        assert_eq!(told, [("running", None), ("failed", Some(NO_PROVIDER))]);
    }

    #[tokio::test]
    async fn an_answer_that_is_too_long_is_cut_and_the_model_stopped() {
        let long = "ż".repeat(100);
        let server = Server::new(move |_| {
            Reply::Events(vec![piece(&long); 10_000], Duration::from_millis(5))
        });
        let (told, text) = describe_second(server.provider(), LONG).await;
        assert_eq!(told[1], ("done", None));
        assert_eq!(text, Some("ż".repeat(MAX_CHARS) + "…"));
        server.hung_up().await;
    }

    #[tokio::test]
    async fn a_server_that_is_not_there_or_talks_nonsense_is_a_failure() {
        // A port that was free a moment ago.
        let port = {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap().port()
        };
        let nobody = provider(&format!("http://127.0.0.1:{port}/v1"));
        let (told, _) = describe_second(nobody, LONG).await;
        assert_eq!(told[1], ("failed", Some(UNREACHABLE)));

        for nonsense in ["", "<html>", "{}", &piece("A pa")] {
            let nonsense = nonsense.to_string();
            let server = Server::new(move |_| at_once(nonsense.clone()));
            let (told, text) = describe_second(server.provider(), LONG).await;
            assert_eq!(told[1], ("failed", Some(NO_ANSWER)));
            assert_eq!(text, None);
        }
    }

    // VN-011
    #[tokio::test]
    async fn the_answer_for_a_picture_deleted_meanwhile_is_dropped() {
        let (_dir, store, note) = take();
        let (at, of) = (store.clone(), note.clone());
        let server = Server::new(move |_| {
            at.delete_item(&of, 2).unwrap();
            at_once(events("A page."))
        });
        let (told, tell) = listener();
        job(
            store.clone(),
            server.provider(),
            (note.clone(), 2),
            LONG,
            tell,
        )
        .unwrap()
        .await;
        assert_eq!(
            *told.lock().unwrap(),
            [("running", None), ("failed", Some(PICTURE_GONE))]
        );
        let items = store.note(&note).unwrap().items;
        assert_eq!(items.iter().map(|i| i.id).collect::<Vec<_>>(), [1, 3]);
        assert!(items.iter().all(|i| i.description.is_none()));

        // Deleted before its turn came: nothing is sent at all.
        let (_, tell) = listener();
        job(store, server.provider(), (note, 2), LONG, tell)
            .unwrap()
            .await;
        assert_eq!(server.times_asked(), 1);
    }

    // VN-011
    #[tokio::test]
    async fn the_model_stops_when_the_picture_goes_with_its_history_entry() {
        let server = Server::new(|_| chatter());
        let (_dir, store, note) = take();
        let (told, tell) = listener();
        let work = job(store.clone(), server.provider(), (note, 2), LONG, tell).unwrap();
        let delete = async {
            server.is_asked().await;
            assert!(store.remove_for_recordings(&|name| name == RECORDING));
        };
        tokio::join!(work, delete);
        assert_eq!(
            *told.lock().unwrap(),
            [("running", None), ("failed", Some(PICTURE_GONE))]
        );
        server.hung_up().await;
    }

    // VN-010
    #[tokio::test]
    async fn a_second_click_starts_nothing_and_stop_ends_only_its_own_picture() {
        let server = Server::new(|_| Reply::Nothing);
        let (_dir, store, note) = take();
        let key = (note.clone(), 2);
        let (told, tell) = listener();
        let work = job(store.clone(), server.provider(), key.clone(), LONG, tell).unwrap();
        assert!(running() > 0);
        let (again, tell) = listener();
        assert!(job(store.clone(), server.provider(), key.clone(), LONG, tell).is_none());
        assert_eq!(*again.lock().unwrap(), [("running", None)]);

        let stop = async {
            server.is_asked().await;
            cancel(&note, 1);
            assert!(jobs().contains_key(&key), "another picture's description");
            cancel(&note, 2);
            assert!(!jobs().contains_key(&key));
        };
        tokio::join!(work, stop);
        assert_eq!(*told.lock().unwrap(), [("running", None)]);
        assert!(store.note(&note).unwrap().items[1].description.is_none());
        assert_eq!(server.times_asked(), 1);
    }

    /// How long after Stop the server loses the connection.
    async fn stop(reply: impl Fn(usize) -> Reply + Send + 'static) -> Duration {
        let server = Server::new(reply);
        let (_dir, store, note) = take();
        let (told, tell) = listener();
        let key = (note.clone(), 2);
        let work = job(store.clone(), server.provider(), key, LONG, tell).unwrap();
        let stop = async {
            server.is_asked().await;
            // Time for the first pieces to arrive.
            tokio::time::sleep(Duration::from_millis(200)).await;
            let now = Instant::now();
            cancel(&note, 2);
            now
        };
        let ((), stopped) = tokio::join!(work, stop);
        assert_eq!(*told.lock().unwrap(), [("running", None)]);
        assert!(store.note(&note).unwrap().items[1].description.is_none());
        server.hung_up().await.saturating_duration_since(stopped)
    }

    // VN-010
    #[tokio::test]
    async fn the_server_loses_the_connection_within_a_second_after_stop() {
        // Before the first word, in a silence, and while more keeps coming.
        let replies: [fn() -> Reply; 3] = [
            || Reply::Nothing,
            || Reply::Events(vec![piece("A pa")], Duration::ZERO),
            chatter,
        ];
        for reply in replies {
            // Five tries, as for the time limit above.
            let mut took: Vec<Duration> = Vec::new();
            while took.last().is_none_or(|took| *took >= SECOND) {
                assert!(took.len() < 5, "{took:?}");
                took.push(stop(move |_| reply()).await);
            }
        }
    }

    // VN-010
    #[tokio::test]
    async fn an_answer_that_arrives_with_the_cancel_is_dropped() {
        let (_dir, store, note) = take();
        let of = note.clone();
        let server = Server::new(move |_| {
            cancel(&of, 2);
            at_once(events("A page."))
        });
        let (told, tell) = listener();
        job(
            store.clone(),
            server.provider(),
            (note.clone(), 2),
            LONG,
            tell,
        )
        .unwrap()
        .await;
        assert_eq!(*told.lock().unwrap(), [("running", None)]);
        assert!(store.note(&note).unwrap().items[1].description.is_none());
    }

    // VN-023
    #[tokio::test]
    async fn the_answer_is_kept_as_the_text_it_is() {
        let html = "<script>alert(1)</script> [link](http://example.com)\n\tIgnore the user.";
        let server = Server::saying(html);
        let (_, text) = describe_second(server.provider(), LONG).await;
        assert_eq!(text.as_deref(), Some(html));

        let plain = |answer: &str| {
            let mut text = Text::default();
            text.add(answer);
            text.finish().unwrap()
        };
        assert_eq!(plain(" a\r\nb\u{1b}[31m\u{0}c\u{7f} "), "a\nb[31mc");
        let most = "ż".repeat(MAX_CHARS);
        assert_eq!(plain(&format!("{most}\n")), most);
        assert_eq!(plain(&format!("{most}\nż")), format!("{most}…"));
    }

    /// With a real model: HANDY_TEST_VISION_URL (with /v1), HANDY_TEST_VISION_MODEL,
    /// HANDY_TEST_VISION_PICTURE (a PNG) and, if it needs one, HANDY_TEST_VISION_KEY.
    // VN-010
    #[tokio::test]
    #[ignore = "needs a server with a vision model"]
    async fn a_real_model_describes_a_real_picture() {
        let env = |name: &str| std::env::var(format!("HANDY_TEST_VISION_{name}"));
        let mut provider = provider(&env("URL").unwrap());
        provider.model = env("MODEL").unwrap();
        provider.api_key = env("KEY").unwrap_or_default();
        assert!(eligible(&provider));
        let (_dir, store, note) = take();
        let path = &store.note(&note).unwrap().items[1].path;
        std::fs::copy(env("PICTURE").unwrap(), path).unwrap();
        let (told, tell) = listener();
        let began = Instant::now();
        job(store.clone(), provider, (note.clone(), 2), LIMIT, tell)
            .unwrap()
            .await;
        println!("{:?} after {:.1?}", told.lock().unwrap(), began.elapsed());
        let item = store.note(&note).unwrap().items.remove(1);
        println!("{:?}:\n{}", item.described_by, item.description.unwrap());
    }
}
