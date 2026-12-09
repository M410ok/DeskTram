//! الهوك وتسجيل الاختصار ومساعدات الأسماء.

use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, PostMessageW, WM_HOTKEY};

use crate::util::key_down;

pub(crate) const HOTKEY_LEFT_ID: i32 = 1;
pub(crate) const HOTKEY_RIGHT_ID: i32 = 2;

/// معدّلات الاختصار الحالية (MOD_*).
pub(crate) static HOTKEY_MODS: AtomicIsize = AtomicIsize::new((MOD_WIN.0 | MOD_SHIFT.0) as isize);
pub(crate) static HOOK_HWND: AtomicIsize = AtomicIsize::new(0);
/// مفاتيح الاختصار (قابلة للتهيئة من config.hotkey.next/prev).
pub(crate) static NEXT_VK: AtomicU32 = AtomicU32::new(0x25);
pub(crate) static PREV_VK: AtomicU32 = AtomicU32::new(0x27);

/// هوك لوحة المفاتيح الاحتياطي: يحوّل الاختصار إلى WM_HOTKEY ويمنع تمريره.
pub(crate) unsafe extern "system" fn keyboard_hook(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let message = wparam.0 as u32;
        let vk = *(lparam.0 as *const u32);
        let next_vk = NEXT_VK.load(Ordering::SeqCst);
        let prev_vk = PREV_VK.load(Ordering::SeqCst);
        let is_arrow = vk == next_vk || vk == prev_vk;
        if (message == 0x0100 || message == 0x0104)
            && is_arrow
            && mods_exact(HOTKEY_MODS.load(Ordering::SeqCst) as u32)
        {
            let id = if vk == next_vk {
                HOTKEY_LEFT_ID
            } else {
                HOTKEY_RIGHT_ID
            };
            let hwnd = HOOK_HWND.load(Ordering::SeqCst);
            if hwnd != 0 {
                let _ = PostMessageW(
                    HWND(hwnd as *mut _),
                    WM_HOTKEY,
                    WPARAM(id as usize),
                    LPARAM(0),
                );
            }
            return LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// نص معدّلات قابل للتحليل (لإعادة توليد اختصار).
pub(crate) fn combo_string(mods: u32) -> String {
    let mut parts = Vec::new();
    if mods & MOD_WIN.0 != 0 {
        parts.push("Win");
    }
    if mods & MOD_CONTROL.0 != 0 {
        parts.push("Ctrl");
    }
    if mods & MOD_ALT.0 != 0 {
        parts.push("Alt");
    }
    if mods & MOD_SHIFT.0 != 0 {
        parts.push("Shift");
    }
    parts.join("+")
}

/// اسم مقروء للمعدّلات.
pub(crate) fn combo_name(mods: u32) -> &'static str {
    if mods == MOD_WIN.0 | MOD_SHIFT.0 {
        "Win+Shift"
    } else if mods == MOD_CONTROL.0 | MOD_ALT.0 {
        "Ctrl+Alt"
    } else if mods == MOD_CONTROL.0 | MOD_SHIFT.0 {
        "Ctrl+Shift"
    } else {
        "مخصص"
    }
}

/// هل يمكن تسجيل هذا الاختصار الآن؟ (نحاول ثم نلغي)
// shortcut: "available" means RegisterHotKey works, not that the combo fires (hook may differ).
pub(crate) fn probe_free(hwnd: HWND, mods: u32, vk: u32) -> bool {
    const PROBE_ID: i32 = 9100;
    let ok = unsafe { RegisterHotKey(hwnd, PROBE_ID, HOT_KEY_MODIFIERS(mods), vk) }.is_ok();
    if ok {
        unsafe {
            let _ = UnregisterHotKey(hwnd, PROBE_ID);
        }
    }
    ok
}

/// مطابقة معدّلات دقيقة (بعكس `RegisterHotKey`، لا يكفي وجودها فقط).
fn mods_exact(mods: u32) -> bool {
    let ctrl = key_down(0x11);
    let shift = key_down(0x10);
    let alt = key_down(0x12);
    let win = key_down(0x5B) || key_down(0x5C);
    ctrl == (mods & MOD_CONTROL.0 != 0)
        && shift == (mods & MOD_SHIFT.0 != 0)
        && alt == (mods & MOD_ALT.0 != 0)
        && win == (mods & MOD_WIN.0 != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combo_string_roundtrips() {
        for mods in [
            MOD_WIN.0 | MOD_SHIFT.0,
            MOD_CONTROL.0 | MOD_ALT.0,
            MOD_ALT.0,
            MOD_CONTROL.0 | MOD_SHIFT.0,
        ] {
            let text = format!("{}+Left", combo_string(mods));
            let spec = wd_hooks::HotkeySpec::parse(&text).expect("valid combo");
            assert_eq!(spec.modifiers, mods);
        }
    }
}
