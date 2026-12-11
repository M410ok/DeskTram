//! تشغيل كمسؤول: النقل إلى Program Files، والمهمة المجدولة.

use windows::core::{w, PCWSTR};
use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::UI::Shell::{
    FOLDERID_ProgramFiles, IsUserAnAdmin, SHGetKnownFolderPath, ShellExecuteW, KF_FLAG_DEFAULT,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::lifecycle::request_quit;
use crate::log::log_line;
use crate::startup::disable_startup;
use crate::util::wide;
pub(crate) fn relocate_to_program_files() -> Result<(), String> {
    let program_files =
        program_files_dir().ok_or_else(|| "Program Files is not known".to_string())?;
    let target_dir = program_files.join("DeskTram");
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let target = target_dir.join("DeskTram.exe");
    if task_allowed_now() {
        // التطبيق في مكانه الآمن: أنشئ المهمة مباشرة.
        set_elevated_task(true)?;
        return Ok(());
    }
    std::fs::create_dir_all(&target_dir).map_err(|err| format!("create dir: {err}"))?;
    replace_executable(&exe, &target)?;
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

/// مجلد Program Files الحقيقي من النظام (لا من متغير البيئة).
fn program_files_dir() -> Option<std::path::PathBuf> {
    let path =
        unsafe { SHGetKnownFolderPath(&FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, None) }.ok()?;
    let result = unsafe { path.to_string().ok() };
    unsafe {
        CoTaskMemFree(Some(path.0 as *const core::ffi::c_void));
    }
    result.map(std::path::PathBuf::from)
}

/// هل التطبيق الحالي هو النسخة المثبتة في Program Files\DeskTram؟
pub(crate) fn task_allowed_now() -> bool {
    let Some(exe) = std::env::current_exe()
        .ok()
        .and_then(|path| path.canonicalize().ok())
    else {
        return false;
    };
    let Some(install_dir) =
        program_files_dir().and_then(|dir| dir.join("DeskTram").canonicalize().ok())
    else {
        return false;
    };
    matches_install(&exe, &install_dir)
}

/// هل يطابق المسار مجلد التثبيت واسم الملف المطلوب؟
fn matches_install(exe: &std::path::Path, install_dir: &std::path::Path) -> bool {
    exe.parent() == Some(install_dir)
        && exe
            .file_name()
            .is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("DeskTram.exe"))
}

/// إعادة تشغيل الأداة بصلاحيات مسؤول ثم إغلاق النسخة الحالية.
pub(crate) fn relaunch_elevated() {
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

/// مسار أداة من System32 الحقيقية، لا من مجلد التطبيق.
fn system32(name: &str) -> std::path::PathBuf {
    let mut buffer = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(Some(&mut buffer)) };
    if len > 0 && (len as usize) < buffer.len() {
        return std::path::PathBuf::from(String::from_utf16_lossy(&buffer[..len as usize]))
            .join(name);
    }
    std::env::var_os("SystemRoot")
        .map(std::path::PathBuf::from)
        .unwrap_or_default()
        .join("System32")
        .join(name)
}

const TASK_NAME: &str = "DeskTram";

/// هل يوجد تشغيل تلقائي بصلاحيات مسؤول (مهمة مجدولة)؟
pub(crate) fn elevated_task_enabled() -> bool {
    #[allow(unused_imports)]
    use std::os::windows::process::CommandExt;
    std::process::Command::new(system32("schtasks.exe"))
        .creation_flags(0x0800_0000)
        .args(["/query", "/tn", TASK_NAME])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

/// يضبط المهمة: تعمل على البطارية، وبلا حد زمني.
fn tuned_marker() -> std::path::PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("DeskTram").join(".task-tuned")
}

pub(crate) fn tune_elevated_task() {
    if tuned_marker().exists() {
        return;
    }
    #[allow(unused_imports)]
    use std::os::windows::process::CommandExt;
    let script = "Get-ScheduledTask -TaskName 'DeskTram' | ForEach-Object { $_.Settings.DisallowStartIfOnBatteries=$false; $_.Settings.StopIfGoingOnBatteries=$false; $_.Settings.ExecutionTimeLimit='PT0S'; Set-ScheduledTask -TaskName 'DeskTram' -Settings $_.Settings | Out-Null }";
    let status = std::process::Command::new(system32("powershell.exe"))
        .creation_flags(0x0800_0000)
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    if status.map(|value| value.success()).unwrap_or(false) {
        if let Some(parent) = tuned_marker().parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(tuned_marker(), "1");
    }
}
/// إنشاء/حذف مهمة التشغيل التلقائي بصلاحيات مسؤول.
pub(crate) fn set_elevated_task(enabled: bool) -> Result<(), String> {
    let mut command = std::process::Command::new(system32("schtasks.exe"));
    if enabled {
        let exe = std::env::current_exe().map_err(|err| err.to_string())?;
        let run = format!("\"{}\" --run", exe.display());
        command.args([
            "/create", "/tn", TASK_NAME, "/tr", &run, "/sc", "onlogon", "/rl", "highest", "/f",
        ]);
    } else {
        command.args(["/delete", "/tn", TASK_NAME, "/f"]);
    }
    if !enabled {
        let _ = std::fs::remove_file(tuned_marker());
    }
    if enabled && !task_allowed_now() {
        return Err("task requires the installed copy".to_string());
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
            // مهمة جديدة دائمًا تُضبط من جديد.
            let _ = std::fs::remove_file(tuned_marker());
            tune_elevated_task();
        }
        Ok(())
    } else {
        Err(format!("schtasks exit {}", status.code().unwrap_or(-1)))
    }
}

