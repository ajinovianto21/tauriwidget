use crate::config::{AppConfig, DisplayMode, FontSize};
use crate::smtc::{self, MediaState};
use std::sync::{Arc, Mutex};
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

pub struct TrayHandles {
    pub now_playing: MenuItem<tauri::Wry>,
    pub unlock_mode: CheckMenuItem<tauri::Wry>,
    pub show_overlay: CheckMenuItem<tauri::Wry>,
    pub show_mini_player: CheckMenuItem<tauri::Wry>,
    pub mode_one_line: CheckMenuItem<tauri::Wry>,
    pub mode_two_line: CheckMenuItem<tauri::Wry>,
    pub font_small: CheckMenuItem<tauri::Wry>,
    pub font_medium: CheckMenuItem<tauri::Wry>,
    pub font_large: CheckMenuItem<tauri::Wry>,
    pub auto_hide: CheckMenuItem<tauri::Wry>,
    pub romanize_korean: CheckMenuItem<tauri::Wry>,
}

impl TrayHandles {
    pub fn sync_config(&self, config: &AppConfig, is_unlocked: bool) {
        let _ = self.unlock_mode.set_checked(is_unlocked);
        let _ = self.show_overlay.set_checked(config.overlay_visible);
        let _ = self
            .show_mini_player
            .set_checked(config.mini_player_visible);
        let _ = self
            .mode_one_line
            .set_checked(config.display_mode == DisplayMode::OneLine);
        let _ = self
            .mode_two_line
            .set_checked(config.display_mode == DisplayMode::TwoLine);
        let _ = self
            .font_small
            .set_checked(config.font_size == FontSize::Small);
        let _ = self
            .font_medium
            .set_checked(config.font_size == FontSize::Medium);
        let _ = self
            .font_large
            .set_checked(config.font_size == FontSize::Large);
        let _ = self.auto_hide.set_checked(config.auto_hide_fullscreen);
        let _ = self.romanize_korean.set_checked(config.romanize_korean);
    }

    pub fn update_now_playing(&self, media: &MediaState) {
        let label = if !media.has_active_session || media.title.trim().is_empty() {
            "Now Playing: Idle".to_string()
        } else if media.artist.trim().is_empty() {
            format!("Now Playing: {}", truncate_str(&media.title, 42))
        } else {
            format!(
                "Now Playing: {}",
                truncate_str(&format!("{} - {}", media.title, media.artist), 45)
            )
        };
        let _ = self.now_playing.set_text(label);
    }
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let head: String = chars[..max_chars.saturating_sub(3)].iter().collect();
        format!("{head}...")
    }
}

