//! تطبيق الخلفية: نافذة لافتة + تراي + اختصار + بدء التشغيل.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, SetLastError, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM,
    LRESULT, POINT, RECT, WIN32_ERROR, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    CreateRoundRectRgn, InvalidateRect, SetWindowRgn, UpdateWindow,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, SendInput, UnregisterHotKey, HOT_KEY_MODIFIERS, INPUT, INPUT_0, INPUT_KEYBOARD,
    KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN,
    VIRTUAL_KEY, VK_CONTROL, VK_LEFT, VK_LWIN, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CheckMenuItem, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DispatchMessageW, FindWindowW, GetCursorPos, GetMessageW, KillTimer, LoadCursorW, PostMessageW,
    PostQuitMessage, RegisterClassW, RegisterWindowMessageW, SetCursor, SetCursorPos,
    SetForegroundWindow, SetTimer, SetWindowPos, SetWindowsHookExW, ShowWindow, TrackPopupMenu,
    TranslateMessage, UnhookWindowsHookEx, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, HHOOK,
    HWND_TOPMOST, IDC_ARROW, MF_CHECKED, MF_STRING, MSG, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE,
    SW_SHOWNOACTIVATE, TPM_NONOTIFY, TPM_RETURNCMD, WH_KEYBOARD_LL, WM_APP, WM_DESTROY, WM_HOTKEY,
    WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_PAINT, WM_RBUTTONUP, WM_SETCURSOR, WM_SETTINGCHANGE,
    WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_POPUP,
};

use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};

use crate::drag::{start_drag, track_tick, win_event_proc};
use crate::elevate::{elevated_task_enabled, is_admin, set_elevated_task, tune_elevated_task};
use crate::hotkey::{
    combo_name, combo_string, keyboard_hook, probe_free, HOOK_HWND, HOTKEY_LEFT_ID, HOTKEY_MODS,
    HOTKEY_RIGHT_ID, NEXT_VK, PREV_VK,
};
pub use crate::lifecycle::{is_running, request_quit};
use crate::log::{log_line, set_enabled};
use crate::nav::{end_nav, nav_tick, start_nav};
use crate::osd::paint;
use crate::picker::{hide_picker, picker_hit, PICKER};
pub use crate::startup::set_startup;
use crate::startup::{migrate_startup, refresh_startup_path};
use crate::theme::{refresh_theme_icons, system_uses_light_theme, themed_icon};
use crate::tray::{add_tray_icon, current_strings, remove_tray_icon, show_about, show_menu};
pub use crate::tray::{show_message, show_message_for};
use crate::util::{ctrl_alt_down, cursor_position, left_button_down, wide};
use wd_core::locales::{strings, Lang};
use wd_core::{Config, VirtualDesktops};

pub(crate) const WM_TRAY: u32 = WM_APP + 1;
pub(crate) const TIMER_OSD: usize = 1;
pub(crate) const TIMER_TRACK: usize = 2;
pub(crate) const TIMER_NAV: usize = 3;
const TIMER_TRAY: usize = 4;

pub(crate) const WM_DRAG_START: u32 = WM_APP + 6;
pub(crate) const WM_DRAG_END: u32 = WM_APP + 7;
const WM_NAV_SHOW: u32 = WM_APP + 8;
const WM_SET_HOTKEY: u32 = WM_APP + 10;
const WM_OPEN_MENU: u32 = WM_APP + 11;
const WM_ABOUT: u32 = WM_APP + 12;
const WM_SIDE_MOVE: u32 = WM_APP + 13;
pub(crate) const EVENT_MOVESIZESTART: u32 = 0x000A;
pub(crate) const EVENT_MOVESIZEEND: u32 = 0x000B;
pub(crate) const EDGE_WINDOW_BAND_PX: i32 = 8;
pub(crate) const TRACK_MS: u32 = 16;
/// ثبات Ctrl+Alt قبل فتح شريط التنقّل.
const NAV_DWELL_MS: u32 = 350;
/// إغلاق تلقائي لشريط التنقّل بعد هذا الوقت.
pub(crate) const NAV_TIMEOUT_MS: u64 = 8000;

thread_local! {
    /// نسبة DPI للشاشة الحالية (100 = 96dpi).
    pub(crate) static SCALE: std::cell::Cell<i32> = const { std::cell::Cell::new(100) };
}

pub(crate) const CMD_STARTUP: usize = 100;
pub(crate) const CMD_LOGS: usize = 103;
pub(crate) const CMD_ABOUT: usize = 101;
pub(crate) const CMD_EXIT: usize = 102;
pub(crate) const CMD_HOTKEY: usize = 105;
pub(crate) const CMD_ELEVATE: usize = 106;
pub(crate) const CMD_TASK: usize = 107;
pub(crate) const HK_WIN_SHIFT: usize = 200;
pub(crate) const HK_CTRL_ALT: usize = 201;
pub(crate) const HK_CTRL_SHIFT: usize = 202;

const OSD_WIDTH: i32 = 420;
const OSD_HEIGHT: i32 = 124;

