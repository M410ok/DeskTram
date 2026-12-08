//! الهوك وتسجيل الاختصار ومساعدات الأسماء.

use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
    VK_LEFT,
};
use windows::Win32::UI::WindowsAndMessaging::{CallNextHookEx, PostMessageW, WM_HOTKEY};

use crate::util::mods_down;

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
            && mods_down(HOTKEY_MODS.load(Ordering::SeqCst) as u32)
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

/// معدّلات الاختصار من نص مثل `Win+Shift+Left` (وبديل افتراضي).
pub(crate) fn combo_mods(text: &str) -> u32 {
    wd_hooks::HotkeySpec::parse(text)
        .map(|spec| spec.modifiers)
        .unwrap_or(MOD_WIN.0 | MOD_SHIFT.0)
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
pub(crate) fn probe_free(hwnd: HWND, mods: u32) -> bool {
    const PROBE_ID: i32 = 9100;
    let ok = unsafe { RegisterHotKey(hwnd, PROBE_ID, HOT_KEY_MODIFIERS(mods), VK_LEFT.0 as u32) }
        .is_ok();
    if ok {
        unsafe {
            let _ = UnregisterHotKey(hwnd, PROBE_ID);
        }
    }
    ok
}
