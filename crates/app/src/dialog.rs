//! نافذة رسالة بسيطة بمحاذاة يمين للعربية (بديل MessageBox الذي يترك النص يسارًا).

use std::cell::RefCell;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{CreateFontW, DeleteObject, HGDIOBJ};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::{
    AdjustWindowRect, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetMessageW, GetSystemMetrics, MessageBoxW, PostQuitMessage, RegisterClassW, SendMessageW,
    ShowWindow, TranslateMessage, HMENU, MSG, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, WINDOW_EX_STYLE,
    WINDOW_STYLE, WM_CLOSE, WM_COMMAND, WM_KEYDOWN, WM_SETFONT, WNDCLASSW,
};

const WS_CHILD: u32 = 0x4000_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_POPUP: u32 = 0x8000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const SS_RIGHT: u32 = 0x0000_0002;
const BS_DEFPUSHBUTTON: u32 = 0x0000_0001;

const ID_OK: u16 = 1;
const ID_YES: u16 = 6;
const ID_NO: u16 = 7;

thread_local! {
    static RESULT: RefCell<bool> = const { RefCell::new(false) };
}

fn class_name() -> PCWSTR {
    w!("DeskTram.Message")
}

unsafe extern "system" fn msg_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as u16;
            if id == ID_YES || id == ID_OK {
                RESULT.with(|slot| *slot.borrow_mut() = true);
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_KEYDOWN if wparam.0 == 0x1B => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_CLOSE => {
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

fn ensure_class() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| unsafe {
        let class = WNDCLASSW {
            style: windows::Win32::UI::WindowsAndMessaging::CS_HREDRAW
                | windows::Win32::UI::WindowsAndMessaging::CS_VREDRAW,
            lpfnWndProc: Some(msg_proc),
            hInstance: GetModuleHandleW(None).map(Into::into).unwrap_or_default(),
            hbrBackground: windows::Win32::Graphics::Gdi::HBRUSH(6 as *mut _),
            lpszClassName: class_name(),
            ..Default::default()
        };
        let _ = RegisterClassW(&class);
    });
}

pub fn message(text: &str, rtl: bool) {
    show(text, false, rtl);
}

pub fn confirm(text: &str, rtl: bool) -> bool {
    show(text, true, rtl);
    RESULT.with(|slot| *slot.borrow())
}

fn show(text: &str, yes_no: bool, rtl: bool) {
    ensure_class();
    let scale = (unsafe { GetDpiForSystem() } as i32).max(96) / 96;
    let width = 480 * scale;
    let pad = 18 * scale;
    let button_w = 96 * scale;
    let button_h = 30 * scale;
    let text_w = width - pad * 2;

    let font = unsafe {
        CreateFontW(
            -16 * scale,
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
            0,
            0,
            w!("Segoe UI"),
        )
    };
    let chars_per_line = (text_w / (8 * scale)).max(20) as usize;
    let est_lines: usize = text
        .lines()
        .map(|line| (line.chars().count() / chars_per_line).max(1))
        .sum();
    let text_h = (est_lines as i32 * 24 + 10) * scale;
    let height = (pad + text_h + pad + button_h + pad).max(150 * scale);
    let screen_w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let screen_h = unsafe { GetSystemMetrics(SM_CYSCREEN) };
    let mut window_rect = RECT {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    unsafe {
        let _ = AdjustWindowRect(
            &mut window_rect,
            WINDOW_STYLE(WS_POPUP | WS_CAPTION | WS_SYSMENU),
            false,
        );
    }
    let win_w = window_rect.right - window_rect.left;
    let win_h = window_rect.bottom - window_rect.top;
    let x = (screen_w - win_w) / 2;
    let y = (screen_h - win_h) / 2;
    let title = crate::app::wide("DeskTram");

    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name(),
            PCWSTR(title.as_ptr()),
            WINDOW_STYLE(WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE),
            x,
            y,
            win_w,
            win_h,
            None,
            None,
            None,
            None,
        )
    };
    let hwnd = match hwnd {
        Ok(hwnd) => hwnd,
        Err(_err) => {
            fallback(text, yes_no, rtl);
            return;
        }
    };

    let body = crate::app::wide(text);
    let style = WS_CHILD | WS_VISIBLE | if rtl { SS_RIGHT } else { 0 };
    unsafe {
        if let Ok(label) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("Static"),
            PCWSTR(body.as_ptr()),
            WINDOW_STYLE(style),
            pad,
            pad,
            text_w,
            text_h,
            hwnd,
            None,
            None,
            None,
        ) {
            SendMessageW(label, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        }
    }

    let bottom = height - pad - button_h;
    let first = crate::app::wide(if yes_no {
        if rtl {
            "نعم"
        } else {
            "Yes"
        }
    } else {
        "OK"
    });
    unsafe {
        if let Ok(button) = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("Button"),
            PCWSTR(first.as_ptr()),
            WINDOW_STYLE(WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON),
            pad,
            bottom,
            button_w,
            button_h,
            hwnd,
            HMENU(if yes_no {
                ID_YES as isize
            } else {
                ID_OK as isize
            } as *mut _),
            None,
            None,
        ) {
            SendMessageW(button, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
        }
    }
    if yes_no {
        let no = crate::app::wide(if rtl { "لا" } else { "No" });
        unsafe {
            if let Ok(button) = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("Button"),
                PCWSTR(no.as_ptr()),
                WINDOW_STYLE(WS_CHILD | WS_VISIBLE | WS_TABSTOP),
                pad + button_w + 8 * scale,
                bottom,
                button_w,
                button_h,
                hwnd,
                HMENU(ID_NO as isize as *mut _),
                None,
                None,
            ) {
                SendMessageW(button, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
            }
        }
    }

    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
    }

    let mut msg = MSG::default();
    loop {
        let got = unsafe { GetMessageW(&mut msg, None, 0, 0) };

        if got.0 <= 0 {
            break;
        }
        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }

    unsafe {
        let _ = DestroyWindow(hwnd);
        let _ = DeleteObject(HGDIOBJ(font.0));
    }
}

fn fallback(text: &str, yes_no: bool, rtl: bool) {
    let body = crate::app::wide(text);
    let title = crate::app::wide("DeskTram");
    let mut flags: u32 = if yes_no { 0x4 } else { 0x0 } | 0x30;
    if rtl {
        flags |= 0x0010_0000;
    }
    let answer = unsafe {
        MessageBoxW(
            None,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            windows::Win32::UI::WindowsAndMessaging::MESSAGEBOX_STYLE(flags),
        )
    };
    RESULT.with(|slot| *slot.borrow_mut() = answer.0 == ID_YES as i32);
}
