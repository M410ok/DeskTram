//! السحب: بدء الجلسة، تتبّعها، والإفلات على سطح.

use std::sync::atomic::Ordering;

use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::InvalidateRect;
use windows::Win32::UI::Accessibility::HWINEVENTHOOK;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowRect, IsZoomed, KillTimer, PostMessageW, SendMessageTimeoutW,
    SetCursorPos, SetForegroundWindow, SetTimer, SetWindowPos, HWND_TOP, SMTO_ABORTIFHUNG,
    SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER, WM_NCHITTEST,
};

use crate::app::{
    native_switch_step, show_osd, DragState, DRAG_ACTIVE, EDGE_WINDOW_BAND_PX, EVENT_MOVESIZEEND,
    EVENT_MOVESIZESTART, NAV_ACTIVE, NAV_SUPPRESS, STATE, TIMER_TRACK, TRACK_MS, WM_DRAG_END,
    WM_DRAG_START,
};
use crate::hotkey::HOOK_HWND;
use crate::log::log_line;
use crate::nav::{end_nav, nav_tick};
use crate::picker::{hide_picker, picker_hit, show_picker, PICKER};
use crate::util::{ctrl_alt_down, cursor_position};
use wd_core::locales::strings;

pub(crate) unsafe extern "system" fn win_event_proc(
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

/// رمز إصابة الاختبار؛ 0 عند المهلة، وNone إن تعذّرت قراءة النافذة.
fn drag_kind(hwnd: HWND) -> Option<u32> {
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
    if handled.0 != 0 {
        return Some(result as u32);
    }
    let mut rect = RECT::default();
    if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
        return None;
    }
    Some(0)
}

pub(crate) fn start_drag(hwnd: HWND) {
    let active = STATE.with(|slot| {
        slot.borrow()
            .as_ref()
            .is_some_and(|state| state.drag.is_some())
    });
    if active {
        return;
    }
    if hwnd.0.is_null() || wd_core::window::is_shell_window(hwnd) {
        return;
    }
    let Some(hit) = drag_kind(hwnd) else {
        return;
    };
    // تحجيم أفقي/زاوي لا يفتح الشريط؛ HTTOP (12) يبقى مسموحًا.
    let suppress_band = matches!(hit, 10 | 11 | 13 | 14 | 16 | 17);
    // السحب يلغي وضع التنقّل إن كان مفتوحًا.
    if NAV_ACTIVE.load(Ordering::SeqCst) {
        end_nav();
    }
    let Some(rect) = wd_core::window::rect(hwnd) else {
        return;
    };
    let zoomed = unsafe { IsZoomed(hwnd).as_bool() };
    DRAG_ACTIVE.store(true, Ordering::SeqCst);
    STATE.with(|slot| {
        let mut guard = slot.borrow_mut();
        let Some(state) = guard.as_mut() else { return };
        log_line(&format!(
            "drag start hwnd={:?} zoomed={} rect=({},{},{},{})",
            hwnd.0, zoomed, rect.left, rect.top, rect.right, rect.bottom
        ));
        state.drag = Some(DragState {
            hwnd,
            start_rect: rect,
            shown: false,
            edge_since: None,
            hover: None,
            canceled: false,
            suppress_band,
            side_since: None,
        });
        unsafe {
            let _ = SetTimer(state.hwnd, TIMER_TRACK, TRACK_MS, None);
        }
    });
}