/// نسخة معاينة (تبني باسم/قفل مختلف حتى تعمل بجانب الأصلية).
const PREVIEW: bool = option_env!("DESKTRAM_PREVIEW").is_some();

/// مفاتيح الاختصار (قابلة للتهيئة من config.hotkey.next/prev).
/// معدّلات اختصار النقل الحالية (MOD_*).
/// سحب نافذة جارٍ الآن.
pub(crate) static DRAG_ACTIVE: AtomicBool = AtomicBool::new(false);
/// شريط التنقّل (بدون سحب) مفتوح.
pub(crate) static NAV_ACTIVE: AtomicBool = AtomicBool::new(false);
pub(crate) static NAV_HWND: AtomicIsize = AtomicIsize::new(0);
/// هل فُتح شريط التنقّل بتمرير الماوس (لا بـCtrl+Alt)؟
pub(crate) static NAV_VIA_HOVER: AtomicBool = AtomicBool::new(false);
/// رسالة "TaskbarCreated" (تُرسل بعد إعادة تشغيل Explorer).
static TASKBAR_CREATED: AtomicU64 = AtomicU64::new(0);
pub(crate) static NAV_BUTTON_PREV: AtomicBool = AtomicBool::new(false);
pub(crate) static NAV_STARTED_MS: AtomicU64 = AtomicU64::new(0);
/// امنع إعادة الفتح حتى يُرفع Ctrl+Alt بعد إجراء.
pub(crate) static NAV_SUPPRESS: AtomicBool = AtomicBool::new(false);
/// هل فتح الشريط بتمرير الماوس على الحافة مفعّل؟
static EDGE_NAV: AtomicBool = AtomicBool::new(true);
/// هل تبديل السطح بالحافة الجانبية مفعّل؟
static SIDE_NAV: AtomicBool = AtomicBool::new(true);
/// مدة الثبات على الحافة (من الإعدادات).
static EDGE_DWELL_MS: AtomicU32 = AtomicU32::new(300);
/// مدة الثبات على الحافة الجانبية (من الإعدادات).
static SIDE_DWELL_MS: AtomicU32 = AtomicU32::new(500);

pub(crate) struct AppState {
    pub(crate) desktop: VirtualDesktops,
    pub(crate) config: Config,
    pub(crate) lang: Lang,
    pub(crate) reversed: bool,
    pub(crate) hwnd: HWND,
    hook: Option<HHOOK>,
    winevent: Option<HWINEVENTHOOK>,
    pub(crate) drag: Option<DragState>,
}

pub(crate) struct DragState {
    pub(crate) hwnd: HWND,
    pub(crate) start_rect: RECT,
    pub(crate) shown: bool,
    pub(crate) edge_since: Option<std::time::Instant>,
    pub(crate) hover: Option<u32>,
    pub(crate) canceled: bool,
    pub(crate) suppress_band: bool,
    pub(crate) side_since: Option<std::time::Instant>,
}

thread_local! {
    pub(crate) static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
    /// نص اللافتة منفصل عن الحالة حتى لا يتعارض الرسم مع أي استعارة قائمة.
    pub(crate) static OSD_TEXT: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) };
}

