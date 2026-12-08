//! تطبيق الخلفية: نافذة لافتة + تراي + اختصار + بدء التشغيل.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, SetLastError, COLORREF, ERROR_ALREADY_EXISTS, HINSTANCE, HWND,
    LPARAM, LRESULT, POINT, RECT, WIN32_ERROR, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    FrameRect, GetMonitorInfoW, InvalidateRect, MonitorFromPoint, MonitorFromWindow, SelectObject,
    SetBkMode, SetTextColor, UpdateWindow, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_SINGLELINE,
    DT_VCENTER, HGDIOBJ, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL,
    MOD_SHIFT, MOD_WIN, VK_LEFT, VK_LWIN, VK_RIGHT, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    IsUserAnAdmin, ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD,
    NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallNextHookEx, CheckMenuItem, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, FindWindowW, GetClientRect, GetCursorPos,
    GetForegroundWindow, GetMessageW, GetSystemMetrics, GetWindowRect, IsWindowVisible, IsZoomed,
    KillTimer, MessageBoxW, PostMessageW, PostQuitMessage, RegisterClassW, RegisterWindowMessageW,
    SendMessageTimeoutW, SetForegroundWindow, SetTimer, SetWindowPos, SetWindowsHookExW,
    ShowWindow, TrackPopupMenu, TranslateMessage, UnhookWindowsHookEx, CS_HREDRAW, CS_VREDRAW,
    CW_USEDEFAULT, HHOOK, HTCAPTION, HWND_TOP, HWND_TOPMOST, IDYES, MB_ICONINFORMATION,
    MB_ICONWARNING, MB_OK, MB_RTLREADING, MB_YESNO, MF_CHECKED, MF_GRAYED, MF_STRING, MSG,
    SMTO_ABORTIFHUNG, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SWP_NOZORDER, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE, SW_SHOWNORMAL, TPM_NONOTIFY,
    TPM_RETURNCMD, WH_KEYBOARD_LL, WM_APP, WM_CLOSE, WM_DESTROY, WM_HOTKEY, WM_LBUTTONDBLCLK,
    WM_LBUTTONUP, WM_NCHITTEST, WM_PAINT, WM_RBUTTONUP, WM_SETTINGCHANGE, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_LBUTTON, VK_MENU};

use crate::log::{log_line, open_log_folder, set_enabled};
pub use crate::startup::set_startup;
use crate::startup::{
    disable_startup, enable_startup, is_startup_enabled, migrate_startup, refresh_startup_path,
};
use crate::theme::{refresh_theme_icons, system_uses_light_theme, themed_icon};
use wd_core::locales::{strings, Lang, Strings};
use wd_core::{Config, VirtualDesktops};

const WM_TRAY: u32 = WM_APP + 1;
const HOTKEY_LEFT_ID: i32 = 1;
const HOTKEY_RIGHT_ID: i32 = 2;
const TIMER_OSD: usize = 1;
const TIMER_TRACK: usize = 2;
const TIMER_TRAY: usize = 3;

const WM_DRAG_START: u32 = WM_APP + 6;
const WM_DRAG_END: u32 = WM_APP + 7;
const WM_NAV_SHOW: u32 = WM_APP + 8;
const WM_SET_HOTKEY: u32 = WM_APP + 10;
const WM_OPEN_MENU: u32 = WM_APP + 11;
const WM_ABOUT: u32 = WM_APP + 12;
const EVENT_MOVESIZESTART: u32 = 0x000A;
const EVENT_MOVESIZEEND: u32 = 0x000B;
const EDGE_BAND_PX: i32 = 24;
const TRACK_MS: u32 = 16;
/// ثبات Ctrl+Alt قبل فتح شريط التنقّل.
const NAV_DWELL_MS: u32 = 350;
/// إغلاق تلقائي لشريط التنقّل بعد هذا الوقت.
const NAV_TIMEOUT_MS: u64 = 8000;
/// منطقة الحافة (بكسل) التي تفتح الشريط دون سحب.
const EDGE_HOVER_PX: i32 = 3;
/// مدة الثبات على الحافة قبل الفتح.
const EDGE_NAV_DWELL_MS: u32 = 650;

thread_local! {
    /// نسبة DPI للشاشة الحالية (100 = 96dpi).
    static SCALE: std::cell::Cell<i32> = const { std::cell::Cell::new(100) };
}

const CMD_STARTUP: usize = 100;
const CMD_LOGS: usize = 103;
const CMD_ABOUT: usize = 101;
const CMD_EXIT: usize = 102;
const CMD_HOTKEY: usize = 105;
const CMD_ELEVATE: usize = 106;
const CMD_TASK: usize = 107;
const HK_WIN_SHIFT: usize = 200;
const HK_CTRL_ALT: usize = 201;
const HK_CTRL_SHIFT: usize = 202;

const OSD_WIDTH: i32 = 420;
const OSD_HEIGHT: i32 = 124;

/// نسخة معاينة (تبني باسم/قفل مختلف حتى تعمل بجانب الأصلية).
const PREVIEW: bool = option_env!("DESKTRAM_PREVIEW").is_some();

