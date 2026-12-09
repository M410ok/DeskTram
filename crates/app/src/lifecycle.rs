//! دورة حياة النسخة العامة (بدون واجهة).

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::WPARAM;
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};

/// يطلب من النسخة العاملة الإغلاق عبر نافذتها.
pub fn request_quit() -> bool {
    match unsafe { FindWindowW(w!("DeskTram.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => unsafe {
            PostMessageW(
                hwnd,
                WM_CLOSE,
                WPARAM(0),
                windows::Win32::Foundation::LPARAM(0),
            )
            .is_ok()
        },
        Err(_) => false,
    }
}
/// هل نسخة أخرى تعمل الآن؟ (نبحث عن نافذة اللافتة)
pub fn is_running() -> bool {
    unsafe { FindWindowW(w!("DeskTram.Osd"), PCWSTR::null()).is_ok() }
}
