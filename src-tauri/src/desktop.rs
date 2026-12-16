use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetClassNameW, GetForegroundWindow, GetShellWindow, GetWindowLongW, GetWindowRect,
    IsIconic, IsWindowVisible, SetWindowPos, ShowWindow, WindowFromPoint, GA_ROOT, GWL_EXSTYLE,
    HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    SW_SHOWNOACTIVATE, WS_EX_TOPMOST,
};

fn is_desktop(hwnd: HWND) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    unsafe {
        if hwnd == GetShellWindow() {
            return true;
        }
        let mut name = [0u16; 64];
        let len = GetClassNameW(hwnd, &mut name);
        matches!(
            String::from_utf16_lossy(&name[..len as usize]).as_str(),
            "Progman" | "WorkerW"
        )
    }
}

fn topmost(hwnd: HWND) -> bool {
    unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST.0 != 0 }
}

fn reorder(hwnd: HWND, after: HWND) -> bool {
    unsafe {
        SetWindowPos(
            hwnd,
            after,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )
        .is_ok()
    }
}

// A desktop layer can cover the widget without minimizing it or receiving focus.
// Hit-test the opaque center, not the transparent corners or the cursor location.
fn covering_window(hwnd: HWND) -> HWND {
    let mut rect = RECT::default();
    unsafe {
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return HWND::default();
        }
        let center = POINT {
            x: (rect.left + rect.right) / 2,
            y: (rect.top + rect.bottom) / 2,
        };
        GetAncestor(WindowFromPoint(center), GA_ROOT)
    }
}

#[derive(Default)]
pub struct DesktopLayer {
    lifted: bool,
    host: Option<HWND>,
}

impl DesktopLayer {
    pub fn sync(&mut self, hwnd: HWND, pinned: bool, visible: bool) {
        self.sync_with(
            hwnd,
            pinned,
            visible,
            unsafe { GetForegroundWindow() },
            is_desktop,
        );
    }

    fn sync_with(
        &mut self,
        hwnd: HWND,
        pinned: bool,
        visible: bool,
        fg: HWND,
        desktop: impl Fn(HWND) -> bool,
    ) {
        if visible {
            unsafe {
                if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }
            }
        }
        if pinned {
            self.lifted = false;
            self.host = None;
            if visible && !topmost(hwnd) {
                reorder(hwnd, HWND_TOPMOST);
            }
            return;
        }
        let cover = if visible {
            covering_window(hwnd)
        } else {
            HWND::default()
        };
        let covered = desktop(cover);
        // The shell may keep its topmost band while the taskbar has focus.
        // Remember the host so our own successful lift doesn't trigger a demotion.
        if covered {
            self.host = Some(cover);
        }
        let raised_host = self
            .host
            .is_some_and(|h| desktop(h) && topmost(h) && unsafe { IsWindowVisible(h).as_bool() });
        if visible && (desktop(fg) || covered || raised_host) {
            if covered || !self.lifted || !topmost(hwnd) {
                self.lifted = reorder(hwnd, HWND_TOPMOST);
            }
        } else if self.lifted && (fg != hwnd || !visible) {
            // Demotion alone puts the widget above other non-topmost windows.
            // Place it behind the application the user just returned to as well.
            if reorder(hwnd, HWND_NOTOPMOST) {
                self.lifted = false;
                self.host = None;
                if visible && !fg.0.is_null() && !topmost(fg) {
                    reorder(hwnd, fg);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, SW_HIDE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
    };

    struct TestWindow(HWND);

    impl TestWindow {
        fn new() -> Self {
            unsafe {
                let hwnd = CreateWindowExW(
                    WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                    w!("BUTTON"),
                    w!("GhostLyrics test"),
                    WS_POPUP,
                    80,
                    360,
                    48,
                    48,
                    None,
                    None,
                    None,
                    None,
                )
                .unwrap();
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                Self(hwnd)
            }
        }
    }

    impl Drop for TestWindow {
        fn drop(&mut self) {
            unsafe {
                let _ = DestroyWindow(self.0);
            }
        }
    }

    #[test]
    #[ignore = "requires an interactive Windows desktop"]
    fn desktop_cover_and_restore() {
        let widget = TestWindow::new();
        let application = TestWindow::new();
        let shell = TestWindow::new();
        let mut layer = DesktopLayer::default();
        let is_shell = |window| window == shell.0;
        let focus = unsafe { GetForegroundWindow() };

        // Shell covers the widget without becoming foreground or minimizing it.
        assert!(reorder(shell.0, HWND_TOPMOST));
        assert_eq!(covering_window(widget.0), shell.0);
        for _ in 0..3 {
            layer.sync_with(widget.0, false, true, application.0, is_shell);
            assert_eq!(covering_window(widget.0), widget.0);
            assert!(topmost(widget.0));
        }

        // A late shell reordering during the transition must also be repaired.
        assert!(reorder(shell.0, HWND_TOPMOST));
        layer.sync_with(widget.0, false, true, shell.0, is_shell);
        assert_eq!(covering_window(widget.0), widget.0);

        unsafe {
            let _ = ShowWindow(shell.0, SW_HIDE);
        }
        layer.sync_with(widget.0, false, true, application.0, is_shell);
        assert!(!topmost(widget.0));
        assert_eq!(covering_window(widget.0), application.0);
        assert_eq!(unsafe { GetForegroundWindow() }, focus);

        unsafe {
            let _ = ShowWindow(widget.0, SW_HIDE);
        }
        layer.sync_with(widget.0, false, false, shell.0, is_shell);
        assert!(!unsafe { IsWindowVisible(widget.0).as_bool() });
        layer.sync_with(widget.0, true, true, application.0, is_shell);
        assert!(topmost(widget.0));
    }
}
