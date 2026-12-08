//! السجل المحلي: ملف واحد دوّار في `%LOCALAPPDATA%\DeskTram\log.txt`.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(true);

/// تمكين/تعطيل الكتابة (log_level = off).
pub(crate) fn set_enabled(enabled: bool) {
    ENABLED.store(enabled, Ordering::Relaxed);
}

/// مسار ملف السجل.
pub(crate) fn log_path() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("DeskTram").join("log.txt")
}

/// إضافة سطر إلى السجل مع وقت يونكس، مع تدوير عند 1MB.
pub(crate) fn log_line(message: &str) {
    if !ENABLED.load(Ordering::Relaxed) {
        return;
    }
    let path = log_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 1_000_000 {
            let old = path.with_extension("old.txt");
            let _ = std::fs::remove_file(&old);
            let _ = std::fs::rename(&path, old);
        }
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|value| value.as_secs())
            .unwrap_or(0);
        let _ = writeln!(file, "[{stamp}] {message}");
    }
}

/// يفتح مستكشف الملفات محددًا ملف السجل.
pub(crate) fn open_log_folder() {
    let path = log_path();
    let _ = std::fs::create_dir_all(path.parent().unwrap_or(std::path::Path::new(".")));
    let _ = std::process::Command::new("explorer.exe")
        .arg(format!("/select,{}", path.display()))
        .spawn();
}
