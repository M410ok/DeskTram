//! أيقونة التراي وقائمتها، والتشغيل التلقائي/المسؤول.

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{GetLastError, HWND, LPARAM, POINT, WPARAM};
use windows::Win32::UI::Shell::{
    IsUserAnAdmin, ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD,
    NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CheckMenuItem, CreatePopupMenu, DestroyMenu, DestroyWindow, FindWindowW,
    GetCursorPos, MessageBoxW, PostMessageW, SetForegroundWindow, TrackPopupMenu, IDYES,
    MB_ICONINFORMATION, MB_ICONWARNING, MB_OK, MB_RTLREADING, MB_YESNO, MF_CHECKED, MF_GRAYED,
    MF_STRING, SW_SHOWNORMAL, TPM_NONOTIFY, TPM_RETURNCMD, WM_CLOSE,
};

use crate::app::{
    show_hotkey_menu, CMD_ABOUT, CMD_ELEVATE, CMD_EXIT, CMD_HOTKEY, CMD_LOGS, CMD_STARTUP,
    CMD_TASK, STATE, WM_TRAY,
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
fn relocate_to_program_files() -> Result<(), String> {
    let program_files =
        std::env::var_os("ProgramFiles").ok_or_else(|| "ProgramFiles is not set".to_string())?;
    let target_dir = std::path::PathBuf::from(program_files).join("DeskTram");
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let target = target_dir.join("DeskTram.exe");
    if exe == target {
        // التطبيق في مكانه الآمن: أنشئ المهمة مباشرة.
        set_elevated_task(true)?;
        return Ok(());
    }
    std::fs::create_dir_all(&target_dir).map_err(|err| format!("create dir: {err}"))?;
    // نسخ ذرّي: اكتب ملفًا مؤقتًا ثم استبدل الهدف.
    let temp = target.with_extension("exe.new");
    std::fs::copy(&exe, &temp).map_err(|err| format!("copy: {err}"))?;
    let source_size = std::fs::metadata(&exe).map(|meta| meta.len()).unwrap_or(0);
    let copied_size = std::fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if source_size == 0 || source_size != copied_size {
        let _ = std::fs::remove_file(&temp);
        return Err("copy verification failed".to_string());
    }
    if target.exists() {
        std::fs::remove_file(&target).map_err(|err| format!("replace: {err}"))?;
    }
    std::fs::rename(&temp, &target).map_err(|err| format!("rename: {err}"))?;
    std::process::Command::new(&target)
        .args(["--run", "--elevated-startup"])
        .spawn()
        .map_err(|err| format!("launch: {err}"))?;
    log_line(&format!("relocated to {}", target.display()));
    let _ = request_quit();
    Ok(())
}
/// هل تعمل الأداة بصلاحيات مسؤول؟
pub(crate) fn is_admin() -> bool {
    unsafe { IsUserAnAdmin().as_bool() }
}

/// إعادة تشغيل الأداة بصلاحيات مسؤول ثم إغلاق النسخة الحالية.
fn relaunch_elevated() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let file = wide(&exe.to_string_lossy());
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("runas"),
            PCWSTR(file.as_ptr()),
            w!("--elevate"),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as usize > 32 {
        log_line("relaunch elevated requested");
        let _ = request_quit();
    } else {
        log_line(&format!("relaunch elevated failed {}", result.0 as usize));
    }
}

const TASK_NAME: &str = "DeskTram";

/// هل يوجد تشغيل تلقائي بصلاحيات مسؤول (مهمة مجدولة)؟
pub(crate) fn elevated_task_enabled() -> bool {
    #[allow(unused_imports)]
    use std::os::windows::process::CommandExt;
    std::process::Command::new("schtasks")
        .creation_flags(0x0800_0000)
        .args(["/query", "/tn", TASK_NAME])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// يضبط المهمة: تعمل على البطارية، وبلا حد زمني.
pub(crate) fn tune_elevated_task() {
    #[allow(unused_imports)]
    use std::os::windows::process::CommandExt;
    let script = "Get-ScheduledTask -TaskName 'DeskTram' | ForEach-Object { $_.Settings.DisallowStartIfOnBatteries=$false; $_.Settings.StopIfGoingOnBatteries=$false; $_.Settings.ExecutionTimeLimit='PT0S'; Set-ScheduledTask -TaskName 'DeskTram' -Settings $_.Settings | Out-Null }";
    let _ = std::process::Command::new("powershell")
        .creation_flags(0x0800_0000)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}
/// إنشاء/حذف مهمة التشغيل التلقائي بصلاحيات مسؤول.
pub(crate) fn set_elevated_task(enabled: bool) -> Result<(), String> {
    let mut command = std::process::Command::new("schtasks");
    if enabled {
        let exe = std::env::current_exe().map_err(|err| err.to_string())?;
        let run = format!("\"{}\" --run", exe.display());
        command.args([
            "/create", "/tn", TASK_NAME, "/tr", &run, "/sc", "onlogon", "/rl", "highest", "/f",
        ]);
    } else {
        command.args(["/delete", "/tn", TASK_NAME, "/f"]);
    }
    #[allow(unused_imports)]
    use std::os::windows::process::CommandExt;
    let status = command
        .creation_flags(0x0800_0000)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|err| err.to_string())?;
    if status.success() {
        if enabled {
            let _ = disable_startup();
            tune_elevated_task();
        }
        Ok(())
    } else {
        Err(format!("schtasks exit {}", status.code().unwrap_or(-1)))
    }
}
/// رسالة للمستخدم حين لا يوجد كونسول (بناء GUI).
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
