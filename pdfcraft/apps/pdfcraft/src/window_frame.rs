//! Keeps the custom (integrated) title bar's undecorated window truly borderless on Windows
//! (#8845, #8793, #9040).
//!
//! winit 0.30 gives an undecorated window the `WS_CAPTION | WS_BORDER` styles and hides the
//! non-client area by spreading the client rect over it (`WM_NCCALCSIZE`). On some systems the
//! desktop compositor still reserves that frame for the window surface: the content is drawn
//! offset by the caption and border, leaving a black bar at the top, while the pointer keeps the
//! un-offset client coordinates, so a click lands above the control that is drawn under it.
//!
//! PhotoCraft (storytold/photocraft#2401, #2246), VectorCraft, FigCraft and DesignCraft fixed the
//! same symptom the same way: strip `WS_CAPTION`/`WS_BORDER` and have Windows recalculate the
//! frame. winit puts the styles back whenever it changes the window flags (maximize, restore,
//! ...), so the guard runs every frame; once they are gone it only reads the style.
//!
//! A window without `WS_CAPTION` that is maximized also keeps the rectangle of a framed one, which reaches past
//! the monitor's edges by the frame's width. Windows takes such a window for a full-screen one and lets it cover
//! the taskbar; so the guard also keeps a maximized window to the monitor's work area, the screen without the
//! taskbar.
//!
//! The Windows calls go through safe `winsafe` wrappers; the workspace forbids `unsafe`, and
//! winsafe cannot wrap a raw handle without it, so the window is found among the UI thread's
//! windows by its handle, as `window_placement` does.

use std::sync::Weak;

use winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
use winsafe::{HWND, HwndPlace, POINT, RECT, SIZE, co};

/// A guard that keeps `window` borderless; call it once per frame on the UI thread. `None` when
/// the window's handle is not a Win32 one.
pub(super) fn guard(window: &std::sync::Arc<winit::window::Window>) -> Option<Box<dyn FnMut()>> {
    let RawWindowHandle::Win32(raw) = window.window_handle().ok()?.as_raw() else { return None };
    let target = raw.hwnd.get();
    let root: Weak<winit::window::Window> = std::sync::Arc::downgrade(window);
    let guard = move || {
        // The window is gone once the app is closing.
        if root.upgrade().is_none() {
            return;
        }
        let _ = winsafe::EnumThreadWindows(winsafe::GetCurrentThreadId(), |hwnd| {
            if hwnd.ptr() as isize == target {
                strip(&hwnd);
            }
            true
        });
    };
    guard();
    Some(Box::new(guard))
}

/// Removes `WS_CAPTION`/`WS_BORDER` and has Windows recalculate the frame, and keeps a maximized window off the
/// taskbar. A no-op once the styles are gone and the window is where it belongs, so it is cheap to call every frame.
fn strip(hwnd: &HWND) {
    keep_off_the_taskbar(hwnd);
    let style = hwnd.style();
    let without = borderless(style);
    if without.raw() == style.raw() {
        return;
    }
    hwnd.set_style(without);
    let _ = hwnd.SetWindowPos(
        HwndPlace::None,
        POINT::new(),
        SIZE::new(),
        co::SWP::FRAMECHANGED | co::SWP::NOMOVE | co::SWP::NOSIZE | co::SWP::NOZORDER | co::SWP::NOACTIVATE,
    );
}

/// A maximized window is moved to fill its monitor's work area exactly.
fn keep_off_the_taskbar(hwnd: &HWND) {
    if !hwnd.IsZoomed() {
        return;
    }
    let Ok(window) = hwnd.GetWindowRect() else { return };
    let Ok(monitor) = hwnd.MonitorFromWindow(co::MONITOR::DEFAULTTONEAREST).GetMonitorInfo() else { return };
    if let Some(r) = maximized_bounds(window, monitor.rcWork, monitor.rcMonitor) {
        let _ = hwnd.SetWindowPos(
            HwndPlace::None,
            POINT { x: r.left, y: r.top },
            SIZE { cx: r.right - r.left, cy: r.bottom - r.top },
            co::SWP::NOZORDER | co::SWP::NOACTIVATE | co::SWP::FRAMECHANGED,
        );
    }
}

