//! DeskTram - نقطة الدخول.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod app;
mod cli;
mod drag;
mod elevate;
mod hotkey;
mod lifecycle;
mod log;
mod monitor;
mod nav;
mod osd;
mod picker;
mod startup;
mod theme;
mod tray;
mod util;

use cli::Command;
use wd_core::VirtualDesktops;

fn main() {
    match Command::parse(std::env::args().skip(1)) {
        Ok(Command::Version) => println!("DeskTram {}", env!("CARGO_PKG_VERSION")),
        Ok(Command::Help) => cli::print_help(),
        Ok(Command::Diagnose) => diagnose(),
        Ok(Command::DragProbe) => drag_probe(),
        Ok(Command::Move(index)) => move_foreground_to(index as u32),
        Ok(Command::Hotkey(kind)) => send_hotkey_command(kind),
        Ok(Command::Menu) => send_menu_command(),
        Ok(Command::About) => send_simple_command(12, "تم فتح عن الأداة"),
        Ok(Command::Install) => install(),
        Ok(Command::Uninstall) => uninstall(),
        Ok(Command::StartupOn) => set_startup(true),
        Ok(Command::StartupOff) => set_startup(false),
        Ok(Command::Settings) => {
            app::show_message("Settings are coming soon. / الإعدادات قريبًا.");
        }
        Ok(Command::Run) => {
            if let Err(message) = app::run() {
                app::show_message(&message);
                std::process::exit(6);
            }
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }
}

fn set_startup(enabled: bool) {
    match app::set_startup(enabled) {
        Ok(()) => {
            if enabled {
                println!("تم تفعيل التشغيل مع بدء ويندوز");
            } else {
                println!("تم إيقاف التشغيل مع بدء ويندوز");
            }
        }
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(7);
        }
    }
}

fn install() {
    if let Err(message) = app::set_startup(true) {
        eprintln!("{message}");
        std::process::exit(7);
    }
    if !app::is_running() {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg("--run").spawn();
        }
    }
    println!("تم تفعيل التشغيل مع بدء ويندوز، والأداة تعمل الآن.");
}

fn uninstall() {
    if let Err(message) = app::set_startup(false) {
        eprintln!("{message}");
        std::process::exit(7);
    }
    let quit = app::request_quit();
    println!(
        "تم إيقاف التشغيل التلقائي{}.",
        if quit {
            " وإغلاق الأداة"
        } else {
            ""
        }
    );
}

fn send_simple_command(offset: u32, message: &str) {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

    let hwnd = match unsafe { FindWindowW(w!("DeskTram.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => hwnd,
        Err(_) => {
            eprintln!("DeskTram غير مشغّل");
            std::process::exit(3);
        }
    };
    let _ = unsafe {
        PostMessageW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::WM_APP + offset,
            WPARAM(0),
            LPARAM(0),
        )
    };
    println!("{message}");
}

fn send_menu_command() {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

    let hwnd = match unsafe { FindWindowW(w!("DeskTram.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => hwnd,
        Err(_) => {
            eprintln!("DeskTram غير مشغّل");
            std::process::exit(3);
        }
    };
    let _ = unsafe {
        PostMessageW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::WM_APP + 11,
            WPARAM(0),
            LPARAM(0),
        )
    };
    println!("تم فتح القائمة");
}

fn send_hotkey_command(kind: i32) {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

    let hwnd = match unsafe { FindWindowW(w!("DeskTram.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => hwnd,
        Err(_) => {
            eprintln!("DeskTram غير مشغّل");
            std::process::exit(3);
        }
    };
    if unsafe {
        PostMessageW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::WM_APP + 10,
            WPARAM(kind as usize),
            LPARAM(0),
        )
    }
    .is_err()
    {
        eprintln!("تعذر إرسال الأمر");
        std::process::exit(4);
    }
    println!("تم إرسال تغيير الاختصار");
}

fn diagnose() {
    use std::fmt::Write as _;

    let mut out = String::new();
    let _ = writeln!(out, "DeskTram {}", env!("CARGO_PKG_VERSION"));

    let build = wd_core::builds::current_build();
    let _ = writeln!(out, "Windows build      : {build}");
    match wd_core::builds::profile_for(build) {
        Some(profile) => {
            let _ = writeln!(
                out,
                "Profile            : {} ({}-{})",
                profile.name, profile.min_build, profile.max_build
            );
        }
        None => {
            let _ = writeln!(out, "Profile            : UNSUPPORTED");
            finish_report(&out);
            return;
        }
    }

    match VirtualDesktops::open() {
        Ok(desktops) => {
            let _ = writeln!(out, "ImmersiveShell     : OK");
            match desktops.count() {
                Ok(count) => {
                    let _ = writeln!(out, "Desktops           : {count}");
                }
                Err(err) => {
                    let _ = writeln!(out, "Desktops           : ERR {err}");
                }
            }
            match desktops.current_index() {
                Ok(index) => {
                    let _ = writeln!(out, "Current index      : {index}");
                }
                Err(err) => {
                    let _ = writeln!(out, "Current index      : ERR {err}");
                }
            }
        }
        Err(err) => {
            let _ = writeln!(out, "ImmersiveShell     : ERR {err}");
            let _ = writeln!(
                out,
                "hint               : شغل الملف من مسار عادي (وليس من مجلد معزول)"
            );
        }
    }

    let _ = writeln!(
        out,
        "Config             : {}",
        wd_core::Config::path().display()
    );
    finish_report(&out);
}

/// يطبع التقرير ويكتبه في ملف ليقرأه المستخدم (النسخة Release بلا نافذة كونسول).
fn finish_report(text: &str) {
    print!("{text}");
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("DeskTram");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("diagnose.txt");
    let _ = std::fs::write(&path, text);
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("log.txt"))
    {
        use std::io::Write as _;
        let _ = writeln!(file, "--- diagnose ---\n{text}");
    }
    println!("(saved to {})", path.display());
}
fn move_foreground_to(index: u32) {
    let hwnd = wd_core::window::foreground();
    if hwnd.0.is_null() || wd_core::window::is_shell_window(hwnd) {
        eprintln!("لا توجد نافذة تطبيق أمامية قابلة للنقل");
        std::process::exit(3);
    }

    println!("app   : {}", wd_core::window::app_name(hwnd));
    println!("class : {}", wd_core::window::class_name(hwnd));

    match VirtualDesktops::open() {
        Ok(desktops) => match desktops.move_window(hwnd, index) {
            Ok(()) => println!("moved to desktop {index}"),
            Err(err) => {
                eprintln!("move failed: {err}");
                std::process::exit(4);
            }
        },
        Err(err) => {
            eprintln!("open failed: {err}");
            std::process::exit(5);
        }
    }
}

/// `--drag-probe`: يثبت MoveTracker ويطبع أحداث بدء/انتهاء السحب.
fn drag_probe() {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE,
    };

    let (sender, receiver) = std::sync::mpsc::channel();
    let tracker = match wd_hooks::MoveTracker::install(sender) {
        Ok(tracker) => tracker,
        Err(message) => {
            eprintln!("{message}");
            return;
        }
    };

    println!("drag probe: حرك أي نافذة خلال 10 ثوان...");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < deadline {
        while let Ok(event) = receiver.try_recv() {
            println!(
                "{:?}  hwnd={:?}  class={}",
                event.phase,
                event.hwnd,
                wd_core::window::class_name(HWND(event.hwnd as *mut _))
            );
        }
        unsafe {
            let mut message = MSG::default();
            while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    drop(tracker);
    println!("drag probe: انتهى");
}
