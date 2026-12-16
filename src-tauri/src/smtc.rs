use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::DataReader;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_VOLUME_DOWN, VK_VOLUME_MUTE, VK_VOLUME_UP,
};

const WINDOWS_TO_UNIX_EPOCH_MS: i64 = 11_644_473_600_000;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaState {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub last_updated_ms: i64,
    pub thumbnail_base64: Option<String>,
    pub has_active_session: bool,
    pub is_shuffle: bool,
}

impl Default for MediaState {
    fn default() -> Self {
        Self {
            title: String::new(),
            artist: String::new(),
            album: String::new(),
            is_playing: false,
            position_ms: 0,
            duration_ms: 0,
            last_updated_ms: now_unix_ms(),
            thumbnail_base64: None,
            has_active_session: false,
            is_shuffle: false,
        }
    }
}

fn now_unix_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn windows_time_to_unix_ms(universal_time: i64) -> Option<i64> {
    if universal_time <= 0 {
        return None;
    }
    let unix_ms = (universal_time / 10_000) - WINDOWS_TO_UNIX_EPOCH_MS;
    if unix_ms > 1_000_000_000_000 {
        Some(unix_ms)
    } else {
        None
    }
}

fn read_thumbnail_base64(session: &GlobalSystemMediaTransportControlsSession) -> Option<String> {
    let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
    let thumb_ref = props.Thumbnail().ok()?;
    let stream = thumb_ref.OpenReadAsync().ok()?.get().ok()?;
    let size = stream.Size().ok()?;
    if size == 0 || size > 5 * 1024 * 1024 {
        return None;
    }
    let content_type = stream
        .ContentType()
        .map(|s| s.to_string())
        .unwrap_or_else(|_| "image/png".to_string());
    let mime = if content_type.is_empty() {
        "image/png".to_string()
    } else {
        content_type
    };

    let input_stream = stream.GetInputStreamAt(0).ok()?;
    let reader = DataReader::CreateDataReader(&input_stream).ok()?;
    reader.LoadAsync(size as u32).ok()?.get().ok()?;
    let mut buf = vec![0u8; size as usize];
    reader.ReadBytes(&mut buf).ok()?;
    let encoded = STANDARD.encode(&buf);
    Some(format!("data:{mime};base64,{encoded}"))
}

fn query_current_session(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    prev_track_key: &str,
    prev_thumb: &Option<String>,
) -> MediaState {
    let Ok(session) = manager.GetCurrentSession() else {
        return MediaState::default();
    };

    let props = match session.TryGetMediaPropertiesAsync().and_then(|op| op.get()) {
        Ok(p) => p,
        Err(_) => return MediaState::default(),
    };

    let title = props.Title().map(|s| s.to_string()).unwrap_or_default();
    let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
    let album = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();

    if title.trim().is_empty() && artist.trim().is_empty() {
        return MediaState::default();
    }

    let playback_info = session.GetPlaybackInfo().ok();
    let is_playing = playback_info
        .as_ref()
        .and_then(|info| info.PlaybackStatus().ok())
        .map(|status| status == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);
    let is_shuffle = playback_info
        .as_ref()
        .and_then(|info| info.IsShuffleActive().ok())
        .and_then(|val| val.Value().ok())
        .unwrap_or(false);

    let now = now_unix_ms();
    let (position_ms, duration_ms, last_updated_ms) = match session.GetTimelineProperties() {
        Ok(timeline) => {
            let pos = timeline
                .Position()
                .map(|t| (t.Duration / 10_000).max(0))
                .unwrap_or(0);
            let dur = timeline
                .EndTime()
                .map(|t| (t.Duration / 10_000).max(0))
                .unwrap_or(0);
            let updated = timeline
                .LastUpdatedTime()
                .ok()
                .and_then(|dt| windows_time_to_unix_ms(dt.UniversalTime))
                .filter(|&u| (now - u).abs() < 3_600_000)
                .unwrap_or(now);
            (pos, dur, updated)
        }
        Err(_) => (0, 0, now),
    };

    let track_key = format!("{title}||{artist}||{album}");
    let thumbnail_base64 = if track_key == prev_track_key {
        prev_thumb.clone()
    } else {
        read_thumbnail_base64(&session)
    };

    MediaState {
        title,
        artist,
        album,
        is_playing,
        position_ms,
        duration_ms,
        last_updated_ms,
        thumbnail_base64,
        has_active_session: true,
        is_shuffle,
    }
}