pub fn run() -> Result<(), String> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    unsafe { SetLastError(WIN32_ERROR(0)) };
    let mutex_name = if PREVIEW {
        w!("Local\\DeskTram.Preview.SingleInstance")
    } else {
        w!("Local\\DeskTram.SingleInstance")
    };
    let elevate_mode =
        std::env::args().any(|arg| arg == "--elevate" || arg == "--elevated-startup");
    let mut mutex =
        unsafe { CreateMutexW(None, true, mutex_name) }.map_err(|err| err.to_string())?;
    let mut exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if exists && elevate_mode {
        // انتظر خروج النسخة العادية بعد طلب الرفع.
        for _ in 0..40 {
            if !exists {
                break;
            }
            let _ = unsafe { CloseHandle(mutex) };
            std::thread::sleep(std::time::Duration::from_millis(200));
            unsafe { SetLastError(WIN32_ERROR(0)) };
            mutex =
                unsafe { CreateMutexW(None, true, mutex_name) }.map_err(|err| err.to_string())?;
            exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
        }
    }
    let _ = mutex;
    if exists {
        return Ok(());
    }

    migrate_startup();
    refresh_startup_path();
    let first_run = !Config::path().exists();
    let config = Config::load();
    set_enabled(config.log_level != "off");
    let lang = match config.language.as_str() {
        "ar" => Lang::Ar,
        "en" => Lang::En,
        _ => wd_core::locales::detect(),
    };
    let reversed = match config.arrows.as_str() {
        "normal" => false,
        "reversed" => true,
        _ => lang == Lang::Ar,
    };

    log_line(&format!(
        "start v{} build {} lang {:?} reversed {}",
        env!("CARGO_PKG_VERSION"),
        wd_core::builds::current_build(),
        lang,
        reversed
    ));

    let build = wd_core::builds::current_build();
    if wd_core::builds::profile_for(build).is_none() {
        let text = strings(lang);
        show_message_for(&format!("{} (build {build})", text.unsupported_build), lang);

        log_line(&format!("unsupported build {build}"));
        return Ok(());
    }

    if std::env::args().any(|arg| arg == "--elevated-startup") && is_admin() {
        if !crate::elevate::task_allowed_now() {
            log_line("refusing elevated startup task: not the installed copy");
        } else if let Err(err) = set_elevated_task(true) {
            log_line(&format!("elevated startup task failed: {err}"));
        }
    } else if is_admin() && elevated_task_enabled() {
        // طبّق إعدادات البطارية/المهلة على مهمة قديمة أُنشئت قبل الإصلاح.
        tune_elevated_task();
    }

    let instance = unsafe { GetModuleHandleW(None) }.map_err(|err| err.to_string())?;

    let class_name = if PREVIEW {
        w!("DeskTram.Preview.Osd")
    } else {
        w!("DeskTram.Osd")
    };
    let window_class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wndproc),
        hInstance: HINSTANCE(instance.0),
        hIcon: themed_icon(),
        // مؤشر صنف صريح: NULL جعل ويندوز يعرض مؤشر الانتظار فوق الشريط واللافتة.
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default(),
        lpszClassName: class_name,
        ..Default::default()
    };
    if unsafe { RegisterClassW(&window_class) } == 0 {
        return Err("RegisterClassW failed".into());
    }

    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_LAYERED,
            class_name,
            if PREVIEW {
                w!("DeskTram Preview")
            } else {
                w!("DeskTram")
            },
            WS_POPUP,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            OSD_WIDTH,
            OSD_HEIGHT,
            None,
            None,
            HINSTANCE(instance.0),
            None,
        )
    }
    .map_err(|err| err.to_string())?;

    HOOK_HWND.store(hwnd.0 as isize, Ordering::SeqCst);

    EDGE_NAV.store(config.overlay.edge_nav, Ordering::SeqCst);
    SIDE_NAV.store(config.overlay.side_nav, Ordering::SeqCst);
    EDGE_DWELL_MS.store(config.overlay.edge_dwell_ms, Ordering::SeqCst);
    SIDE_DWELL_MS.store(config.overlay.side_dwell_ms, Ordering::SeqCst);
    let mut config = config;
    let mut hotkey_fixed = false;
    if config.hotkey.enabled {
        let (next_text, prev_text, fixed) =
            normalize_hotkeys(&config.hotkey.next, &config.hotkey.prev);
        if fixed {
            config.hotkey.next = next_text;
            config.hotkey.prev = prev_text;
            if let Err(err) = config.save() {
                log_line(&format!("config save failed: {err}"));
            }
            hotkey_fixed = true;
        }
    }
    let defaults = wd_core::config::HotkeyConfig::default();
    let next_spec = parse_or_default(&config.hotkey.next, &defaults.next);
    let prev_spec = parse_or_default(&config.hotkey.prev, &defaults.prev);
    NEXT_VK.store(next_spec.vk, Ordering::SeqCst);
    PREV_VK.store(prev_spec.vk, Ordering::SeqCst);
    let hotkey_mods = next_spec.modifiers;
    if hotkey_fixed {
        log_line("hotkeys normalized");
    }
    HOTKEY_MODS.store(hotkey_mods as isize, Ordering::SeqCst);

    let desktop = open_desktops().map_err(|err| {
        log_line(&format!("virtual desktop service error: {err}"));
        strings(lang).service_error.to_string()
    })?;

    STATE.with(|slot| {
        *slot.borrow_mut() = Some(AppState {
            desktop,
            config,
            lang,
            reversed,
            hwnd,
            hook: None,
            winevent: None,
            drag: None,
        })
    });

    // أيقونة التراي (مع إعادة محاولة لو لم يجهز الشل بعد).
    if !add_tray_icon(hwnd) {
        unsafe {
            let _ = SetTimer(hwnd, TIMER_TRAY, 2_000, None);
        }
    }

    log_line(&format!(
        "theme light={} preview={PREVIEW}",
        system_uses_light_theme()
    ));
    log_line(&format!(
        "hotkey {} free={}",
        combo_name(hotkey_mods),
        hotkey_config_free(hwnd, hotkey_mods)
    ));
    if first_run {
        let text = strings(lang);
        let status = if hotkey_config_free(hwnd, hotkey_mods) {
            text.hotkey_free
        } else {
            text.hotkey_reserved
        };
        let title = format!("{}: {}", text.hotkey_label, combo_name(hotkey_mods));
        STATE.with(|slot| {
            if let Some(state) = slot.borrow_mut().as_mut() {
                show_osd(state, &title, status);
            }
        });
    }

    // خيط مراقبة: يفتح شريط التنقّل عند ثبات Ctrl+Alt أو عند تمرير الماوس على الحافة.
    /// هل سطح المكتب النشط هو شاشة آمنة (UAC / تسجيل الدخول)؟
    fn input_desktop_is_secure() -> bool {
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::StationsAndDesktops::{
            CloseDesktop, GetUserObjectInformationW, OpenInputDesktop, DESKTOP_CONTROL_FLAGS,
            DESKTOP_READOBJECTS, UOI_NAME,
        };
        unsafe {
            let Ok(desk) = OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS)
            else {
                return false;
            };
            let mut needed = 0u32;
            let _ = GetUserObjectInformationW(HANDLE(desk.0), UOI_NAME, None, 0, Some(&mut needed));
            let mut buf = vec![0u16; (needed as usize / 2) + 2];
            let ok = GetUserObjectInformationW(
                HANDLE(desk.0),
                UOI_NAME,
                Some(buf.as_mut_ptr() as *mut _),
                needed,
                Some(&mut needed),
            );
            let _ = CloseDesktop(desk);
            if ok.is_err() {
                return false;
            }
            let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let name = String::from_utf16_lossy(&buf[..len]);
            !name.eq_ignore_ascii_case("Default")
        }
    }
    NAV_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
    std::thread::spawn(move || {
        let mut held: u32 = 0;
        let mut edge_held: u32 = 0;
        let mut side_held: u32 = 0;
        let mut secure_seen = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(40));
            let target = NAV_HWND.load(Ordering::SeqCst);
            if target == 0 {
                continue;
            }
            let (cursor_x, cursor_y) = cursor_position();
            let (screen, _) = crate::monitor::at_cursor();
            let at_edge = EDGE_NAV.load(Ordering::SeqCst)
                && crate::monitor::in_top_band(cursor_y, screen.y, EDGE_WINDOW_BAND_PX)
                && !(cursor_x == 0 && cursor_y == 0);
            let side_dir = if cursor_x <= screen.x + EDGE_WINDOW_BAND_PX {
                -1
            } else if cursor_x >= screen.x + screen.width - EDGE_WINDOW_BAND_PX {
                1
            } else {
                0
            };
            let at_side = SIDE_NAV.load(Ordering::SeqCst) && side_dir != 0;
            // أثناء UAC/الشاشة الآمنة نُصفّر العدّادات حتى لا تُفتح بعد إغلاقها.
            if held > 0 || edge_held > 0 || side_held > 0 {
                if input_desktop_is_secure() {
                    held = 0;
                    edge_held = 0;
                    side_held = 0;
                    if !secure_seen {
                        secure_seen = true;
                        log_line("nav reset: secure desktop");
                    }
                    continue;
                }
            } else {
                secure_seen = false;
            }
            if NAV_SUPPRESS.load(Ordering::SeqCst) {
                if !ctrl_alt_down() && !at_edge && !at_side {
                    NAV_SUPPRESS.store(false, Ordering::SeqCst);
                }
                held = 0;
                edge_held = 0;
                side_held = 0;
                continue;
            }
            if DRAG_ACTIVE.load(Ordering::SeqCst) || NAV_ACTIVE.load(Ordering::SeqCst) {
                held = 0;
                edge_held = 0;
                side_held = 0;
                continue;
            }
            let mut open = false;
            let mut via_hover = false;
            if ctrl_alt_down() && !left_button_down() {
                held += 40;
                edge_held = 0;
                side_held = 0;
                if held >= NAV_DWELL_MS {
                    held = 0;
                    open = true;
                }
            } else {
                held = 0;
                if at_edge && !left_button_down() {
                    edge_held += 40;
                    if edge_held >= EDGE_DWELL_MS.load(Ordering::SeqCst) {
                        edge_held = 0;
                        open = true;
                        via_hover = true;
                    }
                } else {
                    edge_held = 0;
                }
                if at_side && !at_edge && !left_button_down() {
                    side_held += 40;
                    if side_held >= SIDE_DWELL_MS.load(Ordering::SeqCst) {
                        side_held = 0;
                        NAV_SUPPRESS.store(true, Ordering::SeqCst);
                        unsafe {
                            let _ = PostMessageW(
                                HWND(target as *mut _),
                                WM_SIDE_MOVE,
                                WPARAM(side_dir as usize),
                                LPARAM(0),
                            );
                        }
                    }
                } else {
                    side_held = 0;
                }
            }
            if open {
                if input_desktop_is_secure() {
                    log_line("nav blocked: secure desktop");
                    held = 0;
                    edge_held = 0;
                    side_held = 0;
                    continue;
                }
                unsafe {
                    let _ = PostMessageW(
                        HWND(target as *mut _),
                        WM_NAV_SHOW,
                        WPARAM(via_hover as usize),
                        LPARAM(0),
                    );
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    });

    // الاختصار: RegisterHotKey أولا، ثم الهوك الاحتياطي.
    let hotkey_enabled = STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| state.config.hotkey.enabled)
            .unwrap_or(true)
    });
    let left_ok = hotkey_enabled
        && unsafe {
            RegisterHotKey(
                hwnd,
                HOTKEY_LEFT_ID,
                HOT_KEY_MODIFIERS(hotkey_mods),
                NEXT_VK.load(Ordering::SeqCst),
            )
        }
        .is_ok();
    let right_ok = hotkey_enabled
        && unsafe {
            RegisterHotKey(
                hwnd,
                HOTKEY_RIGHT_ID,
                HOT_KEY_MODIFIERS(hotkey_mods),
                PREV_VK.load(Ordering::SeqCst),
            )
        }
        .is_ok();
    if !(left_ok && right_ok) && hotkey_enabled {
        unsafe {
            let _ = UnregisterHotKey(hwnd, HOTKEY_LEFT_ID);
            let _ = UnregisterHotKey(hwnd, HOTKEY_RIGHT_ID);
        }
        let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) }
            .map_err(|err| err.to_string())?;
        STATE.with(|slot| {
            if let Some(state) = slot.borrow_mut().as_mut() {
                state.hook = Some(hook);
            }
        });
    }

    let winevent = unsafe {
        SetWinEventHook(
            EVENT_MOVESIZESTART,
            EVENT_MOVESIZEEND,
            None,
            Some(win_event_proc),
            0,
            0,
            0,
        )
    };
    if !winevent.is_invalid() {
        STATE.with(|slot| {
            if let Some(state) = slot.borrow_mut().as_mut() {
                state.winevent = Some(winevent);
            }
        });
    }

    unsafe {
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")) as u64,
            Ordering::SeqCst,
        );
    }

    let mut message = MSG::default();
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.as_bool() {
        unsafe {
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }

    STATE.with(|slot| {
        if let Some(state) = slot.borrow_mut().take() {
            if let Some(hook) = state.hook {
                unsafe {
                    let _ = UnhookWindowsHookEx(hook);
                }
            }
            if let Some(winevent) = state.winevent {
                unsafe {
                    let _ = UnhookWinEvent(winevent);
                }
            }
        }
    });
    unsafe {
        let _ = UnregisterHotKey(hwnd, HOTKEY_LEFT_ID);
        let _ = UnregisterHotKey(hwnd, HOTKEY_RIGHT_ID);
    }
    Ok(())
}