static HOOK_HWND: AtomicIsize = AtomicIsize::new(0);
/// مفاتيح الاختصار (قابلة للتهيئة من config.hotkey.next/prev).
static NEXT_VK: AtomicU32 = AtomicU32::new(0x25);
static PREV_VK: AtomicU32 = AtomicU32::new(0x27);
/// معدّلات اختصار النقل الحالية (MOD_*).
static HOTKEY_MODS: AtomicIsize = AtomicIsize::new((MOD_WIN.0 | MOD_SHIFT.0) as isize);
/// سحب نافذة جارٍ الآن.
static DRAG_ACTIVE: AtomicBool = AtomicBool::new(false);
/// شريط التنقّل (بدون سحب) مفتوح.
static NAV_ACTIVE: AtomicBool = AtomicBool::new(false);
static NAV_HWND: AtomicIsize = AtomicIsize::new(0);
/// رسالة "TaskbarCreated" (تُرسل بعد إعادة تشغيل Explorer).
static TASKBAR_CREATED: AtomicU64 = AtomicU64::new(0);
static NAV_BUTTON_PREV: AtomicBool = AtomicBool::new(false);
static NAV_STARTED_MS: AtomicU64 = AtomicU64::new(0);
/// امنع إعادة الفتح حتى يُرفع Ctrl+Alt بعد إجراء.
static NAV_SUPPRESS: AtomicBool = AtomicBool::new(false);
/// هل فتح الشريط بتمرير الماوس على الحافة مفعّل؟
static EDGE_NAV: AtomicBool = AtomicBool::new(true);

struct AppState {
    desktop: VirtualDesktops,
    config: Config,
    lang: Lang,
    reversed: bool,
    hwnd: HWND,
    hook: Option<HHOOK>,
    winevent: Option<HWINEVENTHOOK>,
    drag: Option<DragState>,
    hotkey_mods: u32,
}

struct DragState {
    hwnd: HWND,
    start_rect: RECT,
    shown: bool,
    edge_since: Option<std::time::Instant>,
    hover: Option<u32>,
}

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
    /// نص اللافتة منفصل عن الحالة حتى لا يتعارض الرسم مع أي استعارة قائمة.
    static OSD_TEXT: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) };
    /// Ø¨ÙŠØ§Ù†Ø§Øª Ø§Ù„Ø´Ø±ÙŠØ· Ø§Ù„Ù…Ø±Ø³ÙˆÙ…ØŒ Ù…Ù†ÙØµÙ„Ø© Ø¹Ù† Ø§Ù„Ø­Ø§Ù„Ø© Ù…Ø«Ù„ Ù†Øµ Ø§Ù„Ù„Ø§ÙØªØ©.
    static PICKER: RefCell<PickerView> = const { RefCell::new(PickerView::new()) };
}

#[derive(Clone, Default)]
struct PickerView {
    visible: bool,
    cells: Vec<wd_ui::CellRect>,
    hover: Option<u32>,
    current: Option<u32>,
    mon_x: i32,
    mon_y: i32,
    header_base: String,
    names: Vec<String>,
    accent: u32,
    strip_left: i32,
    strip_top: i32,
}