fn should_emit(prev: &MediaState, next: &MediaState) -> bool {
    if prev.has_active_session != next.has_active_session
        || prev.title != next.title
        || prev.artist != next.artist
        || prev.album != next.album
        || prev.is_playing != next.is_playing
        || prev.is_shuffle != next.is_shuffle
        || prev.duration_ms != next.duration_ms
    {
        return true;
    }

    if !next.has_active_session {
        return false;
    }

    // Detect seeks or timeline refreshes
    if prev.last_updated_ms != next.last_updated_ms {
        let elapsed = (next.last_updated_ms - prev.last_updated_ms).max(0);
        let expected_pos = if prev.is_playing {
            prev.position_ms + elapsed
        } else {
            prev.position_ms
        };
        if (next.position_ms - expected_pos).abs() > 800 {
            return true;
        }
    }

    (next.position_ms - prev.position_ms).abs() > 800
}

pub fn start_smtc_monitor<F>(
    app: AppHandle,
    shared_state: Arc<Mutex<MediaState>>,
    on_track_change: F,
) where
    F: Fn(&MediaState) + Send + 'static,
{
    std::thread::spawn(move || {
        let mut manager: Option<GlobalSystemMediaTransportControlsSessionManager> = None;
        let mut prev_state = MediaState::default();
        let mut empty_polls: u32 = 0;
        let mut ticks_since_emit: u32 = 0;

        loop {
            if manager.is_none() {
                manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                    .ok()
                    .and_then(|op| op.get().ok());
            }

            if let Some(ref mgr) = manager {
                let prev_track_key =
                    format!("{}||{}||{}", prev_state.title, prev_state.artist, prev_state.album);
                let next_state = query_current_session(mgr, &prev_track_key, &prev_state.thumbnail_base64);

                if !next_state.has_active_session {
                    empty_polls += 1;
                    if prev_state.has_active_session && empty_polls < 5 {
                        std::thread::sleep(Duration::from_millis(400));
                        continue;
                    }
                    if empty_polls >= 15 {
                        manager = None;
                        empty_polls = 0;
                    }
                } else {
                    empty_polls = 0;
                }

                let track_changed = prev_state.title != next_state.title
                    || prev_state.artist != next_state.artist
                    || prev_state.has_active_session != next_state.has_active_session;

                ticks_since_emit += 1;
                let periodic_sync = next_state.is_playing && ticks_since_emit >= 8;

                if should_emit(&prev_state, &next_state) || periodic_sync {
                    ticks_since_emit = 0;
                    if let Ok(mut guard) = shared_state.lock() {
                        *guard = next_state.clone();
                    }
                    let _ = app.emit("media-update", &next_state);
                    if track_changed {
                        on_track_change(&next_state);
                    }
                    prev_state = next_state;
                }
            }

            std::thread::sleep(Duration::from_millis(400));
        }
    });
}

fn with_current_session<F>(action: F) -> Result<(), String>
where
    F: FnOnce(GlobalSystemMediaTransportControlsSession) -> windows::core::Result<bool>,
{
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("SMTC manager request failed: {e}"))?
        .get()
        .map_err(|e| format!("SMTC manager wait failed: {e}"))?;
    let session = manager
        .GetCurrentSession()
        .map_err(|e| format!("No active media session: {e}"))?;
    action(session).map_err(|e| format!("Media command failed: {e}"))?;
    Ok(())
}

pub fn media_play_pause() -> Result<(), String> {
    with_current_session(|s| s.TryTogglePlayPauseAsync()?.get())
}

pub fn media_next() -> Result<(), String> {
    with_current_session(|s| s.TrySkipNextAsync()?.get())
}

pub fn media_prev() -> Result<(), String> {
    with_current_session(|s| s.TrySkipPreviousAsync()?.get())
}

pub fn media_toggle_shuffle() -> Result<bool, String> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
        .map_err(|e| format!("SMTC manager request failed: {e}"))?
        .get()
        .map_err(|e| format!("SMTC manager wait failed: {e}"))?;
    let session = manager
        .GetCurrentSession()
        .map_err(|e| format!("No active media session: {e}"))?;
    let current = session
        .GetPlaybackInfo()
        .ok()
        .and_then(|info| info.IsShuffleActive().ok())
        .and_then(|val| val.Value().ok())
        .unwrap_or(false);
    let next = !current;
    session
        .TryChangeShuffleActiveAsync(next)
        .map_err(|e| format!("Shuffle command failed: {e}"))?
        .get()
        .map_err(|e| format!("Shuffle wait failed: {e}"))?;
    Ok(next)
}

pub fn system_volume_step(direction: &str) -> Result<(), String> {
    let vk: VIRTUAL_KEY = match direction {
        "up" => VK_VOLUME_UP,
        "down" => VK_VOLUME_DOWN,
        "mute" => VK_VOLUME_MUTE,
        _ => return Err("Invalid volume direction".to_string()),
    };

    let make_input = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    let inputs = [make_input(KEYBD_EVENT_FLAGS(0)), make_input(KEYEVENTF_KEYUP)];
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent == 0 {
        return Err("Failed to send volume key".to_string());
    }
    Ok(())
}
