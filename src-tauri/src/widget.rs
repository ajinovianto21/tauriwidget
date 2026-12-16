use serde_json::Value;
use std::{
    fs, io,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, State, WebviewWindow};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};

use tauri_plugin_autostart::ManagerExt;

pub struct Store {
    path: PathBuf,
    data: Mutex<Value>,
    pinned: AtomicBool,
}

impl Store {
    pub fn open(app: &AppHandle) -> Result<Self, Box<dyn std::error::Error>> {
        let dir = app.path().app_local_data_dir()?;
        fs::create_dir_all(&dir)?;
        let path = dir.join(if cfg!(debug_assertions) {
            "state.dev.json"
        } else {
            "state.json"
        });
        let data = match fs::read(&path) {
            Ok(bytes) => match serde_json::from_slice::<Value>(&bytes) {
                Ok(value) if value.is_object() => value,
                _ => {
                    fs::rename(&path, dir.join(format!("state-{}.bak", std::process::id())))?;
                    Value::Null
                }
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => Value::Null,
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            path,
            pinned: AtomicBool::new(data["window"]["isPinned"].as_bool().unwrap_or(true)),
            data: Mutex::new(data),
        })
    }

    pub fn is_pinned(&self) -> bool {
        self.pinned.load(Ordering::Relaxed)
    }

    pub fn pause_fullscreen(&self) -> bool {
        self.data.lock().unwrap()["settings"]["autoPauseFullscreen"]
            .as_bool()
            .unwrap_or(true)
    }

    pub fn snapshot(&self) -> Value {
        self.data.lock().unwrap().clone()
    }
}

#[tauri::command]
pub fn load_widget(store: State<Store>) -> Value {
    store.snapshot()
}

#[tauri::command]
pub fn save_widget(
    window: WebviewWindow,
    store: State<Store>,
    mut data: Value,
) -> Result<(), String> {
    // The left edge changes on every resize. Persist the physical center instead.
    if let (Ok(pos), Ok(size)) = (window.outer_position(), window.outer_size()) {
        if pos.x > -10000 && pos.y > -10000 && !window.is_minimized().unwrap_or(false) {
            data["window"]["centerX"] = (pos.x + size.width as i32 / 2).into();
            data["window"]["y"] = pos.y.into();
        }
    }
    let mut current = store.data.lock().map_err(|e| e.to_string())?;
    let temp = store.path.with_extension("tmp");
    let bytes = serde_json::to_vec_pretty(&data).map_err(|e| e.to_string())?;
    fs::write(&temp, bytes)
        .and_then(|_| fs::rename(temp, &store.path))
        .map_err(|e| e.to_string())?;
    *current = data;
    Ok(())
}

#[tauri::command]
pub fn set_startup(
    app: AppHandle,
    enabled: Option<bool>,
    first_run: Option<bool>,
) -> Result<bool, String> {
    let launcher = app.autolaunch();
    let enabled =
        enabled.or_else(|| (first_run == Some(true) && !cfg!(debug_assertions)).then_some(true));
    match enabled {
        Some(true) => launcher.enable(),
        Some(false) => launcher.disable(),
        None => Ok(()),
    }
    .map_err(|e| e.to_string())?;
    launcher.is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn pin_widget(window: WebviewWindow, store: State<Store>, pinned: bool) -> Result<(), String> {
    window
        .set_always_on_top(pinned)
        .map_err(|e| e.to_string())?;
    store.pinned.store(pinned, Ordering::Relaxed);
    Ok(())
}

fn centered_left(center: i32, width: i32, left: i32, available: i32) -> i32 {
    (center - width / 2).clamp(left, left + (available - width).max(0))
}

fn top_center(window: &WebviewWindow, monitor: &Monitor) -> tauri::Result<()> {
    let area = monitor.work_area();
    let width = window.outer_size()?.width as i32;
    let x = area.position.x + (area.size.width as i32 - width) / 2;
    let y = area.position.y + (16.0 * monitor.scale_factor()).round() as i32;
    window.set_position(PhysicalPosition { x, y })
}

pub fn center_at_top(window: &WebviewWindow) -> tauri::Result<()> {
    if let Some(mon) = window.current_monitor()?.or(window.primary_monitor()?) {
        top_center(window, &mon)?;
    }
    Ok(())
}

pub fn position_on_start(window: &WebviewWindow, saved: &Value) -> tauri::Result<()> {
    // Older versions saved only the drifting left edge. Recenter those once.
    if let (Some(x), Some(y)) = (saved["centerX"].as_i64(), saved["y"].as_i64()) {
        let (x, y) = (x as i32, y as i32);
        for monitor in window.available_monitors()? {
            let area = monitor.work_area();
            if (area.position.x..area.position.x + area.size.width as i32).contains(&x)
                && (area.position.y..area.position.y + area.size.height as i32).contains(&y)
            {
                let width = window.outer_size()?.width as i32;
                let x = centered_left(x, width, area.position.x, area.size.width as i32);
                return window.set_position(PhysicalPosition { x, y });
            }
        }
    }
    if let Some(mon) = window.primary_monitor()? {
        top_center(window, &mon)?;
    }
    Ok(())
}

#[tauri::command]
pub fn resize_widget(window: WebviewWindow, width: u32, height: u32) -> Result<(), String> {
    let mon = window
        .current_monitor()
        .map_err(|e| e.to_string())?
        .ok_or("No monitor for widget")?;
    let pos = window.outer_position().map_err(|e| e.to_string())?;
    let size = window.outer_size().map_err(|e| e.to_string())?;
    let area = mon.work_area();
    let w = (width as f64 * mon.scale_factor()).round() as i32;
    let h = (height as f64 * mon.scale_factor()).round() as i32;
    let x = centered_left(
        pos.x + size.width as i32 / 2,
        w,
        area.position.x,
        area.size.width as i32,
    );
    let y = pos.y.clamp(
        area.position.y,
        area.position.y + (area.size.height as i32 - h).max(0),
    );
    let raw = window.hwnd().map_err(|e| e.to_string())?;
    // Apply position and size in a single non-activating Windows operation.
    unsafe {
        SetWindowPos(
            HWND(raw.0),
            HWND::default(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::centered_left;

    #[test]
    fn preserves_center_through_repeated_resizes() {
        for left in [-1920, 0, 1920] {
            for scale in [1.0_f64, 1.25, 1.5, 1.75, 2.0] {
                let center = left + 960;
                let mut anchor = center;
                for logical in [300, 800, 300, 320, 800, 320, 300].repeat(10) {
                    let width = (logical as f64 * scale).round() as i32;
                    let x = centered_left(anchor, width, left, 1920);
                    anchor = x + width / 2;
                    assert_eq!(anchor, center);
                }
            }
        }
    }

    #[test]
    fn clamps_to_work_area_on_either_edge() {
        assert_eq!(centered_left(-1900, 800, -1920, 1920), -1920);
        assert_eq!(centered_left(-100, 800, -1920, 1920), -800);
        assert_eq!(centered_left(620, 300, 0, 1920), 470);
    }
}
