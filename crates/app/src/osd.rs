//! رسم اللافتة (OSD) وشريط الأسطح.

use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, DrawTextW, EndPaint, FillRect,
    FrameRect, SelectObject, SetBkMode, SetTextColor, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS,
    DT_SINGLELINE, DT_VCENTER, HGDIOBJ, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use crate::app::{OSD_TEXT, SCALE};
use crate::picker::PICKER;

/// يرسم نافذة اللافتة أو الشريط حسب الحالة.
pub(crate) fn paint(hwnd: HWND) {
    let mut paint_struct = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut paint_struct) };

    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut client);
    }

    let brush =
        unsafe { CreateSolidBrush(COLORREF(wd_ui::theme::colorref(wd_ui::theme::PANEL_BG))) };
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
        wd_ui::theme::colorref(wd_ui::theme::TEXT),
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
        wd_ui::theme::colorref(wd_ui::theme::TEXT_DIM),
    );
    unsafe {
        let _ = EndPaint(hwnd, &paint_struct);
    }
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

    let panel =
        unsafe { CreateSolidBrush(COLORREF(wd_ui::theme::colorref(wd_ui::theme::PANEL_BG))) };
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
            wd_ui::theme::colorref(wd_ui::theme::CELL_BG)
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
        draw_centered(
            hdc,
            &mut rect,
            &label,
            15 * percent / 100,
            wd_ui::theme::colorref(wd_ui::theme::TEXT),
        );
    }

    // الترويسة بعد الخلفية حتى تبقى ظاهرة.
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
                wd_ui::theme::colorref(wd_ui::theme::TEXT_DIM),
            );
        }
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

    if !fits {
        // لا شيء اتّسع: استخدم أصغر حجم ثم اقتطع.
        chosen = (size / 3).max(14);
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