impl PickerView {
    const fn new() -> Self {
        Self {
            visible: false,
            cells: Vec::new(),
            hover: None,
            current: None,
            mon_x: 0,
            mon_y: 0,
            header_base: String::new(),
            names: Vec::new(),
            accent: 0x00EB_6F2F,
            strip_left: 0,
            strip_top: 0,
        }
    }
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
        let body = wide(&format!("{} (build {build})", text.unsupported_build));
        let title = wide(text.app_name);
        unsafe {
            let _ = MessageBoxW(None, PCWSTR(body.as_ptr()), PCWSTR(title.as_ptr()), MB_OK);
        }
        log_line(&format!("unsupported build {build}"));
        return Ok(());
    }

    if std::env::args().any(|arg| arg == "--elevated-startup") && is_admin() {
        if let Err(err) = set_elevated_task(true) {
            log_line(&format!("elevated startup task failed: {err}"));
        }
    }
    let desktop = open_desktops().map_err(|err| {
        log_line(&format!("virtual desktop service error: {err}"));
        strings(lang).service_error.to_string()
    })?;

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
        lpszClassName: class_name,
        ..Default::default()
    };
    if unsafe { RegisterClassW(&window_class) } == 0 {
        return Err("RegisterClassW failed".into());
    }

    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST,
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
    let hotkey_mods = combo_mods(&config.hotkey.next);
    if let Ok(spec) = wd_hooks::HotkeySpec::parse(&config.hotkey.next) {
        NEXT_VK.store(spec.vk, Ordering::SeqCst);
    }
    if let Ok(spec) = wd_hooks::HotkeySpec::parse(&config.hotkey.prev) {
        PREV_VK.store(spec.vk, Ordering::SeqCst);
    }
    HOTKEY_MODS.store(hotkey_mods as isize, Ordering::SeqCst);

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
            hotkey_mods,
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
        probe_free(hwnd, hotkey_mods)
    ));
    if first_run {
        let text = strings(lang);
        let status = if probe_free(hwnd, hotkey_mods) {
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
        let mut secure_seen = false;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(40));
            let target = NAV_HWND.load(Ordering::SeqCst);
            if target == 0 {
                continue;
            }
            let (cursor_x, cursor_y) = cursor_position();
            let at_edge = EDGE_NAV.load(Ordering::SeqCst)
                && cursor_y <= EDGE_HOVER_PX
                && !(cursor_x == 0 && cursor_y == 0);
            // أثناء UAC/الشاشة الآمنة نُصفّر العدّادات حتى لا تُفتح بعد إغلاقها.
            if held > 0 || edge_held > 0 {
                if input_desktop_is_secure() {
                    held = 0;
                    edge_held = 0;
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
                if !ctrl_alt_down() && !at_edge {
                    NAV_SUPPRESS.store(false, Ordering::SeqCst);
                }
                held = 0;
                edge_held = 0;
                continue;
            }
            if DRAG_ACTIVE.load(Ordering::SeqCst) || NAV_ACTIVE.load(Ordering::SeqCst) {
                held = 0;
                edge_held = 0;
                continue;
            }
            let mut open = false;
            if ctrl_alt_down() && !left_button_down() {
                held += 40;
                edge_held = 0;
                if held >= NAV_DWELL_MS {
                    held = 0;
                    open = true;
                }
            } else {
                held = 0;
                if at_edge && !left_button_down() {
                    edge_held += 40;
                    if edge_held >= EDGE_NAV_DWELL_MS {
                        edge_held = 0;
                        open = true;
                    }
                } else {
                    edge_held = 0;
                }
            }
            if open {
                if input_desktop_is_secure() {
                    log_line("nav blocked: secure desktop");
                    held = 0;
                    edge_held = 0;
                    continue;
                }
                unsafe {
                    let _ = PostMessageW(HWND(target as *mut _), WM_NAV_SHOW, WPARAM(0), LPARAM(0));
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        }
    });

    // وضع عرض تجريبي للشريط (تشخيص): WD2_DEMO=1
    if std::env::var_os("WD2_DEMO").is_some() {
        let (demo_lang, demo_overlay) = STATE.with(|slot| {
            let guard = slot.borrow();
            match guard.as_ref() {
                Some(state) => (state.lang, state.config.overlay.clone()),
                None => (Lang::Ar, wd_core::config::OverlayConfig::default()),
            }
        });
        show_picker(hwnd, hwnd, demo_lang, &demo_overlay);
    }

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
                VK_LEFT.0 as u32,
            )
        }
        .is_ok();
    let right_ok = hotkey_enabled
        && unsafe {
            RegisterHotKey(
                hwnd,
                HOTKEY_RIGHT_ID,
                HOT_KEY_MODIFIERS(hotkey_mods),
                VK_RIGHT.0 as u32,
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
    for _ in 0..10 {
        match VirtualDesktops::open() {
            Ok(desktop) => return Ok(desktop),
            Err(err) => {
                last_error = err.to_string();
                std::thread::sleep(std::time::Duration::from_millis(300));
            }
        }
    }
    Err(last_error)
}

unsafe extern "system" fn keyboard_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let message = wparam.0 as u32;
        let vk = *(lparam.0 as *const u32);
        let next_vk = NEXT_VK.load(Ordering::SeqCst);
        let prev_vk = PREV_VK.load(Ordering::SeqCst);
        let is_arrow = vk == next_vk || vk == prev_vk;
        if (message == 0x0100 || message == 0x0104)
            && is_arrow
            && mods_down(HOTKEY_MODS.load(Ordering::SeqCst) as u32)
        {
            let id = if vk == next_vk {
                HOTKEY_LEFT_ID
            } else {
                HOTKEY_RIGHT_ID
            };
            let hwnd = HOOK_HWND.load(Ordering::SeqCst);
            if hwnd != 0 {
                let _ = PostMessageW(
                    HWND(hwnd as *mut _),
                    WM_HOTKEY,
                    WPARAM(id as usize),
                    LPARAM(0),
                );
            }
            return LRESULT(1);
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

fn key_down(vk: i32) -> bool {
    (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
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
                start_nav(hwnd);
            }
            LRESULT(0)
        }
        WM_DRAG_END => {
            // لا ننهِ الجلسة هنا: ويندوز يرسل MOVESIZEEND أثناء إرجاع نافذة
            // مكبّرة (والزر ما زال مضغوطًا). المؤقّت هو من يقرر النهاية.
            log_line("drag end event (ignored; timer decides)");
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_TRACK {
                track_tick();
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

fn paint(hwnd: HWND) {
    let mut paint_struct = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut paint_struct) };

    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut client);
    }

    let brush = unsafe { CreateSolidBrush(COLORREF(0x001E_1E1E)) };
    unsafe {
        FillRect(hdc, &client, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
    }

    let picker_visible = PICKER.with(|picker| picker.borrow().visible);
    if picker_visible {
        paint_picker(hdc, &client);
        unsafe {
            let _ = EndPaint(hwnd, &paint_struct);
        }
        return;
    }

    let (title, subtitle) = OSD_TEXT.with(|text| text.borrow().clone());

    let percent = SCALE.with(|scale| scale.get());
    let margin = 12 * percent / 100;
    let mut title_rect = RECT {
        left: margin,
        top: 18 * percent / 100,
        right: client.right - margin,
        bottom: 78 * percent / 100,
    };
    draw_centered(
        hdc,
        &mut title_rect,
        &title,
        26 * percent / 100,
        0x00FF_FFFF,
    );
    let mut subtitle_rect = RECT {
        left: margin,
        top: 78 * percent / 100,
        right: client.right - margin,
        bottom: 110 * percent / 100,
    };
    draw_centered(
        hdc,
        &mut subtitle_rect,
        &subtitle,
        13 * percent / 100,
        0x00B0_B0B0,
    );

    unsafe {
        let _ = EndPaint(hwnd, &paint_struct);
    }
}

fn draw_centered(
    hdc: windows::Win32::Graphics::Gdi::HDC,
    rect: &mut RECT,
    text: &str,
    size: i32,
    color: u32,
) {
    if text.is_empty() {
        return;
    }
    let available = rect.right - rect.left;
    // صغّر الخط حتى يتسع النص، ثم اقتطع بنقاط بدل القطع الأعمى.
    let mut chosen = size;
    let mut fits = false;
    for candidate in [size, size * 4 / 5, size * 3 / 5, (size / 3).max(14)] {
        if candidate <= 0 {
            continue;
        }
        let font = unsafe {
            CreateFontW(
                candidate,
                0,
                0,
                0,
                400,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w!("Segoe UI"),
            )
        };
        let old = unsafe { SelectObject(hdc, HGDIOBJ(font.0)) };
        let mut probe = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let mut buffer: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            DrawTextW(hdc, &mut buffer, &mut probe, DT_CALCRECT | DT_SINGLELINE);
            SelectObject(hdc, old);
            let _ = DeleteObject(HGDIOBJ(font.0));
        }
        if probe.right - probe.left <= available {
            chosen = candidate;
            fits = true;
            break;
        }
    }

    let font = unsafe { CreateFontW(chosen, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI")) };
    let old = unsafe { SelectObject(hdc, HGDIOBJ(font.0)) };
    unsafe {
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, COLORREF(color));
        let mut wide_text: Vec<u16> = text.encode_utf16().collect();
        let mut format = DT_CENTER | DT_VCENTER | DT_SINGLELINE;
        if !fits {
            format |= DT_END_ELLIPSIS;
        }
        DrawTextW(hdc, &mut wide_text, rect, format);
        SelectObject(hdc, old);
        let _ = DeleteObject(HGDIOBJ(font.0));
    }
}

fn add_tray_icon(hwnd: HWND) -> bool {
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

fn remove_tray_icon(hwnd: HWND) {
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

fn copy_wide(destination: &mut [u16], text: &str) {
    let mut index = 0;
    for unit in text.encode_utf16() {
        if index + 1 >= destination.len() {
            break;
        }
        destination[index] = unit;
        index += 1;
    }
    destination[index] = 0;
}

pub(crate) fn current_strings() -> &'static Strings {
    STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| strings(state.lang))
            .unwrap_or_else(|| strings(Lang::En))
    })
}

pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn show_menu(hwnd: HWND) {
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

fn show_about(hwnd: HWND) {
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
    std::fs::copy(&exe, &target).map_err(|err| format!("copy: {err}"))?;
    std::process::Command::new(&target)
        .args(["--run", "--elevated-startup"])
        .spawn()
        .map_err(|err| format!("launch: {err}"))?;
    log_line(&format!("relocated to {}", target.display()));
    let _ = request_quit();
    Ok(())
}
/// هل تعمل الأداة بصلاحيات مسؤول؟
fn is_admin() -> bool {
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
fn elevated_task_enabled() -> bool {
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
fn tune_elevated_task() {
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
fn set_elevated_task(enabled: bool) -> Result<(), String> {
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

/// شاشة المؤشر الحالي وDPI الخاص بها.
fn monitor_at_cursor() -> (wd_ui::overlay::Screen, u32) {
    let (x, y) = cursor_position();
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    monitor_screen(monitor)
}

/// شاشة النافذة الأمامية وDPI الخاص بها.
fn monitor_of_foreground() -> (wd_ui::overlay::Screen, u32) {
    let hwnd = unsafe { GetForegroundWindow() };
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    monitor_screen(monitor)
}

fn monitor_screen(monitor: HMONITOR) -> (wd_ui::overlay::Screen, u32) {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let mut dpi = 96u32;
    unsafe {
        let _ = GetMonitorInfoW(monitor, &mut info);
        let mut dpi_y = 96u32;
        let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y);
    }
    let rect = info.rcMonitor;
    if rect.right <= rect.left || rect.bottom <= rect.top {
        return (
            wd_ui::overlay::Screen {
                x: 0,
                y: 0,
                width: unsafe { GetSystemMetrics(SM_CXSCREEN) },
                height: unsafe { GetSystemMetrics(SM_CYSCREEN) },
            },
            96,
        );
    }
    (
        wd_ui::overlay::Screen {
            x: rect.left,
            y: rect.top,
            width: rect.right - rect.left,
            height: rect.bottom - rect.top,
        },
        dpi.max(96),
    )
}
fn show_osd(state: &mut AppState, title: &str, subtitle: &str) {
    if !state.config.osd.enabled {
        return;
    }
    PICKER.with(|picker| picker.borrow_mut().visible = false);
    OSD_TEXT.with(|text| *text.borrow_mut() = (title.to_string(), subtitle.to_string()));

    let (screen, dpi) = monitor_of_foreground();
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
        let _ = ShowWindow(state.hwnd, SW_SHOWNOACTIVATE);
        let _ = UpdateWindow(state.hwnd);
        let _ = SetTimer(state.hwnd, TIMER_OSD, state.config.osd.duration_ms, None);
    }
}

/* ------------------------------ M2: picker ------------------------------ */

unsafe extern "system" fn win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    let target = HOOK_HWND.load(Ordering::SeqCst);
    if target == 0 || hwnd.0.is_null() {
        return;
    }
    let message = match event {
        EVENT_MOVESIZESTART => WM_DRAG_START,
        EVENT_MOVESIZEEND => WM_DRAG_END,
        _ => return,
    };
    let _ = PostMessageW(
        HWND(target as *mut _),
        message,
        WPARAM(hwnd.0 as usize),
        LPARAM(0),
    );
}

/// هل بدأ السحب من شريط العنوان (وليس من حافة تحجيم)؟
fn drag_on_caption(hwnd: HWND) -> bool {
    let (x, y) = cursor_position();
    let lparam = LPARAM((((y as isize) & 0xFFFF) << 16) | ((x as isize) & 0xFFFF));
    let mut result: usize = 0;
    let handled = unsafe {
        SendMessageTimeoutW(
            hwnd,
            WM_NCHITTEST,
            WPARAM(0),
            lparam,
            SMTO_ABORTIFHUNG,
            250,
            Some(&mut result),
        )
    };
    handled.0 != 0 && result as u32 == HTCAPTION
}

fn start_drag(hwnd: HWND) {
    if hwnd.0.is_null() || wd_core::window::is_shell_window(hwnd) {
        return;
    }
    if !drag_on_caption(hwnd) {
        return;
    }
    // السحب يلغي وضع التنقّل إن كان مفتوحًا.
    if NAV_ACTIVE.load(Ordering::SeqCst) {
        end_nav();
    }
    let Some(rect) = wd_core::window::rect(hwnd) else {
        return;
    };
    DRAG_ACTIVE.store(true, Ordering::SeqCst);
    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        log_line(&format!(
            "drag start hwnd={:?} zoomed={} rect=({},{},{},{})",
            hwnd.0,
            unsafe { IsZoomed(hwnd).as_bool() },
            rect.left,
            rect.top,
            rect.right,
            rect.bottom
        ));
        state.drag = Some(DragState {
            hwnd,
            start_rect: rect,
            shown: false,
            edge_since: None,
            hover: None,
        });
        unsafe {
            let _ = SetTimer(state.hwnd, TIMER_TRACK, TRACK_MS, None);
        }
    });
}