fn open_desktops() -> Result<VirtualDesktops, String> {
    let mut last_error = String::new();
    // لا تحاول COM قبل جاهزية الشل: عند تسجيل الدخول يفشل الاتصال ويظهر حوار الخطأ.
    let shell_deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        if unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.is_ok() {
            break;
        }
        if std::time::Instant::now() >= shell_deadline {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    let mut first_failure = true;
    let mut first_ready_failure = true;
    for attempt in 1..=10 {
        let ready = unsafe { FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()) }.is_ok();
        match VirtualDesktops::open() {
            Ok(desktop) => return Ok(desktop),
            Err(err) => {
                last_error = err.to_string();
                // سطران أو ثلاثة كحد أقصى بدل سطر لكل محاولة.
                if first_failure || (ready && first_ready_failure) || attempt == 10 {
                    log_line(&format!(
                        "desktop open attempt {attempt}: shell_ready={ready} err={last_error}"
                    ));
                    first_failure = false;
                    if ready {
                        first_ready_failure = false;
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        }
    }
    Err(last_error)
}

unsafe extern "system" fn wndproc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_HOTKEY => {
            let direction = if wparam.0 as i32 == HOTKEY_LEFT_ID {
                -1
            } else {
                1
            };
            request_move(direction);
            LRESULT(0)
        }
        WM_TRAY => {
            let event = lparam.0 as u32;
            // لا نسجّل حركات الماوس (0x0200) حتى لا يتضخم السجل.
            if matches!(event, 0x0202 | 0x0203 | 0x0205) {
                log_line(&format!("tray event 0x{event:04X}"));
            }
            if event == WM_RBUTTONUP {
                show_menu(hwnd);
            } else if event == WM_LBUTTONDBLCLK {
                show_about(hwnd);
            }
            LRESULT(0)
        }
        WM_DRAG_START => {
            start_drag(HWND(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_ABOUT => {
            show_about(hwnd);
            LRESULT(0)
        }
        WM_SIDE_MOVE => {
            edge_side_move(wparam.0 as i32);
            LRESULT(0)
        }
        WM_OPEN_MENU => {
            show_menu(hwnd);
            LRESULT(0)
        }
        WM_SET_HOTKEY => {
            let mods = match wparam.0 {
                0 => MOD_WIN.0 | MOD_SHIFT.0,
                1 => MOD_CONTROL.0 | MOD_ALT.0,
                _ => MOD_CONTROL.0 | MOD_SHIFT.0,
            };
            apply_hotkey(hwnd, mods);
            LRESULT(0)
        }
        WM_NAV_SHOW => {
            if !DRAG_ACTIVE.load(Ordering::SeqCst) {
                start_nav(hwnd, wparam.0 == 1);
            }
            LRESULT(0)
        }
        WM_DRAG_END => {
            // لا ننهِ الجلسة هنا: ويندوز يرسل MOVESIZEEND أثناء إرجاع نافذة
            // مكبّرة (والزر ما زال مضغوطًا). المؤقّت هو من يقرر النهاية.
            log_line("drag end event (ignored; timer decides)");
            // دفاع: جلسة عالقة بلا شريط بعد رفع الزر.
            let reset = STATE.with(|slot| {
                let mut guard = slot.borrow_mut();
                let Some(state) = guard.as_mut() else {
                    return false;
                };
                let stuck = state.drag.as_ref().is_some_and(|drag| !drag.shown);
                if !stuck || left_button_down() {
                    return false;
                }
                state.drag = None;
                DRAG_ACTIVE.store(false, Ordering::SeqCst);
                unsafe {
                    let _ = KillTimer(state.hwnd, TIMER_TRACK);
                }
                true
            });
            if reset {
                hide_picker();
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_TRACK {
                track_tick();
                return LRESULT(0);
            }
            if wparam.0 == TIMER_NAV {
                nav_tick();
                return LRESULT(0);
            }
            if wparam.0 == TIMER_TRAY {
                if add_tray_icon(hwnd) {
                    unsafe {
                        let _ = KillTimer(hwnd, TIMER_TRAY);
                    }
                }
                return LRESULT(0);
            }
            if wparam.0 == TIMER_OSD && !PICKER.with(|picker| picker.borrow().visible) {
                let _ = KillTimer(hwnd, TIMER_OSD);
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if NAV_ACTIVE.load(Ordering::SeqCst) {
                let (x, y) = cursor_position();
                if let Some(index) = picker_hit(x, y) {
                    log_line(&format!("nav click (window) -> desktop {index}"));
                    STATE.with(|slot| {
                        if let Some(state) = slot.borrow().as_ref() {
                            let _ = state.desktop.switch_to(index);
                        }
                    });
                }
                end_nav();
            }
            LRESULT(0)
        }
        WM_SETCURSOR => {
            unsafe {
                SetCursor(LoadCursorW(None, IDC_ARROW).unwrap_or_default());
            }
            LRESULT(1)
        }
        WM_SETTINGCHANGE => {
            refresh_theme_icons(hwnd);
            LRESULT(0)
        }
        WM_PAINT => {
            paint(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            remove_tray_icon(hwnd);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => {
            if message == TASKBAR_CREATED.load(Ordering::SeqCst) as u32 {
                log_line("taskbar recreated -> re-add icon");
                let _ = add_tray_icon(hwnd);
                return LRESULT(0);
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
    }
}

fn request_move(direction: i32) {
    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };

        let hwnd = wd_core::window::foreground();
        log_line(&format!(
            "hotkey dir={direction} hwnd={:?} class={} shell={}",
            hwnd.0,
            wd_core::window::class_name(hwnd),
            wd_core::window::is_shell_window(hwnd)
        ));
        if hwnd.0.is_null() || wd_core::window::is_shell_window(hwnd) {
            return;
        }
        let app_name = wd_core::window::app_name(hwnd);
        let text = strings(state.lang);

        let count = match state.desktop.count() {
            Ok(count) => count,
            Err(_) => return,
        };
        let index = match state.desktop.current_index() {
            Ok(index) => index,
            Err(_) => return,
        };

        let step = if state.reversed {
            -direction
        } else {
            direction
        };
        let target = index as i32 + step;

        if target < 0 || target >= count as i32 {
            let message = if direction > 0 {
                text.no_desktop_right
            } else {
                text.no_desktop_left
            };
            show_osd(state, message, &app_name);
            return;
        }

        log_line(&format!(
            "hotkey move {:?} -> {} ({})",
            text.desktop_word, target, app_name
        ));
        match state.desktop.move_window(hwnd, target as u32) {
            Ok(()) => {
                let title = format!("{} {}", text.desktop_word, target + 1);
                show_osd(state, &title, &app_name);
            }
            Err(_) => show_osd(state, text.cannot_move, &app_name),
        }
    });
}

/// يبدّل السطح باختصار ويندوز الأصلي (Win+Ctrl+سهم) للحصول على الحركة.
pub(crate) fn native_switch_step(step: i32) -> bool {
    let arrow = if step > 0 { VK_RIGHT } else { VK_LEFT };
    let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up {
                    KEYEVENTF_KEYUP
                } else {
                    KEYBD_EVENT_FLAGS(0)
                },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [
        key(VK_LWIN, false),
        key(VK_CONTROL, false),
        key(arrow, false),
        key(arrow, true),
        key(VK_CONTROL, true),
        key(VK_LWIN, true),
    ];
    unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) > 0 }
}

fn edge_side_move(direction: i32) {
    NAV_SUPPRESS.store(true, Ordering::SeqCst);
    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        let text = strings(state.lang);
        let count = match state.desktop.count() {
            Ok(count) => count,
            Err(_) => return,
        };
        let index = match state.desktop.current_index() {
            Ok(index) => index,
            Err(_) => return,
        };
        let step = if state.reversed {
            -direction
        } else {
            direction
        };
        let target = index as i32 + step;
        if target < 0 || target >= count as i32 {
            let message = if direction > 0 {
                text.no_desktop_right
            } else {
                text.no_desktop_left
            };
            let app_name = wd_core::window::app_name(wd_core::window::foreground());
            show_osd(state, message, &app_name);
            return;
        }
        let native_step = if state.reversed { -step } else { step };
        let _ = native_switch_step(native_step);
        let mut switched = false;
        for _ in 0..10 {
            std::thread::sleep(std::time::Duration::from_millis(25));
            if state.desktop.current_index().ok() == Some(target as u32) {
                switched = true;
                break;
            }
        }
        if !switched {
            switched = state.desktop.switch_to(target as u32).is_ok();
        }
        if switched {
            let (screen, _) = crate::monitor::at_cursor();
            let (_, cursor_y) = cursor_position();
            let x = if direction < 0 {
                screen.x + screen.width - 1
            } else {
                screen.x
            };
            unsafe {
                let _ = SetCursorPos(x, cursor_y);
            }
            let app_name = wd_core::window::app_name(wd_core::window::foreground());
            let title = format!("{} {}", text.desktop_word, target + 1);
            show_osd(state, &title, &app_name);
            log_line(&format!("edge side -> desktop {target}"));
        }
    });
}

/// يقصّ زوايا النافذة بمنطقة مستديرة.
pub(crate) fn set_panel_region(hwnd: HWND, width: i32, height: i32, percent: i32) {
    let d = 2 * (wd_ui::theme::PANEL_RADIUS * percent / 100).max(6);
    let rgn = unsafe { CreateRoundRectRgn(0, 0, width + 1, height + 1, d, d) };
    if !rgn.is_invalid() {
        unsafe {
            let _ = SetWindowRgn(hwnd, rgn, true);
        }
    }
}

pub(crate) fn show_osd(state: &mut AppState, title: &str, subtitle: &str) {
    if !state.config.osd.enabled {
        return;
    }
    PICKER.with(|picker| picker.borrow_mut().visible = false);
    OSD_TEXT.with(|text| *text.borrow_mut() = (title.to_string(), subtitle.to_string()));

    let (screen, dpi) = crate::monitor::of_foreground();
    let percent = dpi as i32 * 100 / 96;
    SCALE.with(|scale| scale.set(percent));
    let width = OSD_WIDTH * percent / 100;
    let height = OSD_HEIGHT * percent / 100;
    let x = screen.x + (screen.width - width) / 2;
    let y = screen.y + screen.height - height - 120 * percent / 100;

    unsafe {
        let _ = SetWindowPos(
            state.hwnd,
            HWND_TOPMOST,
            x,
            y,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        set_panel_region(state.hwnd, width, height, percent);
        let _ = InvalidateRect(state.hwnd, None, false);
        let _ = ShowWindow(state.hwnd, SW_SHOWNOACTIVATE);
        let _ = UpdateWindow(state.hwnd);
        let _ = SetTimer(state.hwnd, TIMER_OSD, state.config.osd.duration_ms, None);
    }
}

/* ------------------------------ M2: picker ------------------------------ */

/// هل يمكن تسجيل المفتاحين المهيأين بهذه المعدّلات؟
fn hotkey_config_free(hwnd: HWND, mods: u32) -> bool {
    probe_free(hwnd, mods, NEXT_VK.load(Ordering::SeqCst))
        && probe_free(hwnd, mods, PREV_VK.load(Ordering::SeqCst))
}

/// هل يمكن تسجيل زوج الأسهم (Left+Right) بهذه المعدّلات؟
fn hotkey_pair_free(hwnd: HWND, mods: u32) -> bool {
    probe_free(hwnd, mods, VK_LEFT.0 as u32) && probe_free(hwnd, mods, VK_RIGHT.0 as u32)
}

fn ensure_hook(state: &mut AppState) {
    if state.hook.is_some() {
        return;
    }
    match unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) } {
        Ok(hook) => {
            state.hook = Some(hook);
            log_line("hotkey hook installed (fallback)");
        }
        Err(err) => log_line(&format!("hotkey hook failed: {err}")),
    }
}

fn apply_hotkey(osd: HWND, mods: u32) {
    let enabled = STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| state.config.hotkey.enabled)
            .unwrap_or(true)
    });
    if !enabled {
        log_line("hotkey disabled; change ignored");
        return;
    }
    unsafe {
        let _ = UnregisterHotKey(osd, HOTKEY_LEFT_ID);
        let _ = UnregisterHotKey(osd, HOTKEY_RIGHT_ID);
    }
    HOTKEY_MODS.store(mods as isize, Ordering::SeqCst);

    let left = unsafe {
        RegisterHotKey(
            osd,
            HOTKEY_LEFT_ID,
            HOT_KEY_MODIFIERS(mods),
            VK_LEFT.0 as u32,
        )
    }
    .is_ok();
    let right = unsafe {
        RegisterHotKey(
            osd,
            HOTKEY_RIGHT_ID,
            HOT_KEY_MODIFIERS(mods),
            VK_RIGHT.0 as u32,
        )
    }
    .is_ok();
    NEXT_VK.store(VK_LEFT.0 as u32, Ordering::SeqCst);
    PREV_VK.store(VK_RIGHT.0 as u32, Ordering::SeqCst);
    let registered = left && right;
    if !registered {
        unsafe {
            let _ = UnregisterHotKey(osd, HOTKEY_LEFT_ID);
            let _ = UnregisterHotKey(osd, HOTKEY_RIGHT_ID);
        }
    }

    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        let name = combo_name(mods);
        state.config.hotkey.next = format!("{name}+Left");
        state.config.hotkey.prev = format!("{name}+Right");
        if let Err(err) = state.config.save() {
            log_line(&format!("config save failed: {err}"));
        }
        if registered {
            if let Some(hook) = state.hook.take() {
                unsafe {
                    let _ = UnhookWindowsHookEx(hook);
                }
            }
        } else {
            ensure_hook(state);
        }
    });
    log_line(&format!(
        "hotkey -> {} registered={registered}",
        combo_name(mods)
    ));
}

