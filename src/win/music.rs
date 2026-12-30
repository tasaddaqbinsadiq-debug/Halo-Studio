use std::{
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use windows::{
    Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as State,
    },
    Win32::System::WinRT::*,
};
#[derive(Debug)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
    pub ms: i64,
    pub end: i64,
    pub rate: f64,
    pub at: Instant,
}
impl Default for Track {
    fn default() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            playing: false,
            ms: 0,
            end: 0,
            rate: 1.,
            at: Instant::now(),
        }
    }
}
impl Track {
    pub fn key(&self) -> String {
        format!("{} {}", self.artist, self.title)
            .trim()
            .replace(['\r', '\n'], " ")
    }
    pub fn position(&self) -> i64 {
        let extra = if self.playing {
            (self.at.elapsed().as_secs_f64() * 1000. * self.rate) as i64
        } else {
            0
        };
        self.ms.saturating_add(extra).max(0)
    }
}
fn read(m: &Manager) -> windows::core::Result<Track> {
    let s = m.GetCurrentSession()?;
    let p = s.GetPlaybackInfo()?;
    let playing = p.PlaybackStatus()? == State::Playing;
    let props = s.TryGetMediaPropertiesAsync()?.get()?;
    let mut t = Track {
        title: props.Title()?.to_string_lossy(),
        artist: props
            .Artist()
            .map(|a| a.to_string_lossy())
            .unwrap_or_default(),
        playing,
        ..Default::default()
    };
    if let Ok(r) = p.PlaybackRate().and_then(|r| r.Value()) {
        if r > 0. && r < 10. {
            t.rate = r
        }
    }
    if let Ok(tl) = s.GetTimelineProperties() {
        t.end = tl.EndTime()?.Duration / 10000;
        t.ms = tl.Position()?.Duration / 10000;
        if playing {
            let epoch = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64
                + 11644473600000;
            let age = epoch - tl.LastUpdatedTime()?.UniversalTime / 10000;
            if (0..86_400_000).contains(&age) {
                t.ms += (age as f64 * t.rate) as i64;
            }
        }
    }
    Ok(t)
}
pub fn monitor() -> (Sender<bool>, Receiver<Track>) {
    let (tx, cmd) = mpsc::channel();
    let (send, rx) = mpsc::sync_channel(1);
    std::thread::spawn(move || unsafe {
        if RoInitialize(RO_INIT_MULTITHREADED).is_err() {
            return;
        }
        let mut enabled = false;
        let mut mgr = None;
        loop {
            if !enabled {
                mgr = None;
                match cmd.recv() {
                    Ok(v) => {
                        enabled = v;
                        continue;
                    }
                    Err(_) => break,
                }
            }
            if mgr.is_none() {
                mgr = Manager::RequestAsync().and_then(|a| a.get()).ok()
            }
            let t = mgr.as_ref().and_then(|m| read(m).ok()).unwrap_or_default();
            let wait = if t.title.is_empty() { 2200 } else { 1100 };
            if matches!(send.try_send(t), Err(mpsc::TrySendError::Disconnected(_))) {
                break;
            }
            match cmd.recv_timeout(Duration::from_millis(wait)) {
                Ok(v) => enabled = v,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                _ => (),
            }
        }
        drop(mgr);
        RoUninitialize()
    });
    (tx, rx)
}
