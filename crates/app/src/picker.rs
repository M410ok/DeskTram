//! شريط الأسطح: الحالة، الفتح، لون التمييز.

use std::cell::RefCell;

use std::sync::atomic::Ordering;

use windows::core::w;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{InvalidateRect, UpdateWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, IsWindowVisible, KillTimer, SetWindowPos, ShowWindow, HWND_TOPMOST,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE, SW_SHOWNOACTIVATE,
};

use crate::app::{DRAG_ACTIVE, SCALE, STATE, TIMER_OSD};
use crate::log::log_line;
use wd_core::locales::{strings, Lang};

thread_local! {
    pub(crate) static PICKER: RefCell<PickerView> = const { RefCell::new(PickerView::new()) };
}

#[derive(Clone, Default)]
pub(crate) struct PickerView {
    pub(crate) visible: bool,
    pub(crate) cells: Vec<wd_ui::CellRect>,
    pub(crate) hover: Option<u32>,
    pub(crate) current: Option<u32>,
    pub(crate) mon_x: i32,
    pub(crate) mon_y: i32,
    pub(crate) header_base: String,
    pub(crate) names: Vec<String>,
    pub(crate) accent: u32,
    pub(crate) strip_left: i32,
    pub(crate) strip_top: i32,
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

pub(crate) fn show_picker(
    osd: HWND,
    _target: HWND,
    lang: Lang,
    reversed: bool,
    overlay: &wd_core::config::OverlayConfig,
) {
    log_line("show_picker entered");
    let (screen, dpi) = crate::monitor::at_cursor();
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
    let layout = wd_ui::layout(count, reversed, screen, &scaled);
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
        crate::app::set_panel_region(osd, layout.strip.width(), layout.strip.height(), percent);
        let _ = InvalidateRect(osd, None, false);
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

pub(crate) fn hide_picker() {
    PICKER.with(|picker| picker.borrow_mut().visible = false);
    STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            unsafe {
                let _ = ShowWindow(state.hwnd, SW_HIDE);
            }
        }
    });
}

pub(crate) fn picker_hit(x: i32, y: i32) -> Option<u32> {
    PICKER.with(|picker| {
        picker
            .borrow()
            .cells
            .iter()
            .find(|cell| cell.contains(x, y))
            .map(|cell| cell.index)
    })
}