pub(crate) fn show_hotkey_menu(hwnd: HWND) {
    let text = current_strings();
    let menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(_) => return,
    };
    let current = HOTKEY_MODS.load(Ordering::SeqCst) as u32;
    let presets = [
        (HK_WIN_SHIFT, "Win+Shift", MOD_WIN.0 | MOD_SHIFT.0),
        (HK_CTRL_ALT, "Ctrl+Alt", MOD_CONTROL.0 | MOD_ALT.0),
        (HK_CTRL_SHIFT, "Ctrl+Shift", MOD_CONTROL.0 | MOD_SHIFT.0),
    ];

    unsafe {
        for (id, name, mods) in presets {
            let status = if mods == current {
                text.hotkey_current
            } else if hotkey_pair_free(hwnd, mods) {
                text.hotkey_free
            } else {
                text.hotkey_reserved
            };
            let label = format!("{name}  -  {status}");
            let wide_label = wide(&label);
            let _ = AppendMenuW(menu, MF_STRING, id, PCWSTR(wide_label.as_ptr()));
            if mods == current {
                let _ = CheckMenuItem(menu, id as u32, MF_CHECKED.0);
            }
        }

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
            HK_WIN_SHIFT => apply_hotkey(hwnd, MOD_WIN.0 | MOD_SHIFT.0),
            HK_CTRL_ALT => apply_hotkey(hwnd, MOD_CONTROL.0 | MOD_ALT.0),
            HK_CTRL_SHIFT => apply_hotkey(hwnd, MOD_CONTROL.0 | MOD_SHIFT.0),
            _ => {}
        }
    }
}
/// يطبّع زوج الاختصار حسب المواصفة: معدّلات موحّدة، مفتاحان مختلفان.
fn normalize_hotkeys(next_text: &str, prev_text: &str) -> (String, String, bool) {
    let defaults = wd_core::config::HotkeyConfig::default();
    let next = parse_or_default(next_text, &defaults.next);
    let mut prev = parse_or_default(prev_text, &defaults.prev);
    let mut fixed = wd_hooks::HotkeySpec::parse(next_text).is_err()
        || wd_hooks::HotkeySpec::parse(prev_text).is_err();
    if prev.modifiers != next.modifiers || prev.vk == next.vk {
        let vk = if prev.vk == next.vk {
            if next.vk == 0x27 {
                0x25
            } else {
                0x27
            }
        } else {
            prev.vk
        };
        prev = wd_hooks::HotkeySpec {
            modifiers: next.modifiers,
            vk,
        };
        fixed = true;
    }
    (spec_text(next), spec_text(prev), fixed)
}

