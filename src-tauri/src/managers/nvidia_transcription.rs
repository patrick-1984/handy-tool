//! NVIDIA hosted Riva Recognize over negotiated HTTP/2 (never HTTP/1 or prior knowledge).
use super::nvidia_proto;
use anyhow::{Context, Result, bail};
use http_body_util::BodyExt;
use std::time::Duration;

pub const DEFAULT_FUNCTION_ID: &str = "b702f636-f60c-4a3d-a6f4-f3568c13bd7d";
/// The hosted functions offered as presets (keep in step with
/// src/lib/nvidiaPresets.ts), with the names shown in History.
const PRESETS: [(&str, &str); 2] = [
    (DEFAULT_FUNCTION_ID, "Whisper large-v3"),
    (
        "71203149-d3b7-4460-8231-1be2543a1fca",
        "Parakeet 1.1B multilingual",
    ),
];

/// A readable name for a Function ID: the preset's name, else the ID itself.
pub fn function_label(function_id: &str) -> String {
    let id = function_id.trim();
    PRESETS
        .iter()
        .find(|(preset, _)| preset.eq_ignore_ascii_case(id))
        .map_or_else(|| id.to_string(), |(_, name)| (*name).to_string())
}
const ENDPOINT: &str =
    "https://grpc.nvcf.nvidia.com/nvidia.riva.asr.RivaSpeechRecognition/Recognize";
// Hosted Whisper is a short-form model. Keep unary requests at most 25 s
// (800 kB PCM): at most 24 s of audio plus 1 s of trailing silence. Split only
// after stop, in original order, at the quietest moment between 14 s and 24 s
// into the piece so a cut never lands mid-word when there is any pause.
const SAMPLE_RATE: usize = 16_000;
const MAX_PIECE_SAMPLES: usize = 24 * SAMPLE_RATE;
const MIN_PIECE_SAMPLES: usize = 14 * SAMPLE_RATE;
const PAD_SAMPLES: usize = SAMPLE_RATE;
const CUT_FRAME_SAMPLES: usize = SAMPLE_RATE / 50; // 20 ms
const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
/// Attempts per piece for transient failures (network, 429/5xx, gRPC
/// UNAVAILABLE/RESOURCE_EXHAUSTED/DEADLINE_EXCEEDED). Key/config errors fail at once.
const ATTEMPTS: usize = 3;
const RETRY_DELAYS: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(3)];

/// Obvious regional defaults; existing BCP-47 tags pass through, other codes
/// stay as supplied. A function may support fewer languages than Whisper.
pub fn language_code(language: &str) -> &str {
    match language.trim() {
        "" | "auto" => "multi",
        "en" => "en-US",
        "pl" => "pl-PL",
        "de" => "de-DE",
        "fr" => "fr-FR",
        "es" => "es-ES",
        "it" => "it-IT",
        "pt" => "pt-BR",
        "nl" => "nl-NL",
        "ja" => "ja-JP",
        "ko" => "ko-KR",
        "zh" | "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        "ru" => "ru-RU",
        "uk" => "uk-UA",
        "cs" => "cs-CZ",
        "sk" => "sk-SK",
        "sv" => "sv-SE",
        "da" => "da-DK",
        "fi" => "fi-FI",
        "nb" | "no" => "nb-NO",
        "tr" => "tr-TR",
        "hi" => "hi-IN",
        "el" => "el-GR",
        "ro" => "ro-RO",
        "hu" => "hu-HU",
        "bg" => "bg-BG",
        "hr" => "hr-HR",
        "vi" => "vi-VN",
        "th" => "th-TH",
        "id" => "id-ID",
        "ms" => "ms-MY",
        "ta" => "ta-IN",
        "he" => "he-IL",
        other => other,
    }
}

pub fn validate_config(api_key: &str, function_id: &str) -> Result<()> {
    if api_key.trim().is_empty() {
        bail!(
            "NVIDIA API key is not configured. Set it in Advanced settings > Transcription providers > NVIDIA."
        );
    }
    let id = function_id.trim();
    if id.len() != 36
        || !id.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_hexdigit()
            }
        })
    {
        bail!(
            "NVIDIA Function ID must be a UUID. Set it in Advanced settings > Transcription providers > NVIDIA."
        );
    }
    Ok(())
}

