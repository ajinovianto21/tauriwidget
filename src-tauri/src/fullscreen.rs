use crate::config::AppConfig;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, IsWindowVisible,
    SetWindowPos, ShowWindow, GWL_EXSTYLE, GWL_STYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SW_SHOWNOACTIVATE, WS_CAPTION, WS_EX_TOPMOST,
};

#[derive(Clone, serde::Serialize)]
struct WidgetTick {
    fullscreen: bool,
    afk: bool,
}

fn is_afk() -> bool {
    const IDLE_MS: u32 = 5 * 60 * 1000;
    let mut input = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // Both Windows timestamps wrap after ~49.7 days. Only send a boolean to the UI.
    unsafe {
        GetLastInputInfo(&mut input).as_bool()
            && GetTickCount().wrapping_sub(input.dwTime) >= IDLE_MS
    }
}

fn is_ignored_system_class(class_name: &str) -> bool {
    matches!(
        class_name,
        "Progman"
            | "WorkerW"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "MultitaskingViewFrame"
            | "TaskSwitcherWnd"
            | "ForegroundStaging"
            | "XamlExplorerHostPopupWindow"
    )
}

fn restore_without_focus(window: &tauri::WebviewWindow) {
    if let Ok(raw) = window.hwnd() {
        unsafe {
            let hwnd = HWND(raw.0);
            if !IsWindowVisible(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }
}

fn ensure_topmost(window: &tauri::WebviewWindow) {
    restore_without_focus(window);
    if let Ok(raw) = window.hwnd() {
        let hwnd = HWND(raw.0);
        unsafe {
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
            if (ex_style & WS_EX_TOPMOST.0) == 0 {
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }
}

fn is_foreground_fullscreen(own_hwnd: HWND, mini_hwnd: Option<HWND>) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == own_hwnd {
            return false;
        }
        if let Some(m_hwnd) = mini_hwnd {
            if fg == m_hwnd {
                return false;
            }
        }
        if !IsWindowVisible(fg).as_bool() {
            return false;
        }

        let mut class_buf = [0u16; 64];
        let len = GetClassNameW(fg, &mut class_buf);
        if len > 0 {
            let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);
            if is_ignored_system_class(&class_name) {
                return false;
            }
        }

        // Ignore normal maximized desktop apps that have a titlebar (WS_CAPTION)
        let style = GetWindowLongW(fg, GWL_STYLE) as u32;
        if (style & WS_CAPTION.0) == WS_CAPTION.0 {
            return false;
        }

        let fg_monitor = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
        let mut fg_rect = RECT::default();
        if GetWindowRect(fg, &mut fg_rect).is_err() {
            return false;
        }

        let mut mon_info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(fg_monitor, &mut mon_info).as_bool() {
            return false;
        }

        let mon_rect = mon_info.rcMonitor;
        // True fullscreen covers exact monitor bounds (maximized windows usually start at mon_rect.top - 8)
        fg_rect.left <= mon_rect.left
            && fg_rect.top >= mon_rect.top - 2
            && fg_rect.top <= mon_rect.top
            && fg_rect.right >= mon_rect.right
            && fg_rect.bottom >= mon_rect.bottom
    }
}

pub fn start_fullscreen_monitor(
    app: AppHandle,
    config: Arc<Mutex<AppConfig>>,
    is_unlocked: Arc<Mutex<bool>>,
) {
    std::thread::spawn(move || {
        let mut fullscreen_streak: u8 = 0;
        let mut desktop = crate::desktop::DesktopLayer::default();
        let mut deadline = Instant::now();
        let mut hide_for_fullscreen = false;

        loop {
            // The desktop can move above the widget after the Show Desktop animation.
            // Recheck its stacking independently from the one-second wellness clock.
            std::thread::sleep(Duration::from_millis(200));
            let Some(mini) = app.get_webview_window("mini-player") else {
                continue;
            };
            let Ok(raw) = mini.hwnd() else {
                continue;
            };
            let mini_hwnd = HWND(raw.0);
            let store = app.state::<crate::widget::Store>();
            let mini_visible = config
                .lock()
                .map(|c| c.mini_player_visible)
                .unwrap_or(false);
            desktop.sync(
                mini_hwnd,
                store.is_pinned(),
                mini_visible && !hide_for_fullscreen,
            );
            if Instant::now() < deadline {
                continue;
            }
            deadline += Duration::from_secs(1);
            if deadline.elapsed() >= Duration::from_secs(1) {
                deadline = Instant::now() + Duration::from_secs(1);
            }

            let unlocked = is_unlocked.lock().map(|u| *u).unwrap_or(false);
            let (auto_hide, overlay_visible) = match config.lock() {
                Ok(c) => (c.auto_hide_fullscreen, c.overlay_visible),
                Err(_) => continue,
            };

            let Some(window) = app.get_webview_window("main") else {
                continue;
            };

            let Ok(raw_hwnd) = window.hwnd() else {
                continue;
            };
            let own_hwnd = HWND(raw_hwnd.0);
            let fullscreen_active = is_foreground_fullscreen(own_hwnd, Some(mini_hwnd));

            // Wellness runs independently of the overlay's auto-hide preference.
            let tick = WidgetTick {
                fullscreen: fullscreen_active,
                afk: is_afk(),
            };
            let _ = app.emit_to("mini-player", "widget-tick", tick);
            fullscreen_streak = if fullscreen_active && auto_hide && !unlocked {
                fullscreen_streak.saturating_add(1)
            } else {
                0
            };
            if fullscreen_streak >= 2 {
                if window.is_visible().unwrap_or(false) {
                    let _ = window.hide();
                }
            } else if overlay_visible {
                ensure_topmost(&window);
            }
            hide_for_fullscreen = fullscreen_streak >= 2 && store.pause_fullscreen();
            if hide_for_fullscreen && mini.is_visible().unwrap_or(false) {
                let _ = mini.hide();
            }
        }
    });
}
