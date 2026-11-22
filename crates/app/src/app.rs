//! تطبيق الخلفية: نافذة لافتة + تراي + اختصار + بدء التشغيل.

use std::cell::RefCell;
use std::sync::atomic::{AtomicIsize, Ordering};

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    GetLastError, SetLastError, COLORREF, ERROR_ALREADY_EXISTS, HINSTANCE, HWND, LPARAM, LRESULT,
    POINT, RECT, WIN32_ERROR, WPARAM,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    SelectObject, SetBkMode, SetTextColor, UpdateWindow, DT_CENTER, DT_SINGLELINE, DT_VCENTER,
    HGDIOBJ, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, RegisterHotKey, UnregisterHotKey, MOD_SHIFT, MOD_WIN, VK_LEFT, VK_LWIN,
    VK_RIGHT, VK_RWIN, VK_SHIFT,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CallNextHookEx, CheckMenuItem, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, FindWindowW, GetClientRect, GetCursorPos,
    GetMessageW, GetSystemMetrics, LoadIconW, MessageBoxW, PostMessageW, PostQuitMessage,
    RegisterClassW, SetForegroundWindow, SetTimer, SetWindowPos, SetWindowsHookExW, ShowWindow,
    TrackPopupMenu, TranslateMessage, UnhookWindowsHookEx, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT,
    HHOOK, HWND_TOPMOST, IDI_APPLICATION, MB_ICONINFORMATION, MB_OK, MF_CHECKED, MF_STRING, MSG,
    SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE,
    TPM_NONOTIFY, TPM_RETURNCMD, WH_KEYBOARD_LL, WM_APP, WM_CLOSE, WM_DESTROY, WM_HOTKEY,
    WM_LBUTTONDBLCLK, WM_PAINT, WM_RBUTTONUP, WM_TIMER, WNDCLASSW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use wd_core::locales::{strings, Lang, Strings};
use wd_core::{Config, VirtualDesktops};

const WM_TRAY: u32 = WM_APP + 1;
const HOTKEY_LEFT_ID: i32 = 1;
const HOTKEY_RIGHT_ID: i32 = 2;
const TIMER_OSD: usize = 1;

const CMD_STARTUP: usize = 100;
const CMD_ABOUT: usize = 101;
const CMD_EXIT: usize = 102;

const OSD_WIDTH: i32 = 420;
const OSD_HEIGHT: i32 = 124;

static HOOK_HWND: AtomicIsize = AtomicIsize::new(0);

struct AppState {
    desktop: VirtualDesktops,
    config: Config,
    lang: Lang,
    reversed: bool,
    hwnd: HWND,
    hook: Option<HHOOK>,
}

thread_local! {
    static STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
    /// نص اللافتة منفصل عن الحالة حتى لا يتعارض الرسم مع أي استعارة قائمة.
    static OSD_TEXT: RefCell<(String, String)> = const { RefCell::new((String::new(), String::new())) };
}

