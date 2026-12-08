//! ألوان وأبعاد وتوقيتات الـOverlay.
//!
//! الألوان بصيغة `0xAARRGGBB`.

pub const PANEL_BG: u32 = 0xE6_1E1E1E;
pub const PANEL_BORDER: u32 = 0xFF_3A3A3A;
pub const CELL_BG: u32 = 0xFF_2B2B2B;
pub const CELL_BORDER: u32 = 0xFF_3A3A3A;
pub const CELL_HOVER_BG: u32 = 0xFF_2F6FEB;
pub const CELL_HOVER_BORDER: u32 = 0xFF_5B93F5;
pub const TEXT: u32 = 0xFF_FFFFFF;
pub const TEXT_DIM: u32 = 0xFF_B0B0B0;

pub const STRIP_TOP_PX: i32 = 96;
pub const STRIP_HEADER_H: i32 = 44;
pub const STRIP_PADDING: i32 = 16;
pub const CELL_W: i32 = 180;
pub const CELL_H: i32 = 120;
pub const CELL_GAP: i32 = 16;
pub const CELL_RADIUS: i32 = 14;

pub const FADE_MS: u32 = 120;
pub const HOVER_MS: u32 = 90;
pub const DWELL_MS: u32 = 400;
pub const ARM_DELAY_MS: u32 = 120;
pub const TICK_MS: u32 = 16;

pub const FONT_FAMILY: &str = "Segoe UI";
pub const FONT_TITLE_SIZE: i32 = 20;
pub const FONT_APP_SIZE: i32 = 11;
pub const FONT_CELL_SIZE: i32 = 15;
/// يحوّل لونًا بصيغة 0xAARRGGBB إلى COLORREF (0x00BBGGRR).
pub const fn colorref(argb: u32) -> u32 {
    let r = (argb >> 16) & 0xFF;
    let g = (argb >> 8) & 0xFF;
    let b = argb & 0xFF;
    (b << 16) | (g << 8) | r
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_argb_to_colorref_without_changing_values() {
        assert_eq!(colorref(PANEL_BG), 0x001E_1E1E);
        assert_eq!(colorref(CELL_BG), 0x002B_2B2B);
        assert_eq!(colorref(TEXT), 0x00FF_FFFF);
        assert_eq!(colorref(TEXT_DIM), 0x00B0_B0B0);
    }
}
