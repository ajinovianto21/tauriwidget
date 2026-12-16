mod config;
mod fullscreen;
mod lyrics;
mod smtc;
mod tray;

use config::{load_config, save_config, AppConfig, DisplayMode, FontSize};
use lyrics::LyricsResult;
use smtc::MediaState;
use std::sync::{Arc, Mutex};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, PhysicalSize, Position, Size, State,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tray::TrayHandles;

pub struct AppState {
    pub config: Arc<Mutex<AppConfig>>,
    pub media: Arc<Mutex<MediaState>>,
    pub is_unlocked: Arc<Mutex<bool>>,
}

fn is_position_on_screen(window: &tauri::WebviewWindow, x: i32, y: i32) -> bool {
    if x < -10000 || y < -10000 {
        return false;
    }
    if let Ok(monitors) = window.available_monitors() {
        for mon in monitors {
            let pos = mon.position();
            let size = mon.size();
            let left = pos.x - 100;
            let top = pos.y - 40;
            let right = pos.x + size.width as i32;
            let bottom = pos.y + size.height as i32;
            if x >= left && x < right && y >= top && y < bottom {
                return true;
            }
        }
        return false;
    }
    true
}

fn position_bottom_center(window: &tauri::WebviewWindow) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());

    if let Some(mon) = monitor {
        let mon_pos = mon.position();
        let mon_size = mon.size();
        let scale = mon.scale_factor();
        let win_size = window.outer_size().unwrap_or(tauri::PhysicalSize {
            width: (720.0 * scale) as u32,
            height: (160.0 * scale) as u32,
        });

        let x = mon_pos.x + (mon_size.width as i32 - win_size.width as i32) / 2;
        let taskbar_margin = (72.0 * scale) as i32;
        let y = mon_pos.y + mon_size.height as i32 - win_size.height as i32 - taskbar_margin;

        let _ = window.set_position(Position::Physical(PhysicalPosition { x, y }));
    }
}

fn sync_tray_state(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(handles) = app.try_state::<TrayHandles>() else {
        return;
    };
    let cfg = state.config.lock().map(|c| c.clone()).unwrap_or_default();
    let unlocked = state.is_unlocked.lock().map(|u| *u).unwrap_or(false);
    handles.sync_config(&cfg, unlocked);
}

pub fn set_unlock_mode_internal(app: &AppHandle, unlock: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    if let Ok(mut guard) = state.is_unlocked.lock() {
        *guard = unlock;
    }

    if unlock {
        if let Ok(pos) = window.outer_position() {
            if !is_position_on_screen(&window, pos.x, pos.y) {
                position_bottom_center(&window);
            }
        }
        let _ = window.set_resizable(true);
        let _ = window.set_ignore_cursor_events(false);
        let _ = window.show();
        let _ = window.set_always_on_top(true);
        let _ = window.set_focus();
    } else {
        let _ = window.set_ignore_cursor_events(true);
        let _ = window.set_resizable(false);
        if let Ok(mut cfg) = state.config.lock() {
            if let Ok(pos) = window.outer_position() {
                if is_position_on_screen(&window, pos.x, pos.y) {
                    cfg.x = Some(pos.x);
                    cfg.y = Some(pos.y);
                }
            }
            if let Ok(size) = window.outer_size() {
                if size.width >= 300 && size.height >= 90 {
                    cfg.width = Some(size.width);
                    cfg.height = Some(size.height);
                }
            }
            let _ = save_config(app, &cfg);
            let _ = app.emit("config-update", &*cfg);
        }
    }

    let _ = app.emit("unlock-mode-changed", unlock);
    sync_tray_state(app);
}

pub fn toggle_unlock_mode(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let current = state.is_unlocked.lock().map(|u| *u).unwrap_or(false);
    set_unlock_mode_internal(app, !current);
}

