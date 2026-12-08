//! تسجيل التطبيق في Run للتشغيل مع بدء ويندوز، مع ترحيل الاسم القديم.

use windows::core::{w, PCWSTR};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};

use crate::log::log_line;

fn startup_value_name() -> PCWSTR {
    w!("DeskTram")
}

fn legacy_startup_value_name() -> PCWSTR {
    w!("WinDesktop2")
}

/// ينقل تسجيل بدء التشغيل من الاسم القديم إلى الجديد.
pub(crate) fn migrate_startup() {
    use windows::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_SZ};

    let mut size = 0u32;
    let present = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            startup_key_path(),
            legacy_startup_value_name(),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
    }
    .0 == 0;
    if !present {
        return;
    }

    match enable_startup() {
        Ok(()) => {
            let mut key = HKEY::default();
            let status = unsafe {
                RegOpenKeyExW(
                    HKEY_CURRENT_USER,
                    startup_key_path(),
                    0,
                    KEY_SET_VALUE,
                    &mut key,
                )
            };
            if status.0 == 0 {
                unsafe {
                    let _ = RegDeleteValueW(key, legacy_startup_value_name());
                    let _ = RegCloseKey(key);
                }
            }
            log_line("migrated autostart from WinDesktop2 to DeskTram");
        }
        Err(err) => log_line(&format!("startup migration failed: {err}")),
    }
}

fn startup_key_path() -> PCWSTR {
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
}

/// يعيد كتابة مسار التشغيل إن تغيّر مجلد التطبيق.
pub(crate) fn refresh_startup_path() {
    if is_startup_enabled() {
        let _ = enable_startup();
    }
}
pub(crate) fn is_startup_enabled() -> bool {
    use windows::Win32::System::Registry::{RegGetValueW, RRF_RT_REG_SZ};
    let mut size = 0u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            startup_key_path(),
            startup_value_name(),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        )
    };
    status.0 == 0
}

pub(crate) fn enable_startup() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let command = format!("\"{}\" --run", exe.display());
    let wide_command: Vec<u16> = command.encode_utf16().chain(std::iter::once(0)).collect();
    let bytes = unsafe {
        std::slice::from_raw_parts(wide_command.as_ptr() as *const u8, wide_command.len() * 2)
    };

    let mut key = HKEY::default();
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            startup_key_path(),
            0,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &mut key,
            None,
        )
    };
    if status.0 != 0 {
        return Err(format!("RegCreateKeyExW 0x{:08X}", status.0));
    }
    let status = unsafe { RegSetValueExW(key, startup_value_name(), 0, REG_SZ, Some(bytes)) };
    unsafe {
        let _ = RegCloseKey(key);
    }
    if status.0 != 0 {
        return Err(format!("RegSetValueExW 0x{:08X}", status.0));
    }
    Ok(())
}

pub(crate) fn disable_startup() -> Result<(), String> {
    let mut key = HKEY::default();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            startup_key_path(),
            0,
            KEY_SET_VALUE,
            &mut key,
        )
    };
    if status.0 != 0 {
        return Ok(());
    }
    let status = unsafe { RegDeleteValueW(key, startup_value_name()) };
    unsafe {
        let _ = RegCloseKey(key);
    }
    // 2 = ERROR_FILE_NOT_FOUND: القيمة غير موجودة أصلًا.
    if status.0 != 0 && status.0 != 2 {
        return Err(format!("RegDeleteValueW 0x{:08X}", status.0));
    }
    Ok(())
}

pub fn set_startup(enabled: bool) -> Result<(), String> {
    if enabled {
        enable_startup()
    } else {
        disable_startup()
    }
}

pub fn startup_enabled() -> bool {
    is_startup_enabled()
}