fn track_tick() {
    if NAV_ACTIVE.load(Ordering::SeqCst) {
        nav_tick();
        return;
    }
    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    let button_down = (unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } as u16 & 0x8000) != 0;

    let snapshot = STATE.with(|slot| {
        let guard = slot.borrow();
        let state = guard.as_ref()?;
        let drag = state.drag.as_ref()?;
        Some((
            state.hwnd,
            drag.hwnd,
            drag.start_rect,
            drag.shown,
            drag.hover,
            drag.edge_since,
            state.config.overlay.clone(),
            state.lang,
        ))
    });
    let Some((osd, target, start_rect, shown, hover, edge_since, overlay, lang)) = snapshot else {
        return;
    };

    if !button_down {
        log_line(&format!("tick: button up -> clear (shown={shown})"));
        hide_picker();
        if shown {
            if let Some(index) = hover {
                commit_picker(target, index, overlay.follow_window, start_rect);
            }
        }
        STATE.with(|slot| {
            if let Some(state) = slot.borrow_mut().as_mut() {
                state.drag = None;
                DRAG_ACTIVE.store(false, Ordering::SeqCst);
                unsafe {
                    let _ = KillTimer(state.hwnd, TIMER_TRACK);
                }
            }
        });
        return;
    }

    // لا نلغي الجلسة عند تغيّر الحجم: إرجاع النافذة المكبّرة يغيّر الحجم
    // أثناء السحب نفسه، وكان ذلك يقتل الجلسة قبل أول نبضة.

    let mode = wd_ui::OverlayMode::parse(&overlay.mode);
    let in_band = point.y <= EDGE_BAND_PX;
    let edge_started = if mode.edge_enabled() && in_band {
        edge_since.or_else(|| Some(std::time::Instant::now()))
    } else if !in_band {
        None
    } else {
        edge_since
    };
    let dwell_done = edge_started
        .map(|started| started.elapsed().as_millis() as u32 >= overlay.edge_dwell_ms)
        .unwrap_or(false);
    let modifier_done = mode != wd_ui::OverlayMode::Off && ctrl_alt_down();

    let mut now_shown = shown;
    if !shown && (dwell_done || modifier_done) {
        show_picker(osd, target, lang, &overlay);
        now_shown = true;
    }

    if now_shown {
        // إذا انتقل السحب إلى شاشة أخرى، أعد تثبيت الشريط عليها.
        let (screen, _) = monitor_at_cursor();
        let stale = PICKER.with(|picker| {
            let view = picker.borrow();
            view.mon_x != screen.x || view.mon_y != screen.y
        });
        if stale {
            show_picker(osd, target, lang, &overlay);
        }
    }

    let new_hover = if now_shown {
        picker_hit(point.x, point.y)
    } else {
        None
    };

    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        if let Some(drag) = state.drag.as_mut() {
            drag.shown = now_shown;
            drag.edge_since = edge_started;
            drag.hover = new_hover;
        }
    });
    PICKER.with(|picker| {
        let mut view = picker.borrow_mut();
        if view.hover != new_hover {
            view.hover = new_hover;
            unsafe {
                let _ = InvalidateRect(osd, None, true);
            }
        }
    });
}

