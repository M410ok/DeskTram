//! رسم اللافتة (OSD) وشريط الأسطح.

use std::ffi::c_void;

use windows::core::w;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateCompatibleDC, CreateDIBSection, CreateFontW, CreateSolidBrush, DeleteDC,
    DeleteObject, DrawTextW, EndPaint, FillRect, FrameRect, GetDC, ReleaseDC, SelectObject,
    SetBkMode, SetTextColor, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    BLENDFUNCTION, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER, DT_END_ELLIPSIS, DT_SINGLELINE,
    DT_VCENTER, HGDIOBJ, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowRect, UpdateLayeredWindow, ULW_ALPHA,
};

use crate::app::{OSD_TEXT, SCALE};
use crate::picker::PICKER;

/// يرسم نافذة اللافتة أو الشريط حسب الحالة.
pub(crate) fn paint(hwnd: HWND) {
    let mut paint_struct = PAINTSTRUCT::default();
    let _ = unsafe { BeginPaint(hwnd, &mut paint_struct) };

    let mut client = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut client);
    }
    let mut window_rect = RECT::default();
    unsafe {
        let _ = GetWindowRect(hwnd, &mut window_rect);
    }
    let width = (window_rect.right - window_rect.left).max(1);
    let height = (window_rect.bottom - window_rect.top).max(1);
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let screen_dc = unsafe { GetDC(None) };
    let mem_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let mut bits: *mut c_void = std::ptr::null_mut();
    let Ok(bitmap) =
        (unsafe { CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) })
    else {
        unsafe {
            if !mem_dc.is_invalid() {
                let _ = DeleteDC(mem_dc);
            }
            if !screen_dc.is_invalid() {
                let _ = ReleaseDC(None, screen_dc);
            }
            let _ = EndPaint(hwnd, &paint_struct);
        }
        return;
    };
    let old = unsafe { SelectObject(mem_dc, bitmap) };
    let hdc = mem_dc;

    let brush =
        unsafe { CreateSolidBrush(COLORREF(wd_ui::theme::colorref(wd_ui::theme::PANEL_BG))) };
    unsafe {
        FillRect(hdc, &client, brush);
        let _ = DeleteObject(HGDIOBJ(brush.0));
    }

    let picker_visible = PICKER.with(|picker| picker.borrow().visible);
    if picker_visible {
        paint_picker(hdc, &client);
    } else {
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
    }

    let cells = if picker_visible {
        PICKER.with(|picker| picker.borrow().cells.clone())
    } else {
        Vec::new()
    };
    apply_alpha(bits, width, height, &window_rect, &cells);

    unsafe {
        let dst = POINT {
            x: window_rect.left,
            y: window_rect.top,
        };
        let size = SIZE {
            cx: width,
            cy: height,
        };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = UpdateLayeredWindow(
            hwnd,
            screen_dc,
            Some(&dst as *const POINT),
            Some(&size as *const SIZE),
            mem_dc,
            Some(&src as *const POINT),
            COLORREF(0),
            Some(&blend as *const BLENDFUNCTION),
            ULW_ALPHA,
        );
        let _ = SelectObject(mem_dc, old);
        let _ = DeleteObject(HGDIOBJ(bitmap.0));
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
        let _ = EndPaint(hwnd, &paint_struct);
    }
}

/// يضبط ألفا كل بكسل: الخلايا معتمة، والنص/الإطار معتم، والخلفية شفافة جزئيًا.
fn apply_alpha(
    bits: *mut c_void,
    width: i32,
    height: i32,
    origin: &RECT,
    cells: &[wd_ui::CellRect],
) {
    if bits.is_null() {
        return;
    }
    let len = (width.max(0) as usize) * (height.max(0) as usize) * 4;
    let pixels = unsafe { std::slice::from_raw_parts_mut(bits as *mut u8, len) };
    for y in 0..height {
        for x in 0..width {
            let index = ((y * width + x) as usize) * 4;
            let blue = pixels[index];
            let green = pixels[index + 1];
            let red = pixels[index + 2];
            let sx = origin.left + x;
            let sy = origin.top + y;
            let in_cell = cells.iter().any(|cell| {
                sx >= cell.left && sx < cell.right && sy >= cell.top && sy < cell.bottom
            });
            let alpha = if in_cell || red.max(green).max(blue) >= 80 {
                255u32
            } else {
                wd_ui::theme::PANEL_ALPHA as u32
            };
            pixels[index] = ((blue as u32 * alpha + 127) / 255) as u8;
            pixels[index + 1] = ((green as u32 * alpha + 127) / 255) as u8;
            pixels[index + 2] = ((red as u32 * alpha + 127) / 255) as u8;
            pixels[index + 3] = alpha as u8;
        }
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
