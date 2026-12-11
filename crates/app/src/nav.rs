//! وضع التنقّل: شريط بدون سحب، مع مؤقّت ونقر.

use std::sync::atomic::Ordering;

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::app::{
    NAV_ACTIVE, NAV_BUTTON_PREV, NAV_HWND, NAV_STARTED_MS, NAV_SUPPRESS, NAV_TIMEOUT_MS,
    NAV_VIA_HOVER, STATE, TIMER_NAV, TRACK_MS,
};
use crate::log::log_line;
use crate::picker::{hide_picker, picker_hit, show_picker, PICKER};
use crate::util::{ctrl_alt_down, left_button_down, now_ms};
use wd_core::locales::Lang;
pub(crate) fn start_nav(osd: HWND, via_hover: bool) {
    if PICKER.with(|picker| picker.borrow().visible) {
        return;
    }
    let (lang, reversed, overlay) = STATE.with(|slot| {
        let guard = slot.borrow();
        match guard.as_ref() {
            Some(state) => (state.lang, state.reversed, state.config.overlay.clone()),
            None => (Lang::Ar, true, wd_core::config::OverlayConfig::default()),
        }
    });
    NAV_ACTIVE.store(true, Ordering::SeqCst);
    NAV_VIA_HOVER.store(via_hover, Ordering::SeqCst);
    NAV_BUTTON_PREV.store(false, Ordering::SeqCst);
    NAV_STARTED_MS.store(now_ms(), Ordering::SeqCst);
    log_line("nav picker opened");
    show_picker(osd, osd, lang, reversed, &overlay);
    unsafe {
        let _ = SetTimer(osd, TIMER_NAV, TRACK_MS, None);
    }
}

pub(crate) fn end_nav() {
    NAV_ACTIVE.store(false, Ordering::SeqCst);
    NAV_SUPPRESS.store(true, Ordering::SeqCst);
    NAV_BUTTON_PREV.store(false, Ordering::SeqCst);
    hide_picker();
    let osd = NAV_HWND.load(Ordering::SeqCst);
    if osd != 0 {
        unsafe {
            let _ = KillTimer(HWND(osd as *mut _), TIMER_NAV);
        }
    }
}

fn nav_commit(index: u32) {
    log_line(&format!("nav switch -> desktop {index}"));
    STATE.with(|slot| {
        if let Some(state) = slot.borrow().as_ref() {
            let _ = state.desktop.switch_to(index);
        }
    });
}

pub(crate) fn nav_tick() {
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

    // إلغاء تلقائي إذا خرج المؤشر من منطقة الشريط الموسّعة (وضع التمرير فقط).
    if NAV_VIA_HOVER.load(Ordering::SeqCst) {
        let (strip, screen_y) = PICKER.with(|picker| {
            let view = picker.borrow();
            let strip = view
                .cells
                .iter()
                .fold(None::<(i32, i32, i32, i32)>, |acc, cell| {
                    Some(match acc {
                        Some((l, t, r, b)) => (
                            l.min(cell.left),
                            t.min(cell.top),
                            r.max(cell.right),
                            b.max(cell.bottom),
                        ),
                        None => (cell.left, cell.top, cell.right, cell.bottom),
                    })
                });
            (strip, crate::monitor::at_cursor().0.y)
        });
        if let Some((left, top, right, bottom)) = strip {
            let margin = (top - screen_y).max(24);
            let zone_top = (top - margin).max(screen_y);
            if point.x < left - margin
                || point.x > right + margin
                || point.y < zone_top
                || point.y > bottom + margin
            {
                log_line("nav cancel: cursor left zone");
                end_nav();
                return;
            }
        }
    }

    // وضع Ctrl+Alt: رفع المفاتيح ينفّذ الخلية تحت المؤشر أو يلغي.
    if !NAV_VIA_HOVER.load(Ordering::SeqCst) && !ctrl_alt_down() {
        match hover {
            Some(index) => nav_commit(index),
            None => log_line("nav cancel: hotkey released"),
        }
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
            nav_commit(index);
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