fn show_picker(osd: HWND, _target: HWND, lang: Lang, overlay: &wd_core::config::OverlayConfig) {
    log_line("show_picker entered");
    let (screen, dpi) = monitor_at_cursor();
    let (count, current) = STATE.with(|slot| match slot.borrow().as_ref() {
        Some(state) => (
            state.desktop.count().unwrap_or(1),
            state.desktop.current_index().ok(),
        ),
        None => (1, None),
    });
    let percent = dpi as i32 * 100 / 96;
    SCALE.with(|scale| scale.set(percent));
    let mut scaled = overlay.clone();
    scaled.cell_width = overlay.cell_width * percent / 100;
    scaled.cell_height = overlay.cell_height * percent / 100;
    scaled.top_offset_px = overlay.top_offset_px * percent / 100;
    log_line(&format!("picker count={count} current={current:?}"));
    let layout = wd_ui::layout(count, lang == Lang::Ar, screen, &scaled);
    let text = strings(lang);
    let names: Vec<String> = (0..count)
        .map(|index| format!("{} {}", text.desktop_word, index + 1))
        .collect();

    PICKER.with(|picker| {
        let mut view = picker.borrow_mut();
        view.visible = true;
        view.cells = layout.cells.clone();
        view.hover = None;
        view.current = current;
        view.mon_x = screen.x;
        view.mon_y = screen.y;
        view.header_base = if DRAG_ACTIVE.load(Ordering::SeqCst) {
            format!("{} {}", text.mode_move, wd_core::window::app_name(_target))
        } else {
            text.mode_switch.to_string()
        };
        view.names = names;
        view.accent = accent_color();
        view.strip_left = layout.strip.left;
        view.strip_top = layout.strip.top;
    });

    unsafe {
        let _ = SetWindowPos(
            osd,
            HWND_TOPMOST,
            layout.strip.left,
            layout.strip.top,
            layout.strip.width(),
            layout.strip.height(),
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = KillTimer(osd, TIMER_OSD);
        let _ = ShowWindow(osd, SW_SHOWNOACTIVATE);
        let _ = SetWindowPos(
            osd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
        let _ = UpdateWindow(osd);
        let mut actual = RECT::default();
        let _ = GetWindowRect(osd, &mut actual);
        log_line(&format!(
            "picker rect=({},{},{},{}) visible={} actual=({},{},{},{})",
            layout.strip.left,
            layout.strip.top,
            layout.strip.width(),
            layout.strip.height(),
            IsWindowVisible(osd).as_bool(),
            actual.left,
            actual.top,
            actual.right,
            actual.bottom
        ));
    }
}

fn hide_picker() {
    PICKER.with(|picker| picker.borrow_mut().visible = false);
    STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            unsafe {
                let _ = ShowWindow(state.hwnd, SW_HIDE);
            }
        }
    });
}

fn picker_hit(x: i32, y: i32) -> Option<u32> {
    PICKER.with(|picker| {
        picker
            .borrow()
            .cells
            .iter()
            .find(|cell| cell.contains(x, y))
            .map(|cell| cell.index)
    })
}

fn commit_picker(target: HWND, index: u32, follow: bool, start_rect: RECT) {
    log_line(&format!("picker commit -> desktop {index} follow {follow}"));
    // لا نعيد فتح شريط التنقّل فورًا بعد الإفلات لو كان Ctrl+Alt ما زال مضغوطًا.
    NAV_SUPPRESS.store(true, Ordering::SeqCst);
    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        // لا نعيد النافذة لموضعها القديم؛ تبقى حيث أفلتها المستخدم.
        // الاستثناء الوحيد: لو كبّرها Snap أثناء السحب، نعيد حجمها الأصلي.
        if unsafe { IsZoomed(target).as_bool() } {
            unsafe {
                let _ = SetWindowPos(
                    target,
                    HWND_TOP,
                    start_rect.left,
                    start_rect.top,
                    start_rect.right - start_rect.left,
                    start_rect.bottom - start_rect.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
        }
        if state.desktop.move_window(target, index).is_err() {
            let text = strings(state.lang);
            show_osd(state, text.cannot_move, &wd_core::window::app_name(target));
            return;
        }
        if follow {
            let _ = state.desktop.switch_to(index);
        }
        unsafe {
            let _ = SetForegroundWindow(target);
        }
    });
}