pub fn toggle_overlay_visibility(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let visible = if let Ok(mut cfg) = state.config.lock() {
        cfg.overlay_visible = !cfg.overlay_visible;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
        cfg.overlay_visible
    } else {
        true
    };

    if visible {
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
    sync_tray_state(app);
}

pub fn update_display_mode(app: &AppHandle, mode: DisplayMode) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if let Ok(mut cfg) = state.config.lock() {
        cfg.display_mode = mode;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
    }
    sync_tray_state(app);
}

pub fn update_font_size(app: &AppHandle, size: FontSize) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if let Ok(mut cfg) = state.config.lock() {
        cfg.font_size = size;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
    }
    sync_tray_state(app);
}

pub fn adjust_offset_internal(app: &AppHandle, delta_ms: i64) -> Option<AppConfig> {
    let state = app.try_state::<AppState>()?;
    let updated = if let Ok(mut cfg) = state.config.lock() {
        cfg.offset_ms += delta_ms;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
        Some(cfg.clone())
    } else {
        None
    };
    updated
}

pub fn set_offset_internal(app: &AppHandle, offset_ms: i64) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if let Ok(mut cfg) = state.config.lock() {
        cfg.offset_ms = offset_ms;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
    };
}

pub fn toggle_auto_hide(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if let Ok(mut cfg) = state.config.lock() {
        cfg.auto_hide_fullscreen = !cfg.auto_hide_fullscreen;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
    }
    sync_tray_state(app);
}

pub fn toggle_romanize_korean(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if let Ok(mut cfg) = state.config.lock() {
        cfg.romanize_korean = !cfg.romanize_korean;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
    }
    sync_tray_state(app);
}

fn position_mini_top_center(window: &tauri::WebviewWindow) {
    let monitor = window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten());

    if let Some(mon) = monitor {
        let mon_pos = mon.position();
        let mon_size = mon.size();
        let scale = mon.scale_factor();
        let win_size = window.outer_size().unwrap_or(tauri::PhysicalSize {
            width: (580.0 * scale) as u32,
            height: (76.0 * scale) as u32,
        });

        let x = mon_pos.x + (mon_size.width as i32 - win_size.width as i32) / 2;
        let top_margin = (16.0 * scale) as i32;
        let y = mon_pos.y + top_margin;
        let _ = window.set_position(Position::Physical(PhysicalPosition { x, y }));
    }
}

pub fn toggle_mini_player(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(mini) = app.get_webview_window("mini-player") else {
        return;
    };

    let visible = if let Ok(mut cfg) = state.config.lock() {
        cfg.mini_player_visible = !cfg.mini_player_visible;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
        cfg.mini_player_visible
    } else {
        true
    };

    if visible {
        let _ = mini.show();
        let _ = mini.set_always_on_top(true);
    } else {
        let _ = mini.hide();
    }
    sync_tray_state(app);
}

pub fn reset_window_position(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let _ = window.set_size(Size::Logical(LogicalSize {
        width: 720.0,
        height: 160.0,
    }));
    position_bottom_center(&window);
    if let Ok(mut cfg) = state.config.lock() {
        cfg.x = None;
        cfg.y = None;
        cfg.width = None;
        cfg.height = None;
        let _ = save_config(app, &cfg);
        let _ = app.emit("config-update", &*cfg);
    };
}

#[tauri::command]
fn get_config(state: State<AppState>) -> AppConfig {
    state.config.lock().map(|c| c.clone()).unwrap_or_default()
}

#[tauri::command]
fn get_unlock_mode(state: State<AppState>) -> bool {
    state.is_unlocked.lock().map(|u| *u).unwrap_or(false)
}

#[tauri::command]
fn get_media_state(state: State<AppState>) -> MediaState {
    state.media.lock().map(|m| m.clone()).unwrap_or_default()
}

#[tauri::command]
fn lock_and_save_position(app: AppHandle) {
    set_unlock_mode_internal(&app, false);
}

#[tauri::command]
fn adjust_offset(app: AppHandle, delta_ms: i64) -> Result<AppConfig, String> {
    adjust_offset_internal(&app, delta_ms).ok_or_else(|| "Failed to update offset".to_string())
}