/// Entry point used by dictation and Files. The caller supplies 16 kHz mono f32.
/// Keep the async runtime on this synchronous worker (as with other STT engines).
pub fn transcribe(
    api_key: &str,
    function_id: &str,
    audio: &[f32],
    language: &str,
) -> Result<String> {
    validate_config(api_key, function_id)?;
    if audio.is_empty() {
        return Ok(String::new());
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(transcribe_async(
        api_key.trim(),
        function_id.trim(),
        audio,
        language,
    ))
}

async fn transcribe_async(
    api_key: &str,
    function_id: &str,
    audio: &[f32],
    language: &str,
) -> Result<String> {
    // configure_proxy, not client_builder: every other client is pinned to
    // HTTP/1.1, NVIDIA alone negotiates h2 via ALPN.
    let client = crate::net::configure_proxy(reqwest::Client::builder())
        .use_native_tls() // native-tls-alpn advertises h2 over TLS, including Windows SChannel
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .build()
        .context("Could not create NVIDIA HTTP/2 client")?;
    let ranges = piece_ranges(audio);
    let count = ranges.len();
    let mut texts = Vec::new();
    for (index, range) in ranges.into_iter().enumerate() {
        let pcm = pcm_piece(&audio[range]);
        let mut attempt = 0;
        let text = loop {
            attempt += 1;
            match recognize(&client, api_key, function_id, &pcm, language_code(language)).await {
                Ok(text) => break text,
                Err(failure) if failure.retryable && attempt < ATTEMPTS => {
                    log::warn!(
                        "NVIDIA piece {}/{count} attempt {attempt} failed, retrying: {:#}",
                        index + 1,
                        failure.error
                    );
                    tokio::time::sleep(RETRY_DELAYS[attempt - 1]).await;
                }
                Err(failure) => {
                    return Err(anyhow::anyhow!(
                        "NVIDIA chunk {}/{count}: {:#}",
                        index + 1,
                        failure.error
                    ));
                }
            }
        };
        if !text.is_empty() {
            texts.push(text);
        }
    }
    Ok(texts.join(" "))
}

/// Split a take into pieces of at most `MAX_PIECE_SAMPLES`, each cut at the
/// quietest 20 ms frame between `MIN_PIECE_SAMPLES` and `MAX_PIECE_SAMPLES`
/// into the piece (the latest one on ties). Pieces are contiguous and cover
/// every sample in order.
fn piece_ranges(audio: &[f32]) -> Vec<std::ops::Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    while audio.len() - start > MAX_PIECE_SAMPLES {
        let mut best = (f32::INFINITY, start + MAX_PIECE_SAMPLES);
        let mut frame = start + MIN_PIECE_SAMPLES;
        while frame + CUT_FRAME_SAMPLES <= start + MAX_PIECE_SAMPLES {
            let energy = audio[frame..frame + CUT_FRAME_SAMPLES]
                .iter()
                .map(|s| s * s)
                .sum::<f32>();
            if energy <= best.0 {
                best = (energy, frame + CUT_FRAME_SAMPLES / 2);
            }
            frame += CUT_FRAME_SAMPLES;
        }
        ranges.push(start..best.1);
        start = best.1;
    }
    if start < audio.len() {
        ranges.push(start..audio.len());
    }
    ranges
}

