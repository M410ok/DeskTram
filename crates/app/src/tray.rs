//! أيقونة التراي وقائمتها، والتشغيل التلقائي/المسؤول.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GetLastError, HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CheckMenuItem, CreatePopupMenu, DestroyMenu, DestroyWindow, FindWindowW,
    GetCursorPos, MessageBoxW, PostMessageW, SetForegroundWindow, TrackPopupMenu, IDYES,
    MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_RTLREADING, MB_YESNO, MF_CHECKED, MF_GRAYED,
    MF_STRING, TPM_NONOTIFY, TPM_RETURNCMD, WM_CLOSE,
};

use crate::app::{
    show_hotkey_menu, CMD_ABOUT, CMD_ELEVATE, CMD_EXIT, CMD_HOTKEY, CMD_LOGS, CMD_STARTUP,
    CMD_TASK, STATE, WM_TRAY,
};
use crate::elevate::{
    elevated_task_enabled, is_admin, relaunch_elevated, relocate_to_program_files,
    set_elevated_task,
};
use crate::log::{log_line, open_log_folder};
use crate::startup::{disable_startup, enable_startup, is_startup_enabled};
use crate::theme::themed_icon;
use crate::util::{copy_wide, wide};
use wd_core::locales::{strings, Lang, Strings};
pub(crate) fn add_tray_icon(hwnd: HWND) -> bool {
    let text = current_strings();
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        hIcon: themed_icon(),
        ..Default::default()
    };
    copy_wide(&mut data.szTip, text.tray_tip);
    let added = unsafe { Shell_NotifyIconW(NIM_ADD, &data) }.as_bool();
    let error = unsafe { GetLastError() };
    log_line(&format!("tray add ok={added} err=0x{:08X}", error.0));
    added
}

pub(crate) fn remove_tray_icon(hwnd: HWND) {
    let data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    };
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &data);
    }
}

pub(crate) fn current_strings() -> &'static Strings {
    STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| strings(state.lang))
            .unwrap_or_else(|| strings(Lang::En))
    })
}