fn paint_picker(hdc: windows::Win32::Graphics::Gdi::HDC, client: &RECT) {
    let percent = SCALE.with(|scale| scale.get());
    let (cells, hover, current, names, left, top, accent) = PICKER.with(|picker| {
        let view = picker.borrow();
        (
            view.cells.clone(),
            view.hover,
            view.current,
            view.names.clone(),
            view.strip_left,
            view.strip_top,
            view.accent,
        )
    });

    let panel = unsafe { CreateSolidBrush(COLORREF(0x001E_1E1E)) };
    unsafe {
        FillRect(hdc, client, panel);
        let _ = DeleteObject(HGDIOBJ(panel.0));
    }

    for cell in &cells {
        let mut rect = RECT {
            left: cell.left - left,
            top: cell.top - top,
            right: cell.right - left,
            bottom: cell.bottom - top,
        };
        let hovered = hover == Some(cell.index);
        let color = if hovered {
            accent & 0x00FF_FFFF
        } else {
            0x002B_2B2B
        };
        let brush = unsafe { CreateSolidBrush(COLORREF(color)) };
        unsafe {
            FillRect(hdc, &rect, brush);
            let _ = DeleteObject(HGDIOBJ(brush.0));
        }
        if current == Some(cell.index) {
            let pen = unsafe { CreateSolidBrush(COLORREF(accent & 0x00FF_FFFF)) };
            for depth in 0..3 {
                let frame = RECT {
                    left: rect.left + depth,
                    top: rect.top + depth,
                    right: rect.right - depth,
                    bottom: rect.bottom - depth,
                };
                unsafe {
                    let _ = FrameRect(hdc, &frame, pen);
                }
            }
            unsafe {
                let _ = DeleteObject(HGDIOBJ(pen.0));
            }
        }
        let label = names.get(cell.index as usize).cloned().unwrap_or_default();
        draw_centered(hdc, &mut rect, &label, 15 * percent / 100, 0x00FF_FFFF);
    }

    // ترويسة: الوضع + الهدف
    let header_text = PICKER.with(|picker| {
        let view = picker.borrow();
        match view.hover.and_then(|index| view.names.get(index as usize)) {
            Some(name) => format!("{}  \u{00B7}  {}", view.header_base, name),
            None => view.header_base.clone(),
        }
    });
    if !header_text.is_empty() {
        if let Some(first) = cells.first() {
            let mut area = RECT {
                left: 12,
                top: 8,
                right: client.right - 12,
                bottom: first.top - top - 6,
            };
            draw_centered(
                hdc,
                &mut area,
                &header_text,
                13 * percent / 100,
                0x00B0_B0B0,
            );
        }
    }
}

/// Ù„ÙˆÙ† Ø§Ù„ØªÙ…ÙŠÙŠØ² Ù…Ù† Ø¥Ø¹Ø¯Ø§Ø¯Ø§Øª ÙˆÙŠÙ†Ø¯ÙˆØ² (DWM)ØŒ Ù…Ø¹ Ø¨Ø¯ÙŠÙ„ Ø£Ø²Ø±Ù‚.
fn accent_color() -> u32 {
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let mut value: u32 = 0;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\DWM"),
            w!("AccentColor"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut value as *mut u32 as *mut _),
            Some(&mut size),
        )
    };
    // AccentColor مخزّن 0xAABBGGRR، أي أن البتات 0..23 هي COLORREF (0x00BBGGRR) جاهزة.
    if status.0 == 0 && value != 0 {
        value & 0x00FF_FFFF
    } else {
        0x00EB_6F2F
    }
}

/* --------------------------- navigate mode (M2b) ------------------------- */

fn cursor_position() -> (i32, i32) {
    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    (point.x, point.y)
}

fn ctrl_alt_down() -> bool {
    let ctrl = (unsafe { GetAsyncKeyState(0x11) } as u16 & 0x8000) != 0;
    let alt = (unsafe { GetAsyncKeyState(VK_MENU.0 as i32) } as u16 & 0x8000) != 0;
    ctrl && alt
}

fn left_button_down() -> bool {
    (unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } as u16 & 0x8000) != 0
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|value| value.as_millis() as u64)
        .unwrap_or(0)
}

fn start_nav(osd: HWND) {
    if PICKER.with(|picker| picker.borrow().visible) {
        return;
    }
    let (lang, overlay) = STATE.with(|slot| {
        let guard = slot.borrow();
        match guard.as_ref() {
            Some(state) => (state.lang, state.config.overlay.clone()),
            None => (Lang::Ar, wd_core::config::OverlayConfig::default()),
        }
    });
    NAV_ACTIVE.store(true, Ordering::SeqCst);
    NAV_BUTTON_PREV.store(false, Ordering::SeqCst);
    NAV_STARTED_MS.store(now_ms(), Ordering::SeqCst);
    log_line("nav picker opened");
    show_picker(osd, osd, lang, &overlay);
    unsafe {
        let _ = SetTimer(osd, TIMER_TRACK, TRACK_MS, None);
    }
}

fn end_nav() {
    NAV_ACTIVE.store(false, Ordering::SeqCst);
    NAV_SUPPRESS.store(true, Ordering::SeqCst);
    NAV_BUTTON_PREV.store(false, Ordering::SeqCst);
    hide_picker();
    let osd = NAV_HWND.load(Ordering::SeqCst);
    if osd != 0 {
        unsafe {
            let _ = KillTimer(HWND(osd as *mut _), TIMER_TRACK);
        }
    }
}

