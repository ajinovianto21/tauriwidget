use crate::config::AppConfig;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowLongW, GetWindowRect, IsWindowVisible,
    SetWindowPos, GWL_EXSTYLE, GWL_STYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    WS_CAPTION, WS_EX_TOPMOST,
};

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

fn ensure_topmost(window: &tauri::WebviewWindow) {
    if !window.is_visible().unwrap_or(false) {
        let _ = window.show();
    }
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
        let own_monitor = MonitorFromWindow(own_hwnd, MONITOR_DEFAULTTONEAREST);
        if fg_monitor != own_monitor {
            return false;
        }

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
        let mut hidden_by_fullscreen = false;
        let mut fullscreen_streak: u8 = 0;

        loop {
            std::thread::sleep(Duration::from_millis(1000));

            let unlocked = is_unlocked.lock().map(|u| *u).unwrap_or(false);
            let (auto_hide, overlay_visible, mini_visible) = match config.lock() {
                Ok(c) => (
                    c.auto_hide_fullscreen,
                    c.overlay_visible,
                    c.mini_player_visible,
                ),
                Err(_) => continue,
            };

            let Some(window) = app.get_webview_window("main") else {
                continue;
            };
            let mini_window = app.get_webview_window("mini-player");

            if !auto_hide || unlocked {
                fullscreen_streak = 0;
                hidden_by_fullscreen = false;
                if overlay_visible {
                    ensure_topmost(&window);
                }
                if mini_visible {
                    if let Some(ref mw) = mini_window {
                        ensure_topmost(mw);
                    }
                }
                continue;
            }

            let Ok(raw_hwnd) = window.hwnd() else {
                continue;
            };
            let own_hwnd = HWND(raw_hwnd.0);
            let mini_hwnd = mini_window
                .as_ref()
                .and_then(|mw| mw.hwnd().ok())
                .map(|h| HWND(h.0));

            let fullscreen_active = is_foreground_fullscreen(own_hwnd, mini_hwnd);

            if fullscreen_active {
                fullscreen_streak = fullscreen_streak.saturating_add(1);
                if fullscreen_streak >= 2 && !hidden_by_fullscreen {
                    hidden_by_fullscreen = true;
                    let _ = window.hide();
                    if let Some(ref mw) = mini_window {
                        let _ = mw.hide();
                    }
                }
            } else {
                fullscreen_streak = 0;
                if hidden_by_fullscreen {
                    hidden_by_fullscreen = false;
                }
                if overlay_visible {
                    ensure_topmost(&window);
                }
                if mini_visible {
                    if let Some(ref mw) = mini_window {
                        ensure_topmost(mw);
                    }
                }
            }
        }
    });
}