/// Where a maximized `window` belongs: the `work` area, when it is somewhere else. A work area as large as the
/// `monitor` (no taskbar, or one that hides itself) is left to Windows.
fn maximized_bounds(window: RECT, work: RECT, monitor: RECT) -> Option<RECT> {
    // A borderless window can sit a pixel or two off the work area; comparing within a tolerance keeps the guard
    // from resizing it every frame (a visible fight) once it is in place, and leaves an auto-hiding taskbar (whose
    // work area is all but a sliver of the monitor) to the OS.
    let near = |a: i32, b: i32| (a - b).abs() <= 2;
    let same = |r: RECT, s: RECT| near(r.left, s.left) && near(r.top, s.top) && near(r.right, s.right) && near(r.bottom, s.bottom);
    if same(work, monitor) || same(window, work) || work.right <= work.left || work.bottom <= work.top {
        return None;
    }
    Some(work)
}

/// `style` without the OS title bar and frame (`WS_CAPTION`, which already includes `WS_BORDER`).
/// The sizing border (`WS_THICKFRAME`) stays, so edge resizing and Aero snap keep working.
fn borderless(style: co::WS) -> co::WS {
    style & !(co::WS::CAPTION | co::WS::BORDER)
}

#[cfg(test)]
mod tests {
    use super::{borderless, maximized_bounds};
    use winsafe::{RECT, co};

    /// A maximized window reaches past the monitor by its frame; it is brought inside the work area, off the
    /// taskbar, and left alone once there or when there is no taskbar to keep clear.
    #[test]
    fn a_maximized_window_is_kept_off_the_taskbar() {
        let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let work = RECT { bottom: 1040, ..monitor };
        let maximized = RECT { left: -8, top: -8, right: 1928, bottom: 1088 };
        let fitted = maximized_bounds(maximized, work, monitor).unwrap();
        assert!(fitted.bottom <= work.bottom && fitted.top >= monitor.top, "inside the work area: {fitted}");
        assert!(maximized_bounds(fitted, work, monitor).is_none(), "settled once inside");
        assert!(maximized_bounds(maximized, monitor, monitor).is_none(), "no taskbar to keep clear");
        // A window a pixel or two off the work area is already in place: no per-frame fight.
        let off_by_one = RECT { left: 1, top: -1, right: 1919, bottom: 1041 };
        assert!(maximized_bounds(off_by_one, work, monitor).is_none(), "close enough is left alone");
        // An auto-hiding taskbar reserves only a sliver, so the work area is all but a couple of pixels of the monitor.
        let sliver = RECT { bottom: 1079, ..monitor };
        assert!(maximized_bounds(maximized, sliver, monitor).is_none(), "an auto-hiding taskbar is left to the OS");
    }

    #[test]
    fn the_borderless_style_drops_the_caption_and_border_only() {
        // `WS_CAPTION` is 0x00c0_0000 and already contains `WS_BORDER` (0x0080_0000).
        let decorated = co::WS::CAPTION | co::WS::BORDER | co::WS::SYSMENU | co::WS::THICKFRAME | co::WS::MAXIMIZEBOX | co::WS::MINIMIZEBOX;
        let bare = borderless(decorated);
        assert!(!bare.has(co::WS::CAPTION), "caption gone");
        assert!(!bare.has(co::WS::BORDER), "border gone");
        assert!(bare.has(co::WS::THICKFRAME), "edge resizing kept");
        assert!(bare.has(co::WS::MAXIMIZEBOX) && bare.has(co::WS::SYSMENU), "window buttons kept");
        // Already borderless: unchanged, so the per-frame call does nothing.
        assert_eq!(bare.raw(), borderless(bare).raw());
    }
}