pub fn build_tray(
    app: &AppHandle,
    config: &Arc<Mutex<AppConfig>>,
) -> Result<TrayHandles, tauri::Error> {
    let cfg = config.lock().map(|c| c.clone()).unwrap_or_default();

    let now_playing =
        MenuItem::with_id(app, "now_playing", "Now Playing: Idle", false, None::<&str>)?;
    let play_pause = MenuItem::with_id(app, "play_pause", "Play / Pause", true, None::<&str>)?;
    let next_track = MenuItem::with_id(app, "next_track", "Next Track", true, None::<&str>)?;
    let prev_track = MenuItem::with_id(app, "prev_track", "Previous Track", true, None::<&str>)?;

    let unlock_mode = CheckMenuItem::with_id(
        app,
        "unlock_mode",
        "Unlock Position & Controls (Ctrl+Alt+M)",
        true,
        false,
        None::<&str>,
    )?;
    let show_overlay = CheckMenuItem::with_id(
        app,
        "show_overlay",
        "Show Lyrics Overlay (Ctrl+Alt+L)",
        true,
        cfg.overlay_visible,
        None::<&str>,
    )?;
    let show_mini_player = CheckMenuItem::with_id(
        app,
        "show_mini_player",
        "Show Widget (Ctrl+Alt+P)",
        true,
        cfg.mini_player_visible,
        None::<&str>,
    )?;

    let mode_one_line = CheckMenuItem::with_id(
        app,
        "mode_one_line",
        "1 Line",
        true,
        cfg.display_mode == DisplayMode::OneLine,
        None::<&str>,
    )?;
    let mode_two_line = CheckMenuItem::with_id(
        app,
        "mode_two_line",
        "2 Lines (Current + Next)",
        true,
        cfg.display_mode == DisplayMode::TwoLine,
        None::<&str>,
    )?;
    let display_submenu =
        Submenu::with_items(app, "Display Mode", true, &[&mode_one_line, &mode_two_line])?;

    let font_small = CheckMenuItem::with_id(
        app,
        "font_small",
        "Small (20px)",
        true,
        cfg.font_size == FontSize::Small,
        None::<&str>,
    )?;
    let font_medium = CheckMenuItem::with_id(
        app,
        "font_medium",
        "Medium (26px)",
        true,
        cfg.font_size == FontSize::Medium,
        None::<&str>,
    )?;
    let font_large = CheckMenuItem::with_id(
        app,
        "font_large",
        "Large (32px)",
        true,
        cfg.font_size == FontSize::Large,
        None::<&str>,
    )?;
    let font_submenu = Submenu::with_items(
        app,
        "Font Size",
        true,
        &[&font_small, &font_medium, &font_large],
    )?;

    let offset_minus = MenuItem::with_id(app, "offset_minus", "-0.5s", true, None::<&str>)?;
    let offset_reset = MenuItem::with_id(app, "offset_reset", "Reset (0s)", true, None::<&str>)?;
    let offset_plus = MenuItem::with_id(app, "offset_plus", "+0.5s", true, None::<&str>)?;
    let offset_submenu = Submenu::with_items(
        app,
        "Sync Offset",
        true,
        &[&offset_minus, &offset_reset, &offset_plus],
    )?;

    let auto_hide = CheckMenuItem::with_id(
        app,
        "auto_hide",
        "Auto-Hide on Fullscreen",
        true,
        cfg.auto_hide_fullscreen,
        None::<&str>,
    )?;
    let romanize_korean = CheckMenuItem::with_id(
        app,
        "romanize_korean",
        "Romanize Korean Lyrics",
        true,
        cfg.romanize_korean,
        None::<&str>,
    )?;

    let center = MenuItem::with_id(
        app,
        "center_widget",
        "Center Widget at Top",
        true,
        None::<&str>,
    )?;
    let reset_pos = MenuItem::with_id(
        app,
        "reset_pos",
        "Reset Lyrics to Bottom-Center",
        true,
        None::<&str>,
    )?;
    let reminders = MenuItem::with_id(
        app,
        "reminders",
        "Pause / Resume Reminders",
        true,
        None::<&str>,
    )?;
    let settings = MenuItem::with_id(app, "settings", "Widget Settings", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    let menu = Menu::with_items(
        app,
        &[
            &now_playing,
            &play_pause,
            &next_track,
            &prev_track,
            &sep1,
            &unlock_mode,
            &show_overlay,
            &show_mini_player,
            &reminders,
            &settings,
            &display_submenu,
            &font_submenu,
            &offset_submenu,
            &romanize_korean,
            &auto_hide,
            &sep2,
            &center,
            &reset_pos,
            &quit,
        ],
    )?;

    let icon = Image::from_bytes(include_bytes!("../icons/32x32.png"))?;

    TrayIconBuilder::with_id("ghostlyrics-tray")
        .icon(icon)
        .tooltip("GhostLyrics")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id.as_ref();
            match id {
                "play_pause" => {
                    let _ = smtc::media_play_pause();
                }
                "next_track" => {
                    let _ = smtc::media_next();
                }
                "prev_track" => {
                    let _ = smtc::media_prev();
                }
                "unlock_mode" => {
                    crate::toggle_unlock_mode(app);
                }
                "show_overlay" => {
                    crate::toggle_overlay_visibility(app);
                }
                "show_mini_player" => {
                    crate::toggle_mini_player(app);
                }
                "mode_one_line" => {
                    crate::update_display_mode(app, DisplayMode::OneLine);
                }
                "mode_two_line" => {
                    crate::update_display_mode(app, DisplayMode::TwoLine);
                }
                "font_small" => {
                    crate::update_font_size(app, FontSize::Small);
                }
                "font_medium" => {
                    crate::update_font_size(app, FontSize::Medium);
                }
                "font_large" => {
                    crate::update_font_size(app, FontSize::Large);
                }
                "offset_minus" => {
                    crate::adjust_offset_internal(app, -500);
                }
                "offset_reset" => {
                    crate::set_offset_internal(app, 0);
                }
                "offset_plus" => {
                    crate::adjust_offset_internal(app, 500);
                }
                "auto_hide" => {
                    crate::toggle_auto_hide(app);
                }
                "romanize_korean" => {
                    crate::toggle_romanize_korean(app);
                }
                "center_widget" => {
                    if let Some(mini) = app.get_webview_window("mini-player") {
                        let _ = crate::widget::center_at_top(&mini);
                    }
                }
                "reset_pos" => {
                    crate::reset_window_position(app);
                }
                "settings" => {
                    show_widget(app);
                    let _ = app.emit_to("mini-player", "widget-settings", ());
                }
                "reminders" => {
                    let _ = app.emit_to("mini-player", "widget-pause", ());
                }
                "quit" => {
                    let _ = app.emit_to("mini-player", "widget-quit", ());
                    let handle = app.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_secs(1));
                        handle.exit(0);
                    });
                }
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_widget(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(TrayHandles {
        now_playing,
        unlock_mode,
        show_overlay,
        show_mini_player,
        mode_one_line,
        mode_two_line,
        font_small,
        font_medium,
        font_large,
        auto_hide,
        romanize_korean,
    })
}

fn show_widget(app: &AppHandle) {
    let visible = app
        .state::<crate::AppState>()
        .config
        .lock()
        .unwrap()
        .mini_player_visible;
    if !visible {
        crate::toggle_mini_player(app);
    } else if let Some(mini) = app.get_webview_window("mini-player") {
        let _ = mini.show();
    }
}