pub(crate) fn track_tick() {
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
            drag.canceled,
            drag.suppress_band,
            drag.side_since,
            state.config.overlay.clone(),
            state.lang,
            state.reversed,
        ))
    });
    let Some((
        osd,
        target,
        start_rect,
        shown,
        hover,
        edge_since,
        canceled,
        suppress_band,
        side_since,
        overlay,
        lang,
        reversed,
    )) = snapshot
    else {
        return;
    };

    // Esc يلغي السحب أثناء ظهور الشريط.
    let escape_down = (unsafe { GetAsyncKeyState(0x1B) } as u16 & 0x8001) != 0;
    if shown && !canceled && escape_down {
        log_line("drag cancel: escape");
        hide_picker();
        STATE.with(|slot| {
            let mut guard = slot.borrow_mut();
            let Some(state) = guard.as_mut() else { return };
            if let Some(drag) = state.drag.as_mut() {
                drag.canceled = true;
                drag.shown = false;
                drag.hover = None;
            }
        });
        return;
    }

    if !button_down {
        log_line(&format!("tick: button up -> clear (shown={shown})"));
        hide_picker();
        if !canceled && shown && hover.is_some() {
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
    let (screen, _) = crate::monitor::of_window(target);
    let mut rect = RECT::default();
    let zoomed = unsafe { IsZoomed(target).as_bool() };
    let rect_ok = !zoomed && unsafe { GetWindowRect(target, &mut rect) }.is_ok();
    let window_in_band = rect_ok && rect.top <= screen.y + EDGE_WINDOW_BAND_PX;
    let eligible = window_in_band && !suppress_band;
    let side_dir = if eligible {
        0
    } else if point.x <= screen.x + EDGE_WINDOW_BAND_PX {
        -1
    } else if point.x >= screen.x + screen.width - EDGE_WINDOW_BAND_PX {
        1
    } else {
        0
    };
    let mut side_next = if side_dir == 0 {
        None
    } else {
        side_since.or_else(|| Some(std::time::Instant::now()))
    };
    if side_dir != 0
        && side_next
            .is_some_and(|started| started.elapsed().as_millis() as u32 >= overlay.side_dwell_ms)
    {
        let state_info = STATE.with(|slot| {
            let guard = slot.borrow();
            let state = guard.as_ref()?;
            Some((
                state.desktop.current_index().ok()?,
                state.desktop.count().ok()?,
            ))
        });
        if let Some((index, count)) = state_info {
            let step = if reversed { -side_dir } else { side_dir };
            let side_to = index as i32 + step;
            if side_to >= 0 && side_to < count as i32 {
                commit_picker(target, side_to as u32, false, start_rect);
                if overlay.follow_window {
                    let native_step = if reversed { -step } else { step };
                    let _ = native_switch_step(native_step);
                    let mut switched = false;
                    for _ in 0..10 {
                        std::thread::sleep(std::time::Duration::from_millis(25));
                        let current = STATE.with(|slot| {
                            slot.borrow()
                                .as_ref()
                                .and_then(|state| state.desktop.current_index().ok())
                        });
                        if current == Some(side_to as u32) {
                            switched = true;
                            break;
                        }
                    }
                    if !switched {
                        STATE.with(|slot| {
                            if let Some(state) = slot.borrow().as_ref() {
                                let _ = state.desktop.switch_to(side_to as u32);
                            }
                        });
                    }
                }
                let mut placed = RECT::default();
                if unsafe { GetWindowRect(target, &mut placed) }.is_ok() {
                    let width = placed.right - placed.left;
                    let x = if side_dir < 0 {
                        screen.x + screen.width - width
                    } else {
                        screen.x
                    };
                    let dx = point.x - placed.left;
                    let dy = point.y - placed.top;
                    unsafe {
                        let _ = SetWindowPos(
                            target,
                            HWND_TOP,
                            x,
                            placed.top,
                            0,
                            0,
                            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                        );
                        let _ = SetCursorPos(x + dx, placed.top + dy);
                    }
                }
                hide_picker();
                STATE.with(|slot| {
                    if let Some(state) = slot.borrow_mut().as_mut() {
                        state.drag = None;
                        DRAG_ACTIVE.store(false, Ordering::SeqCst);
                        unsafe {
                            let _ = KillTimer(state.hwnd, TIMER_TRACK);
                        }
                    }
                });
                log_line(&format!("edge side -> desktop {side_to}"));
                return;
            }
            STATE.with(|slot| {
                if let Some(state) = slot.borrow_mut().as_mut() {
                    let text = strings(state.lang);
                    let message = if side_dir > 0 {
                        text.no_desktop_right
                    } else {
                        text.no_desktop_left
                    };
                    show_osd(state, message, &wd_core::window::app_name(target));
                }
            });
            side_next = None;
        }
    }
    let edge_started = if mode.edge_enabled() && eligible {
        edge_since.or_else(|| Some(std::time::Instant::now()))
    } else if !eligible {
        None
    } else {
        edge_since
    };
    let dwell_done = edge_started
        .map(|started| started.elapsed().as_millis() as u32 >= overlay.edge_dwell_ms)
        .unwrap_or(false);
    let modifier_done = mode.modifier_enabled() && ctrl_alt_down();

    let mut now_shown = shown;
    if !shown && !canceled && !escape_down && (dwell_done || modifier_done) {
        show_picker(osd, target, lang, reversed, &overlay);
        now_shown = true;
    }

    if now_shown {
        // إذا انتقل السحب إلى شاشة أخرى، أعد تثبيت الشريط عليها.
        let stale = PICKER.with(|picker| {
            let view = picker.borrow();
            view.mon_x != screen.x || view.mon_y != screen.y
        });
        if stale {
            show_picker(osd, target, lang, reversed, &overlay);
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
            drag.side_since = side_next;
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
