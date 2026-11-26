//! أيقونات متكيفة مع ثيم ويندوز (فاتح/داكن) وتحديثها عند التغيير.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;
use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIM_MODIFY, NOTIFYICONDATAW};
use windows::Win32::UI::WindowsAndMessaging::{
    LoadIconW, SendMessageW, HICON, ICON_BIG, ICON_SMALL, WM_SETICON,
};

use crate::log::log_line;

pub(crate) fn system_uses_light_theme() -> bool {
    use windows::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_DWORD};

    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    status.0 == 0 && value == 1
}

/// أيقونة الشعار حسب الثيم: أبيض للداكن، أزرق للفاتح.
pub(crate) fn themed_icon() -> HICON {
    let resource = if system_uses_light_theme() {
        PCWSTR(3 as *const u16)
    } else {
        PCWSTR(2 as *const u16)
    };
    unsafe {
        let module = GetModuleHandleW(None).unwrap_or_default();
        LoadIconW(HINSTANCE(module.0), resource).unwrap_or_default()
    }
}

/// يحدّث أيقونة النافذة والتراي عند تغيير ثيم ويندوز.
pub(crate) fn refresh_theme_icons(hwnd: HWND) {
    let icon = themed_icon();
    unsafe {
        let _ = SendMessageW(
            hwnd,
            WM_SETICON,
            WPARAM(ICON_BIG as usize),
            LPARAM(icon.0 as isize),
        );
        let _ = SendMessageW(
            hwnd,
            WM_SETICON,
            WPARAM(ICON_SMALL as usize),
            LPARAM(icon.0 as isize),
        );
        let data = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON,
            hIcon: icon,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_MODIFY, &data);
    }
    log_line(&format!(
        "theme refreshed light={}",
        system_uses_light_theme()
    ));
}