/// ينسخ `source` فوق `target` عبر ملف مؤقت، ثم يستبدله استبدالًا ذرّيًا.
pub(crate) fn replace_executable(
    source: &std::path::Path,
    target: &std::path::Path,
) -> Result<(), String> {
    let temp = target.with_extension("exe.new");
    let _ = std::fs::remove_file(&temp);
    std::fs::copy(source, &temp).map_err(|err| format!("copy: {err}"))?;
    let source_size = std::fs::metadata(source)
        .map(|meta| meta.len())
        .unwrap_or(0);
    let copied_size = std::fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if source_size == 0 || source_size != copied_size {
        let _ = std::fs::remove_file(&temp);
        return Err("copy verification failed".to_string());
    }
    let from = wide(&temp.to_string_lossy());
    let to = wide(&target.to_string_lossy());
    if let Err(err) = unsafe {
        MoveFileExW(
            PCWSTR(from.as_ptr()),
            PCWSTR(to.as_ptr()),
            MOVEFILE_REPLACE_EXISTING,
        )
    } {
        let _ = std::fs::remove_file(&temp);
        return Err(format!("replace: {err}"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_exe_inside_program_files() {
        let install_dir = std::path::Path::new(r"C:\Program Files\DeskTram");
        let exe = std::path::Path::new(r"C:\Program Files\DeskTram\DeskTram.exe");
        assert!(matches_install(exe, install_dir));
    }

    #[test]
    fn rejects_exe_in_downloads() {
        let install_dir = std::path::Path::new(r"C:\Program Files\DeskTram");
        let exe = std::path::Path::new(r"C:\Users\M\Downloads\DeskTram.exe");
        assert!(!matches_install(exe, install_dir));
    }

    #[test]
    fn rejects_exe_in_other_program_files_folder() {
        let install_dir = std::path::Path::new(r"C:\Program Files\DeskTram");
        let exe = std::path::Path::new(r"C:\Program Files\Other\DeskTram.exe");
        assert!(!matches_install(exe, install_dir));
    }

    #[test]
    fn replaces_target_atomically() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("replace-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("source.bin");
        let target = dir.join("target.bin");
        std::fs::write(&source, b"new-content").unwrap();
        std::fs::write(&target, b"old").unwrap();
        replace_executable(&source, &target).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new-content");
        assert!(!target.with_extension("exe.new").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