#[tauri::command]
async fn fetch_lyrics(
    app: AppHandle,
    title: String,
    artist: String,
    duration_ms: i64,
) -> Result<LyricsResult, String> {
    lyrics::fetch_lyrics(&app, &title, &artist, duration_ms).await
}

#[tauri::command]
fn media_play_pause() -> Result<(), String> {
    smtc::media_play_pause()
}

#[tauri::command]
fn media_next() -> Result<(), String> {
    smtc::media_next()
}

#[tauri::command]
fn media_prev() -> Result<(), String> {
    smtc::media_prev()
}

#[tauri::command]
fn media_toggle_shuffle() -> Result<bool, String> {
    smtc::media_toggle_shuffle()
}

#[tauri::command]
fn system_volume_step(direction: String) -> Result<(), String> {
    smtc::system_volume_step(&direction)
}

#[tauri::command]
fn close_mini_player(app: AppHandle, state: State<AppState>) {
    if let Some(mini) = app.get_webview_window("mini-player") {
        if let Ok(mut cfg) = state.config.lock() {
            if let Ok(pos) = mini.outer_position() {
                if is_position_on_screen(&mini, pos.x, pos.y) {
                    cfg.mini_x = Some(pos.x);
                    cfg.mini_y = Some(pos.y);
                }
            }
            if let Ok(size) = mini.outer_size() {
                if size.width >= 360 && size.height >= 50 && size.height <= 120 {
                    cfg.mini_width = Some(size.width);
                    cfg.mini_height = Some(size.height);
                }
            }
        }
        let _ = mini.hide();
    }
    if let Ok(mut cfg) = state.config.lock() {
        cfg.mini_player_visible = false;
        let _ = save_config(&app, &cfg);
        let _ = app.emit("config-update", &*cfg);
    }
    sync_tray_state(&app);
}

#[tauri::command]
fn toggle_overlay_cmd(app: AppHandle) {
    toggle_overlay_visibility(&app);
}

#[tauri::command]
fn toggle_unlock_mode_cmd(app: AppHandle) {
    toggle_unlock_mode(&app);
}

#[tauri::command]
fn save_mini_player_position(app: AppHandle, state: State<AppState>) {
    if let Some(mini) = app.get_webview_window("mini-player") {
        if let Ok(mut cfg) = state.config.lock() {
            if let Ok(pos) = mini.outer_position() {
                if is_position_on_screen(&mini, pos.x, pos.y) {
                    cfg.mini_x = Some(pos.x);
                    cfg.mini_y = Some(pos.y);
                }
            }
            if let Ok(size) = mini.outer_size() {
                if size.width >= 360 && size.height >= 50 && size.height <= 120 {
                    cfg.mini_width = Some(size.width);
                    cfg.mini_height = Some(size.height);
                }
            }
            let _ = save_config(&app, &cfg);
        }
    }
}

