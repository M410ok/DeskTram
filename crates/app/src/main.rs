//! WinDesktop2 - نقطة الدخول.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod app;
mod cli;

use cli::Command;
use wd_core::VirtualDesktops;

fn main() {
    match Command::parse(std::env::args().skip(1)) {
        Ok(Command::Version) => println!("WinDesktop2 {}", env!("CARGO_PKG_VERSION")),
        Ok(Command::Help) => cli::print_help(),
        Ok(Command::Diagnose) => diagnose(),
        Ok(Command::DragProbe) => drag_probe(),
        Ok(Command::Move(index)) => move_foreground_to(index as u32),
        Ok(Command::Hotkey(kind)) => send_hotkey_command(kind),
        Ok(Command::Menu) => send_menu_command(),
        Ok(Command::Install) => install(),
        Ok(Command::Uninstall) => uninstall(),
        Ok(Command::StartupOn) => set_startup(true),
        Ok(Command::StartupOff) => set_startup(false),
        Ok(Command::Settings) => {
            todo!("إرسال أمر --settings للنسخة العاملة عبر Named Pipe")
        }
        Ok(Command::Run) => {
            if let Err(message) = app::run() {
                eprintln!("{message}");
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

fn send_menu_command() {
    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

    let hwnd = match unsafe { FindWindowW(w!("WinDesktop2.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => hwnd,
        Err(_) => {
            eprintln!("WinDesktop2 غير مشغّل");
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

    let hwnd = match unsafe { FindWindowW(w!("WinDesktop2.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => hwnd,
        Err(_) => {
            eprintln!("WinDesktop2 غير مشغّل");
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
    println!("WinDesktop2 {}", env!("CARGO_PKG_VERSION"));

    let build = wd_core::builds::current_build();
    println!("Windows build      : {build}");
    match wd_core::builds::profile_for(build) {
        Some(profile) => println!(
            "Profile            : {} ({}-{})",
            profile.name, profile.min_build, profile.max_build
        ),
        None => {
            println!("Profile            : UNSUPPORTED");
            return;
        }
    }

    match VirtualDesktops::open() {
        Ok(desktops) => {
            println!("ImmersiveShell     : OK");
            match desktops.count() {
                Ok(count) => println!("Desktops           : {count}"),
                Err(err) => println!("Desktops           : ERR {err}"),
            }
            match desktops.current_index() {
                Ok(index) => println!("Current index      : {index}"),
                Err(err) => println!("Current index      : ERR {err}"),
            }
        }
        Err(err) => {
            println!("ImmersiveShell     : ERR {err}");
            println!("hint               : شغّل الملف من مسار عادي (وليس من مجلد معزول)");
        }
    }

    println!("Config             : {}", wd_core::Config::path().display());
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
