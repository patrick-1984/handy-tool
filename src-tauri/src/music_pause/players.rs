//! The calls to Windows: the media sessions it lists, and the volume it keeps for each
//! program that makes sound. No title, artist or address is ever asked for.

use super::calls::Calls;
use super::rise::{Program, own_session, stands_at};
use super::{Players, may_pause};
use std::time::{Duration, Instant};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, S_OK};
use windows::Win32::Media::Audio::{
    AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, eMultimedia, eRender,
};
use windows::Win32::Storage::Packaging::Appx::GetApplicationUserModelId;
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{Interface, Owned, PWSTR};

const LIMIT: Duration = Duration::from_secs(1);
/// The first call of a session starts the media service.
const LIST_LIMIT: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(10);

/// The answer of an asynchronous call, or None when it failed or `$until` has come.
/// `IAsyncOperation::get` is not used: it waits without end.
macro_rules! answer {
    ($call:expr, $until:expr) => {{
        let call = $call.ok()?;
        loop {
            match call.Status().ok()?.0 {
                0 if Instant::now() < $until => std::thread::sleep(POLL),
                1 => break call.GetResults().ok(),
                _ => {
                    let _ = call.Cancel();
                    break None;
                }
            }
        }
    }};
}

pub(super) struct Player {
    session: Session,
    app: String,
    /// The session belongs to it, so it is kept as long.
    _manager: Manager,
}

/// The thread for the calls starts with the first one, so with the switch off there is
/// none.
#[derive(Default)]
pub(super) struct WindowsPlayers(Option<Calls>);

impl WindowsPlayers {
    fn ask<T: Send + 'static>(
        &mut self,
        limit: Duration,
        call: impl FnOnce(Instant) -> Option<T> + Send + 'static,
    ) -> Option<T> {
        if self.0.is_none() {
            self.0 = Calls::start(Com::enter);
        }
        self.0.as_ref()?.ask(limit, call).flatten()
    }
}

impl Players for WindowsPlayers {
    type Id = Player;

    fn now(&self) -> Instant {
        Instant::now()
    }

    fn app(player: &Player) -> &str {
        &player.app
    }

    fn playing(&mut self) -> Option<Vec<Player>> {
        self.ask(LIST_LIMIT, |until| {
            let manager = answer!(Manager::RequestAsync(), until)?;
            let sessions = manager.GetSessions().ok()?;
            Some(
                sessions
                    .into_iter()
                    .filter_map(|session| {
                        // Without an id it could be a call.
                        let app = session.SourceAppUserModelId().ok()?.to_string();
                        let info = session.GetPlaybackInfo().ok()?;
                        let playing = info.PlaybackStatus().ok()? == Status::Playing;
                        let pause_allowed = info.Controls().ok()?.IsPauseEnabled().ok()?;
                        may_pause(playing, pause_allowed, &app).then(|| Player {
                            session,
                            app,
                            _manager: manager.clone(),
                        })
                    })
                    .collect(),
            )
        })
    }

    fn pause(&mut self, player: &Player) -> bool {
        let session = player.session.clone();
        self.ask(LIMIT, move |until| answer!(session.TryPauseAsync(), until)) == Some(true)
    }

    fn is_paused(&mut self, player: &Player) -> Option<bool> {
        let session = player.session.clone();
        self.ask(LIMIT, move |_| {
            let status = session
                .GetPlaybackInfo()
                .and_then(|info| info.PlaybackStatus());
            match status {
                Ok(Status::Paused) => Some(true),
                // On its way to something else.
                Ok(Status::Opened | Status::Changing) => None,
                // A closed player answers with an error.
                _ => Some(false),
            }
        })
    }

    fn play(&mut self, player: &Player) -> bool {
        let session = player.session.clone();
        self.ask(LIMIT, move |until| answer!(session.TryPlayAsync(), until)) == Some(true)
    }

    fn level(&mut self, app: &str) -> Option<f32> {
        let app = app.to_string();
        self.ask(LIMIT, move |_| unsafe {
            volume_of(&app)?.GetMasterVolume().ok()
        })
    }

    fn move_level(&mut self, app: &str, from: [f32; 2], to: f32) -> Option<bool> {
        let app = app.to_string();
        self.ask(LIMIT, move |until| unsafe {
            let volume = volume_of(&app)?;
            if !stands_at(volume.GetMasterVolume().ok()?, from) {
                return Some(false);
            }
            // Finding it can have taken too long; nobody expects the change any more.
            if Instant::now() >= until {
                return None;
            }
            volume.SetMasterVolume(to, std::ptr::null()).ok()?;
            Some(true)
        })
    }
}

/// COM on the thread of the calls, given back when that thread ends.
struct Com(bool);

impl Com {
    fn enter() -> Self {
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// The volume of the one sound session on the default output that belongs to `app`.
/// Looked up anew each time: a player can open its sound again when it continues.
unsafe fn volume_of(app: &str) -> Option<ISimpleAudioVolume> {
    unsafe {
        let devices: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let output = devices.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        let manager = output
            .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
            .ok()?;
        let list = manager.GetSessionEnumerator().ok()?;
        let (mut programs, mut sessions) = (Vec::new(), Vec::new());
        for at in 0..list.GetCount().ok()? {
            let session: IAudioSessionControl2 = list.GetSession(at).ok()?.cast().ok()?;
            if session.GetState().ok()? == AudioSessionStateExpired {
                continue;
            }
            // Past the wrapper, which hides the answer "more than one process".
            let mut pid = 0;
            let answer = (Interface::vtable(&session).GetProcessId)(session.as_raw(), &mut pid);
            if let Some((exe, app_id)) = names_of(pid) {
                programs.push(Program {
                    exe,
                    app_id,
                    shared: answer != S_OK,
                });
                sessions.push(session);
            }
        }
        let own = own_session(app, &programs)?;
        sessions.into_iter().nth(own)?.cast().ok()
    }
}

/// The exe name of a process and, for a packaged app, its app id.
unsafe fn names_of(pid: u32) -> Option<(String, Option<String>)> {
    unsafe {
        let process: Owned<HANDLE> =
            Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?);
        let mut path = [0u16; 1024];
        let mut len = path.len() as u32;
        QueryFullProcessImageNameW(
            *process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut len,
        )
        .ok()?;
        let path = String::from_utf16_lossy(path.get(..len as usize)?);
        let exe = path.rsplit('\\').next()?.to_string();

        let mut id = [0u16; 256];
        let mut len = id.len() as u32;
        let answer = GetApplicationUserModelId(*process, &mut len, Some(PWSTR(id.as_mut_ptr())));
        // `len` counts the closing zero.
        let id = id
            .get(..(len as usize).saturating_sub(1))
            .filter(|_| answer == ERROR_SUCCESS)
            .map(String::from_utf16_lossy);
        Some((exe, id))
    }
}
