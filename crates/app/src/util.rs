//! دوال مساعدة صغيرة لا تعتمد على حالة التطبيق.

use windows::Win32::Foundation::POINT;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, VK_LBUTTON, VK_LWIN, VK_MENU,
    VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

/// يحوّل نصًا إلى UTF-16 منتهٍ بصفر (لتعديلات واجهات ويندوز).
pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// ينسخ نصًا إلى مخزن UTF-16 ثابت مع إنهائه بصفر.
pub(crate) fn copy_wide(destination: &mut [u16], text: &str) {
    let mut index = 0;
    for unit in text.encode_utf16() {
        if index + 1 >= destination.len() {
            break;
        }
        destination[index] = unit;
        index += 1;
    }
    destination[index] = 0;
}

/// موضع المؤشر على الشاشة.
pub(crate) fn cursor_position() -> (i32, i32) {
    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    (point.x, point.y)
}

/// الوقت الحالي بالمللي ثانية (للمهل الزمنية).
pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

/// حالة مفتاح (مضغوط الآن).
pub(crate) fn key_down(vk: i32) -> bool {
    (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
}

/// هل المعدّلات المطلوبة مضغوطة الآن؟
pub(crate) fn mods_down(mask: u32) -> bool {
    let alt = key_down(VK_MENU.0 as i32);
    let ctrl = key_down(0x11);
    let shift = key_down(VK_SHIFT.0 as i32);
    let win = key_down(VK_LWIN.0 as i32) || key_down(VK_RWIN.0 as i32);
    (mask & MOD_ALT.0 == 0 || alt)
        && (mask & MOD_CONTROL.0 == 0 || ctrl)
        && (mask & MOD_SHIFT.0 == 0 || shift)
        && (mask & MOD_WIN.0 == 0 || win)
}

/// هل Ctrl+Alt مضغوطان معًا؟
pub(crate) fn ctrl_alt_down() -> bool {
    key_down(0x11) && key_down(VK_MENU.0 as i32)
}

/// هل زر الفأرة الأيسر مضغوط؟
pub(crate) fn left_button_down() -> bool {
    key_down(VK_LBUTTON.0 as i32)
}