/// Riva takes raw little-endian PCM, with no WAV header. Each piece is followed
/// by 1 s of silence so the model emits its final words (a cut ends abruptly).
fn pcm_piece(piece: &[f32]) -> Vec<u8> {
    piece
        .iter()
        .copied()
        .chain(std::iter::repeat_n(0.0, PAD_SAMPLES))
        .flat_map(|sample: f32| ((sample.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes())
        .collect()
}

/// One failed request, and whether trying the same piece again can help.
struct Failure {
    error: anyhow::Error,
    retryable: bool,
}

fn fatal(error: impl Into<anyhow::Error>) -> Failure {
    Failure {
        error: error.into(),
        retryable: false,
    }
}

fn transport_error(error: reqwest::Error) -> Failure {
    let error = if error.is_timeout() {
        anyhow::anyhow!("NVIDIA request timed out; try again or check your connection")
    } else {
        anyhow::anyhow!("NVIDIA connection failed: {error}")
    };
    Failure {
        error,
        retryable: true,
    }
}

/// gRPC codes worth retrying: DEADLINE_EXCEEDED, RESOURCE_EXHAUSTED, ABORTED,
/// UNAVAILABLE.
fn grpc_retryable(code: Option<&str>) -> bool {
    matches!(code, Some("4" | "8" | "10" | "14"))
}

fn grpc_check(metadata: &reqwest::header::HeaderMap) -> std::result::Result<(), Failure> {
    let code = metadata.get("grpc-status").and_then(|v| v.to_str().ok());
    nvidia_proto::grpc_status(
        code,
        metadata.get("grpc-message").and_then(|v| v.to_str().ok()),
    )
    .map_err(|error| Failure {
        error: error.into(),
        retryable: grpc_retryable(code),
    })
}

async fn recognize(
    client: &reqwest::Client,
    api_key: &str,
    function_id: &str,
    pcm: &[u8],
    language: &str,
) -> std::result::Result<String, Failure> {
    let mut authorization = reqwest::header::HeaderValue::from_str(&format!("Bearer {api_key}"))
        .map_err(|_| {
            fatal(anyhow::anyhow!(
                "NVIDIA API key contains invalid header characters"
            ))
        })?;
    authorization.set_sensitive(true);
    let response = client
        .post(ENDPOINT)
        .header(reqwest::header::AUTHORIZATION, authorization)
        .header("function-id", function_id)
        .header(reqwest::header::CONTENT_TYPE, "application/grpc")
        .header("te", "trailers")
        .body(nvidia_proto::recognize_request(pcm, language))
        .send()
        .await
        .map_err(transport_error)?;
    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(fatal(anyhow::anyhow!(
            "NVIDIA API key refused (HTTP {status}); check your key and function access"
        )));
    }
    if !status.is_success() {
        return Err(Failure {
            error: anyhow::anyhow!("NVIDIA request failed (HTTP {status})"),
            retryable: status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error(),
        });
    }
    if response.version() != reqwest::Version::HTTP_2 {
        return Err(fatal(anyhow::anyhow!(
            "NVIDIA requires HTTP/2; TLS did not negotiate h2"
        )));
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !content_type.starts_with("application/grpc") {
        return Err(fatal(anyhow::anyhow!(
            "NVIDIA returned an unexpected content type"
        )));
    }
    let mut metadata = response.headers().clone();
    // A trailers-only response may already carry the gRPC error in headers.
    if metadata.contains_key("grpc-status") {
        grpc_check(&metadata)?;
    }
    // bytes()/bytes_stream() discard trailers. Preserve them through BodyExt.
    let mut body = reqwest::Body::from(response);
    let mut bytes = Vec::new();
    while let Some(frame) = body.frame().await {
        let frame = frame.map_err(transport_error)?;
        if let Some(data) = frame.data_ref() {
            if bytes.len() + data.len() > MAX_RESPONSE_BYTES {
                return Err(fatal(anyhow::anyhow!("NVIDIA response exceeds 8 MiB")));
            }
            bytes.extend_from_slice(data);
        }
        if let Some(trailers) = frame.trailers_ref() {
            metadata.extend(trailers.clone());
        }
    }
    grpc_check(&metadata)?;
    nvidia_proto::recognize_response(&bytes).map_err(fatal)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn language_defaults_and_tags() {
        for (input, expected) in [
            ("auto", "multi"),
            ("en", "en-US"),
            ("pl", "pl-PL"),
            ("fr-CA", "fr-CA"),
            ("zh-Hans", "zh-CN"),
            ("zh-Hant", "zh-TW"),
            ("cy", "cy"),
        ] {
            assert_eq!(language_code(input), expected);
        }
    }
    #[test]
    fn default_function_is_whisper_preset() {
        assert_eq!(DEFAULT_FUNCTION_ID, "b702f636-f60c-4a3d-a6f4-f3568c13bd7d");
        validate_config("k", "71203149-d3b7-4460-8231-1be2543a1fca").unwrap();
    }
    #[test]
    fn presets_have_readable_labels() {
        assert_eq!(function_label(DEFAULT_FUNCTION_ID), "Whisper large-v3");
        assert_eq!(
            function_label(" 71203149-D3B7-4460-8231-1BE2543A1FCA "),
            "Parakeet 1.1B multilingual"
        );
        let custom = "00000000-0000-4000-8000-000000000000";
        assert_eq!(function_label(custom), custom);
    }
    #[test]
    fn config_requires_key_and_function_uuid() {
        assert!(validate_config("", DEFAULT_FUNCTION_ID).is_err());
        assert!(validate_config("test-key", " ").is_err());
        assert!(validate_config("test-key", "../../wrong").is_err());
        validate_config(" test-key ", DEFAULT_FUNCTION_ID).unwrap();
    }
    /// A loud "speech" signal with silent gaps at the given sample ranges.
    fn speech_with_gaps(len: usize, gaps: &[std::ops::Range<usize>]) -> Vec<f32> {
        (0..len)
            .map(|i| {
                if gaps.iter().any(|g| g.contains(&i)) {
                    0.0
                } else {
                    0.5 * ((i as f32) * 0.07).sin()
                }
            })
            .collect()
    }

    fn assert_contiguous(ranges: &[std::ops::Range<usize>], len: usize) {
        assert_eq!(ranges.first().unwrap().start, 0);
        assert_eq!(ranges.last().unwrap().end, len);
        for pair in ranges.windows(2) {
            assert_eq!(pair[0].end, pair[1].start);
        }
        for range in ranges {
            assert!(!range.is_empty() && range.len() <= MAX_PIECE_SAMPLES);
        }
    }

    #[test]
    fn short_take_is_one_piece() {
        let audio = vec![0.1f32; MAX_PIECE_SAMPLES];
        assert_eq!(piece_ranges(&audio), vec![0..MAX_PIECE_SAMPLES]);
        assert!(piece_ranges(&[]).is_empty());
    }

    #[test]
    fn cuts_land_in_pauses_not_mid_word() {
        let sec = SAMPLE_RATE;
        // 60 s of speech with pauses at 18.0-18.3 s and 39.5-39.8 s.
        let gaps = [
            18 * sec..18 * sec + sec * 3 / 10,
            39 * sec + sec / 2..39 * sec + sec * 8 / 10,
        ];
        let audio = speech_with_gaps(60 * sec, &gaps);
        let ranges = piece_ranges(&audio);
        assert_contiguous(&ranges, audio.len());
        assert_eq!(ranges.len(), 3);
        assert!(gaps[0].contains(&ranges[0].end), "cut {}", ranges[0].end);
        assert!(gaps[1].contains(&ranges[1].end), "cut {}", ranges[1].end);
    }

    #[test]
    fn speech_without_pauses_is_still_bounded() {
        let audio = speech_with_gaps(100 * SAMPLE_RATE + 7, &[]);
        let ranges = piece_ranges(&audio);
        assert_contiguous(&ranges, audio.len());
        for range in &ranges[..ranges.len() - 1] {
            assert!(range.len() >= MIN_PIECE_SAMPLES);
        }
    }

    #[test]
    fn pcm_piece_is_headerless_padded_and_within_25_s() {
        let mut piece = vec![0f32; MAX_PIECE_SAMPLES];
        piece[0] = -2.0;
        piece[MAX_PIECE_SAMPLES - 1] = 2.0;
        let pcm = pcm_piece(&piece);
        assert_eq!(pcm.len(), 800_000);
        assert_eq!(&pcm[..2], &[1, 128]);
        let end = MAX_PIECE_SAMPLES * 2;
        assert_eq!(&pcm[end - 2..end], &[255, 127]);
        assert!(pcm[end..].iter().all(|&b| b == 0));
    }

    #[test]
    fn only_transient_grpc_codes_retry() {
        for code in ["4", "8", "10", "14"] {
            assert!(grpc_retryable(Some(code)));
        }
        for code in ["3", "7", "16", "13"] {
            assert!(!grpc_retryable(Some(code)));
        }
        assert!(!grpc_retryable(None));
    }
    /// Explicit network opt-in only; no secrets or audio committed to the repo.
    #[test]
    #[ignore = "uses the owner's NVIDIA key and /tmp/ht-nvidia-sample.wav"]
    fn live_nvidia_sample() {
        let key_path = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap()
            .join(".config/nvidia-api-key");
        let key = std::fs::read_to_string(key_path).expect("NVIDIA key file");
        let mut wav = hound::WavReader::open("/tmp/ht-nvidia-sample.wav").expect("sample WAV");
        let spec = wav.spec();
        assert_eq!(
            (spec.sample_rate, spec.channels, spec.bits_per_sample),
            (16000, 1, 16)
        );
        let audio: Vec<_> = wav
            .samples::<i16>()
            .map(|s| s.unwrap() as f32 / 32768.0)
            .collect();
        let text = transcribe(&key, DEFAULT_FUNCTION_ID, &audio, "auto").unwrap();
        assert!(!text.is_empty());
        println!("NVIDIA live transcript: {text}");
    }
}