pub(crate) fn show_menu(hwnd: HWND) {
    let menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(_) => return,
    };

    let text = current_strings();
    let startup_text = wide(text.menu_startup);
    let logs_text = wide(text.menu_logs);
    let hotkey_text = wide(text.menu_hotkey);
    let about_text = wide(text.menu_about);
    let exit_text = wide(text.menu_exit);

    unsafe {
        let _ = AppendMenuW(menu, MF_STRING, CMD_STARTUP, PCWSTR(startup_text.as_ptr()));
        if is_startup_enabled() {
            let _ = CheckMenuItem(menu, CMD_STARTUP as u32, MF_CHECKED.0);
        }
        let _ = AppendMenuW(menu, MF_STRING, CMD_LOGS, PCWSTR(logs_text.as_ptr()));
        let _ = AppendMenuW(menu, MF_STRING, CMD_HOTKEY, PCWSTR(hotkey_text.as_ptr()));
        if is_admin() {
            let admin_text = wide(text.menu_admin);
            let _ = AppendMenuW(
                menu,
                MF_STRING | MF_GRAYED,
                CMD_ELEVATE,
                PCWSTR(admin_text.as_ptr()),
            );
        } else {
            let elevate_text = wide(text.menu_elevate);
            let _ = AppendMenuW(menu, MF_STRING, CMD_ELEVATE, PCWSTR(elevate_text.as_ptr()));
        }
        let task_on = elevated_task_enabled();
        let task_label = if task_on {
            text.menu_task_off
        } else {
            text.menu_task
        };
        let task_text = wide(task_label);
        let _ = AppendMenuW(menu, MF_STRING, CMD_TASK, PCWSTR(task_text.as_ptr()));
        if task_on {
            let _ = CheckMenuItem(menu, CMD_TASK as u32, MF_CHECKED.0);
        }
        let _ = AppendMenuW(menu, MF_STRING, CMD_ABOUT, PCWSTR(about_text.as_ptr()));
        let _ = AppendMenuW(menu, MF_STRING, CMD_EXIT, PCWSTR(exit_text.as_ptr()));

        let mut point = POINT::default();
        let _ = GetCursorPos(&mut point);
        let _ = SetForegroundWindow(hwnd);
        let command = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY,
            point.x,
            point.y,
            0,
            hwnd,
            None,
        );
        let _ = DestroyMenu(menu);

        match command.0 as usize {
            CMD_STARTUP => toggle_startup(hwnd),
            CMD_LOGS => open_log_folder(),
            CMD_HOTKEY => show_hotkey_menu(hwnd),
            CMD_ELEVATE => {
                if !is_admin() {
                    relaunch_elevated();
                }
            }
            CMD_TASK => {
                if elevated_task_enabled() {
                    if let Err(err) = set_elevated_task(false) {
                        log_line(&format!("task delete failed: {err}"));
                        show_message(text.task_failed);
                    }
                } else if is_admin() {
                    let lang = STATE.with(|slot| {
                        slot.borrow()
                            .as_ref()
                            .map(|state| state.lang)
                            .unwrap_or(Lang::En)
                    });
                    let warning = wide(text.task_warning);
                    let title = wide("DeskTram");
                    let mut flags = MB_YESNO | MB_ICONWARNING;
                    if lang == Lang::Ar {
                        flags |= MB_RTLREADING;
                    }
                    let answer = MessageBoxW(
                        None,
                        PCWSTR(warning.as_ptr()),
                        PCWSTR(title.as_ptr()),
                        flags,
                    );
                    if answer == IDYES {
                        if let Err(err) = relocate_to_program_files() {
                            log_line(&format!("relocate failed: {err}"));
                            show_message(text.task_failed);
                        }
                    }
                } else {
                    relaunch_elevated();
                }
            }
            CMD_ABOUT => show_about(hwnd),
            CMD_EXIT => {
                let _ = DestroyWindow(hwnd);
            }
            _ => {}
        }
    }
}

pub(crate) fn show_about(hwnd: HWND) {
    let text = current_strings();
    let body_text = format!(
        "{} {}\n\n{}\n\n{}",
        text.app_name,
        env!("CARGO_PKG_VERSION"),
        text.about_text,
        text.shortcuts
    );
    let body = wide(&body_text);
    let title = wide(text.about_title);
    unsafe {
        let _ = MessageBoxW(
            hwnd,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

fn toggle_startup(hwnd: HWND) {
    let enabled = is_startup_enabled();
    let result = if enabled {
        disable_startup()
    } else {
        enable_startup()
    };
    if result.is_err() {
        return;
    }
    let text = current_strings();
    let message = if enabled {
        text.startup_off
    } else {
        text.startup_on
    };
    let body = wide(message);
    let title = wide(text.app_name);
    unsafe {
        let _ = MessageBoxW(
            hwnd,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

pub fn is_running() -> bool {
    unsafe { FindWindowW(w!("DeskTram.Osd"), PCWSTR::null()) }.is_ok()
}

/// يطلب من النسخة العاملة الخروج.
/// ينقل التطبيق إلى Program Files ويعيد تشغيله من هناك كمسؤول.
pub fn show_message(text: &str) {
    let title = wide("DeskTram");
    let body = wide(text);
    let mut flags = MB_OK | MB_ICONINFORMATION;
    if wd_core::locales::detect() == Lang::Ar {
        flags |= MB_RTLREADING;
    }
    unsafe {
        let _ = MessageBoxW(None, PCWSTR(body.as_ptr()), PCWSTR(title.as_ptr()), flags);
    }
}

pub fn request_quit() -> bool {
    match unsafe { FindWindowW(w!("DeskTram.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => unsafe { PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() },
        Err(_) => false,
    }
}