pub fn save_all_positions(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if let Ok(mut cfg) = state.config.lock() {
        if let Some(mini) = app.get_webview_window("mini-player") {
            if let Ok(pos) = mini.outer_position() {
                if is_position_on_screen(&mini, pos.x, pos.y) {
                    cfg.mini_x = Some(pos.x);
                    cfg.mini_y = Some(pos.y);
                }
            }
            if let Ok(size) = mini.outer_size() {
                if size.width >= 360 && size.height >= 50 && size.height <= 120 {
                    cfg.mini_width = Some(size.width);
                    cfg.mini_height = Some(size.height);
                }
            }
        }
        let _ = save_config(app, &cfg);
    };
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shortcut_unlock = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyM);
    let shortcut_toggle = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyL);
    let shortcut_mini = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state == ShortcutState::Pressed {
                        if shortcut == &shortcut_unlock {
                            toggle_unlock_mode(app);
                        } else if shortcut == &shortcut_toggle {
                            toggle_overlay_visibility(app);
                        } else if shortcut == &shortcut_mini {
                            toggle_mini_player(app);
                        }
                    }
                })
                .build(),
        )
        .on_window_event(|window, event| {
            if window.label() == "mini-player" {
                let app = window.app_handle();
                if let Some(state) = app.try_state::<AppState>() {
                    match event {
                        tauri::WindowEvent::Moved(pos) => {
                            if pos.x > -10000 && pos.y > -10000 {
                                if let Ok(mut cfg) = state.config.lock() {
                                    cfg.mini_x = Some(pos.x);
                                    cfg.mini_y = Some(pos.y);
                                }
                            }
                        }
                        tauri::WindowEvent::Resized(size) => {
                            if size.width >= 360 && size.height >= 50 && size.height <= 120 {
                                if let Ok(mut cfg) = state.config.lock() {
                                    cfg.mini_width = Some(size.width);
                                    cfg.mini_height = Some(size.height);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            let initial_config = load_config(&handle);
            let config_arc = Arc::new(Mutex::new(initial_config.clone()));
            let media_arc = Arc::new(Mutex::new(MediaState::default()));
            let unlocked_arc = Arc::new(Mutex::new(false));

            app.manage(AppState {
                config: config_arc.clone(),
                media: media_arc.clone(),
                is_unlocked: unlocked_arc.clone(),
            });

            if let Some(window) = app.get_webview_window("main") {
                if let (Some(w), Some(h)) = (initial_config.width, initial_config.height) {
                    if w >= 300 && h >= 90 {
                        let _ = window.set_size(Size::Physical(PhysicalSize {
                            width: w,
                            height: h,
                        }));
                    }
                }
                if let (Some(x), Some(y)) = (initial_config.x, initial_config.y) {
                    if is_position_on_screen(&window, x, y) {
                        let _ = window.set_position(Position::Physical(PhysicalPosition { x, y }));
                    } else {
                        position_bottom_center(&window);
                    }
                } else {
                    position_bottom_center(&window);
                }

                // Default State: Locked (Full Ghost Mode / 100% click-through)
                let _ = window.set_ignore_cursor_events(true);

                if !initial_config.overlay_visible {
                    let _ = window.hide();
                }
            }

            if let Some(mini) = app.get_webview_window("mini-player") {
                let _ = mini.set_maximizable(false);
                if let (Some(mw), Some(mh)) = (initial_config.mini_width, initial_config.mini_height) {
                    if mw >= 360 && mh >= 50 && mh <= 120 {
                        let _ = mini.set_size(Size::Physical(PhysicalSize {
                            width: mw,
                            height: mh,
                        }));
                    }
                }
                if let (Some(mx), Some(my)) = (initial_config.mini_x, initial_config.mini_y) {
                    if is_position_on_screen(&mini, mx, my) {
                        let _ = mini.set_position(Position::Physical(PhysicalPosition { x: mx, y: my }));
                    } else {
                        position_mini_top_center(&mini);
                    }
                } else {
                    position_mini_top_center(&mini);
                }

                if !initial_config.mini_player_visible {
                    let _ = mini.hide();
                }
            }

            let tray_handles = tray::build_tray(&handle, &config_arc)?;
            app.manage(tray_handles);

            let _ = handle.global_shortcut().register(shortcut_unlock);
            let _ = handle.global_shortcut().register(shortcut_toggle);
            let _ = handle.global_shortcut().register(shortcut_mini);

            let smtc_app = handle.clone();
            smtc::start_smtc_monitor(handle.clone(), media_arc, move |media_state| {
                if let Some(handles) = smtc_app.try_state::<TrayHandles>() {
                    handles.update_now_playing(media_state);
                }
            });

            fullscreen::start_fullscreen_monitor(handle, config_arc, unlocked_arc);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            get_unlock_mode,
            get_media_state,
            lock_and_save_position,
            adjust_offset,
            fetch_lyrics,
            media_play_pause,
            media_next,
            media_prev,
            media_toggle_shuffle,
            system_volume_step,
            toggle_overlay_cmd,
            toggle_unlock_mode_cmd,
            close_mini_player,
            save_mini_player_position,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GhostLyrics");
}