fn nav_tick() {
    let osd = NAV_HWND.load(Ordering::SeqCst);
    if osd == 0 {
        end_nav();
        return;
    }
    let osd = HWND(osd as *mut _);

    let mut point = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut point);
    }
    let button = left_button_down();
    let previous = NAV_BUTTON_PREV.swap(button, Ordering::SeqCst);
    let hover = picker_hit(point.x, point.y);

    // Esc للإلغاء.
    let escape = (unsafe { GetAsyncKeyState(0x1B) } as u16 & 0x8000) != 0;
    if escape {
        log_line("nav cancel: escape");
        end_nav();
        return;
    }

    // انتهت المهلة.
    if now_ms().saturating_sub(NAV_STARTED_MS.load(Ordering::SeqCst)) > NAV_TIMEOUT_MS {
        log_line("nav cancel: timeout");
        end_nav();
        return;
    }

    // نقرة كاملة (ضغط ثم رفع) فوق خلية = انتقال.
    if previous && !button {
        log_line(&format!(
            "nav click at ({},{}) hover={hover:?} cells={}",
            point.x,
            point.y,
            PICKER.with(|picker| picker.borrow().cells.len())
        ));
        if let Some(index) = hover {
            log_line(&format!("nav switch -> desktop {index}"));
            STATE.with(|slot| {
                if let Some(state) = slot.borrow().as_ref() {
                    let _ = state.desktop.switch_to(index);
                }
            });
        } else {
            log_line("nav cancel: click outside");
        }
        end_nav();
        return;
    }

    PICKER.with(|picker| {
        let mut view = picker.borrow_mut();
        if view.hover != hover {
            view.hover = hover;
            unsafe {
                let _ = InvalidateRect(osd, None, true);
            }
        }
    });
}

/* ------------------------- hotkey configuration -------------------------- */

fn combo_mods(text: &str) -> u32 {
    wd_hooks::HotkeySpec::parse(text)
        .map(|spec| spec.modifiers)
        .unwrap_or(MOD_WIN.0 | MOD_SHIFT.0)
}

fn combo_name(mods: u32) -> &'static str {
    if mods == MOD_WIN.0 | MOD_SHIFT.0 {
        "Win+Shift"
    } else if mods == MOD_CONTROL.0 | MOD_ALT.0 {
        "Ctrl+Alt"
    } else if mods == MOD_CONTROL.0 | MOD_SHIFT.0 {
        "Ctrl+Shift"
    } else {
        "مخصص"
    }
}

fn mods_down(mask: u32) -> bool {
    let alt = key_down(VK_MENU.0 as i32);
    let ctrl = key_down(0x11);
    let shift = key_down(VK_SHIFT.0 as i32);
    let win = key_down(VK_LWIN.0 as i32) || key_down(VK_RWIN.0 as i32);
    (mask & MOD_ALT.0 == 0 || alt)
        && (mask & MOD_CONTROL.0 == 0 || ctrl)
        && (mask & MOD_SHIFT.0 == 0 || shift)
        && (mask & MOD_WIN.0 == 0 || win)
}

/// هل يمكن تسجيل هذا الاختصار الآن؟ (نحاول ثم نلغي)
fn probe_free(hwnd: HWND, mods: u32) -> bool {
    const PROBE_ID: i32 = 9100;
    let ok = unsafe { RegisterHotKey(hwnd, PROBE_ID, HOT_KEY_MODIFIERS(mods), VK_LEFT.0 as u32) }
        .is_ok();
    if ok {
        unsafe {
            let _ = UnregisterHotKey(hwnd, PROBE_ID);
        }
    }
    ok
}

fn ensure_hook(state: &mut AppState) {
    if state.hook.is_some() {
        return;
    }
    if let Ok(hook) = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) } {
        state.hook = Some(hook);
    }
}

fn apply_hotkey(osd: HWND, mods: u32) {
    let enabled = STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| state.config.hotkey.enabled)
            .unwrap_or(true)
    });
    unsafe {
        let _ = UnregisterHotKey(osd, HOTKEY_LEFT_ID);
        let _ = UnregisterHotKey(osd, HOTKEY_RIGHT_ID);
    }
    if !enabled {
        HOTKEY_MODS.store(mods as isize, Ordering::SeqCst);
        STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            if let Some(state) = guard.as_mut() {
                if let Some(hook) = state.hook.take() {
                    unsafe {
                        let _ = UnhookWindowsHookEx(hook);
                    }
                }
                state.hotkey_mods = mods;
                let name = combo_name(mods);
                state.config.hotkey.next = format!("{name}+Left");
                state.config.hotkey.prev = format!("{name}+Right");
                let _ = state.config.save();
            }
        });
        log_line("hotkey disabled; change ignored");
        return;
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
        state.hotkey_mods = mods;
        let name = combo_name(mods);
        state.config.hotkey.next = format!("{name}+Left");
        state.config.hotkey.prev = format!("{name}+Right");
        let _ = state.config.save();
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

fn show_hotkey_menu(hwnd: HWND) {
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
            } else if probe_free(hwnd, mods) {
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