pub fn run() -> Result<(), String> {
    unsafe { SetLastError(WIN32_ERROR(0)) };
    let mutex = unsafe { CreateMutexW(None, true, w!("Local\\WinDesktop2.SingleInstance.2")) }
        .map_err(|err| err.to_string())?;
    let _ = mutex;

    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        return Ok(());
    }

    let config = Config::load();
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

    let desktop = open_desktops()?;

    let instance = unsafe { GetModuleHandleW(None) }.map_err(|err| err.to_string())?;

    let class_name = w!("WinDesktop2.Osd");
    let window_class = WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wndproc),
        hInstance: HINSTANCE(instance.0),
        hIcon: unsafe { LoadIconW(HINSTANCE::default(), IDI_APPLICATION) }.unwrap_or_default(),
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
            w!("WinDesktop2"),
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

    STATE.with(|slot| {
        *slot.borrow_mut() = Some(AppState {
            desktop,
            config,
            lang,
            reversed,
            hwnd,
            hook: None,
        })
    });

    add_tray_icon(hwnd);

    // الاختصار: RegisterHotKey أولا، ثم الهوك الاحتياطي.
    let left_ok =
        unsafe { RegisterHotKey(hwnd, HOTKEY_LEFT_ID, MOD_WIN | MOD_SHIFT, VK_LEFT.0 as u32) }
            .is_ok();
    let right_ok = unsafe {
        RegisterHotKey(
            hwnd,
            HOTKEY_RIGHT_ID,
            MOD_WIN | MOD_SHIFT,
            VK_RIGHT.0 as u32,
        )
    }
    .is_ok();
    if !(left_ok && right_ok) {
        let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0) }
            .map_err(|err| err.to_string())?;
        STATE.with(|slot| {
            if let Some(state) = slot.borrow_mut().as_mut() {
                state.hook = Some(hook);
            }
        });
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
        let is_arrow = vk == VK_LEFT.0 as u32 || vk == VK_RIGHT.0 as u32;
        if (message == 0x0100 || message == 0x0104) && is_arrow && win_down() && shift_down() {
            let id = if vk == VK_LEFT.0 as u32 {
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

fn win_down() -> bool {
    key_down(VK_LWIN.0 as i32) || key_down(VK_RWIN.0 as i32)
}

fn shift_down() -> bool {
    key_down(VK_SHIFT.0 as i32)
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
            if event == WM_RBUTTONUP {
                show_menu(hwnd);
            } else if event == WM_LBUTTONDBLCLK {
                show_about(hwnd);
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if wparam.0 == TIMER_OSD {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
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
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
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

    let (title, subtitle) = OSD_TEXT.with(|text| text.borrow().clone());

    let mut title_rect = RECT {
        left: 12,
        top: 18,
        right: OSD_WIDTH - 12,
        bottom: 78,
    };
    draw_centered(hdc, &mut title_rect, &title, 26, 0x00FF_FFFF);
    let mut subtitle_rect = RECT {
        left: 12,
        top: 78,
        right: OSD_WIDTH - 12,
        bottom: 110,
    };
    draw_centered(hdc, &mut subtitle_rect, &subtitle, 13, 0x00B0_B0B0);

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
    let font = unsafe { CreateFontW(size, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, w!("Segoe UI")) };
    let old = unsafe { SelectObject(hdc, HGDIOBJ(font.0)) };
    unsafe {
        SetBkMode(hdc, TRANSPARENT);
        SetTextColor(hdc, COLORREF(color));
        let mut wide_text: Vec<u16> = text.encode_utf16().collect();
        DrawTextW(
            hdc,
            &mut wide_text,
            rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
        SelectObject(hdc, old);
        let _ = DeleteObject(HGDIOBJ(font.0));
    }
}

fn add_tray_icon(hwnd: HWND) {
    let text = current_strings();
    let mut data = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        hIcon: unsafe { LoadIconW(HINSTANCE::default(), IDI_APPLICATION) }.unwrap_or_default(),
        ..Default::default()
    };
    copy_wide(&mut data.szTip, text.tray_tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &data);
    }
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

fn current_strings() -> &'static Strings {
    STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map(|state| strings(state.lang))
            .unwrap_or_else(|| strings(Lang::En))
    })
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn show_menu(hwnd: HWND) {
    let menu = match unsafe { CreatePopupMenu() } {
        Ok(menu) => menu,
        Err(_) => return,
    };

    let text = current_strings();
    let startup_text = wide(text.menu_startup);
    let about_text = wide(text.menu_about);
    let exit_text = wide(text.menu_exit);

    unsafe {
        let _ = AppendMenuW(menu, MF_STRING, CMD_STARTUP, PCWSTR(startup_text.as_ptr()));
        if is_startup_enabled() {
            let _ = CheckMenuItem(menu, CMD_STARTUP as u32, MF_CHECKED.0);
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
    let body = wide(text.about_text);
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

fn startup_value_name() -> PCWSTR {
    w!("WinDesktop2")
}

fn startup_key_path() -> PCWSTR {
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
}

fn is_startup_enabled() -> bool {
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

fn enable_startup() -> Result<(), String> {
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

fn disable_startup() -> Result<(), String> {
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

/// هل نسخة أخرى تعمل الآن؟ (نبحث عن نافذة اللافتة)
pub fn is_running() -> bool {
    unsafe { FindWindowW(w!("WinDesktop2.Osd"), PCWSTR::null()) }.is_ok()
}

/// يطلب من النسخة العاملة الخروج.
pub fn request_quit() -> bool {
    match unsafe { FindWindowW(w!("WinDesktop2.Osd"), PCWSTR::null()) } {
        Ok(hwnd) => unsafe { PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok() },
        Err(_) => false,
    }
}

fn request_move(direction: i32) {
    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };

        let hwnd = wd_core::window::foreground();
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

        match state.desktop.move_window(hwnd, target as u32) {
            Ok(()) => {
                let title = format!("{} {}", text.desktop_word, target + 1);
                show_osd(state, &title, &app_name);
            }
            Err(_) => show_osd(state, text.cannot_move, &app_name),
        }
    });
}

fn show_osd(state: &mut AppState, title: &str, subtitle: &str) {
    OSD_TEXT.with(|text| *text.borrow_mut() = (title.to_string(), subtitle.to_string()));

    let screen_width = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let screen_height = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    let x = (screen_width - OSD_WIDTH) / 2;
    let y = screen_height - OSD_HEIGHT - 120;

    unsafe {
        let _ = SetWindowPos(
            state.hwnd,
            HWND_TOPMOST,
            x,
            y,
            OSD_WIDTH,
            OSD_HEIGHT,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = ShowWindow(state.hwnd, SW_SHOWNOACTIVATE);
        let _ = UpdateWindow(state.hwnd);
        let _ = SetTimer(state.hwnd, TIMER_OSD, state.config.osd.duration_ms, None);
    }
}
