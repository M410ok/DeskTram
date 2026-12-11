//! الشاشة الحالية وDPI الخاص بها.

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, HMONITOR, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN,
};

use crate::util::cursor_position;

/// شاشة المؤشر الحالي وDPI الخاص بها.
pub(crate) fn at_cursor() -> (wd_ui::overlay::Screen, u32) {
    let (x, y) = cursor_position();
    let monitor = unsafe {
        MonitorFromPoint(
            windows::Win32::Foundation::POINT { x, y },
            MONITOR_DEFAULTTONEAREST,
        )
    };
    screen_of(monitor)
}

/// شاشة النافذة الأمامية وDPI الخاص بها.
pub(crate) fn of_foreground() -> (wd_ui::overlay::Screen, u32) {
    let hwnd = unsafe { GetForegroundWindow() };
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    screen_of(monitor)
}

/// شاشة النافذة وDPI الخاص بها.
pub(crate) fn of_window(hwnd: HWND) -> (wd_ui::overlay::Screen, u32) {
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    screen_of(monitor)
}

fn screen_of(monitor: HMONITOR) -> (wd_ui::overlay::Screen, u32) {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut dpi = 96u32;
    unsafe {
        let _ = GetMonitorInfoW(monitor, &mut info);
        let mut dpi_y = 96u32;
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
    }
    let rect = info.rcMonitor;
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return (
            wd_ui::overlay::Screen {
                x: 0,
                y: 0,
                width: unsafe { GetSystemMetrics(SM_CXSCREEN) },
                height: unsafe { GetSystemMetrics(SM_CYSCREEN) },
            },
            96,
        );
    }
    (
        wd_ui::overlay::Screen {
            x: rect.left,
            y: rect.top,
            width: rect.right - rect.left,
            height: rect.bottom - rect.top,
        },
        dpi.max(96),
    )
}

/// هل تقع النقطة داخل شريط الحافة العلوية لشاشة تبدأ عند `screen_y`؟
pub(crate) fn in_top_band(point_y: i32, screen_y: i32, band: i32) -> bool {
    point_y <= screen_y + band
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAND: i32 = 24;

    #[test]
    fn top_band_primary_monitor() {
        assert!(in_top_band(0, 0, BAND));
        assert!(!in_top_band(100, 0, BAND));
    }

    #[test]
    fn top_band_monitor_above() {
        assert!(in_top_band(-1080, -1080, BAND));
        assert!(!in_top_band(-980, -1080, BAND));
    }

    #[test]
    fn top_band_monitor_below() {
        assert!(in_top_band(1080, 1080, BAND));
        assert!(!in_top_band(1180, 1080, BAND));
    }
}