fn parse_or_default(text: &str, fallback: &str) -> wd_hooks::HotkeySpec {
    wd_hooks::HotkeySpec::parse(text)
        .or_else(|_| wd_hooks::HotkeySpec::parse(fallback))
        .expect("default hotkey is valid")
}

fn spec_text(spec: wd_hooks::HotkeySpec) -> String {
    format!(
        "{}+{}",
        combo_string(spec.modifiers),
        wd_hooks::key_label(spec.vk).unwrap_or_default()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(text: &str) -> wd_hooks::HotkeySpec {
        wd_hooks::HotkeySpec::parse(text).expect("valid")
    }

    #[test]
    fn valid_pair_is_untouched() {
        let (next, prev, fixed) = normalize_hotkeys("Win+Shift+Left", "Win+Shift+Right");
        assert_eq!(
            (next.as_str(), prev.as_str(), fixed),
            ("Win+Shift+Left", "Win+Shift+Right", false)
        );
    }

    #[test]
    fn accepts_any_part_order() {
        let (_, prev, fixed) = normalize_hotkeys("Win+Shift+Left", "2+Ctrl+Alt");
        assert!(fixed);
        assert_eq!(prev, "Win+Shift+2");
    }

    #[test]
    fn repairs_invalid_next_to_default() {
        let (next, _, fixed) = normalize_hotkeys("Win+Shift", "Win+Shift+Right");
        assert!(fixed);
        assert_eq!(next, "Win+Shift+Left");
    }

    #[test]
    fn mixed_modifiers_keep_prev_key() {
        let (_, prev, fixed) = normalize_hotkeys("Win+Shift+Left", "Alt+1");
        assert!(fixed);
        assert_eq!(prev, "Win+Shift+1");
    }

    #[test]
    fn equal_keys_pick_opposite_arrow() {
        let (_, prev, fixed) = normalize_hotkeys("Alt+Right", "Alt+Right");
        assert!(fixed);
        assert_eq!(prev, "Alt+Left");
        assert_eq!(spec(&prev).vk, 0x25);
    }
}
