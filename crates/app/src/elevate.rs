//! تشغيل كمسؤول: النقل إلى Program Files، والمهمة المجدولة.

use windows::core::{w, PCWSTR};
use windows::Win32::Storage::FileSystem::{MoveFileExW, MOVEFILE_REPLACE_EXISTING};
use windows::Win32::UI::Shell::{IsUserAnAdmin, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::lifecycle::request_quit;
use crate::log::log_line;
use crate::startup::disable_startup;
use crate::util::wide;
pub(crate) fn relocate_to_program_files() -> Result<(), String> {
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
    let status = std::process::Command::new("powershell")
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
    if !enabled {
        let _ = std::fs::remove_file(tuned_marker());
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
