//! ألوان وأبعاد وتوقيتات الـOverlay.
//!
//! الألوان بصيغة `0xAARRGGBB`.

pub const PANEL_BG: u32 = 0xE6_1E1E1E;
pub const CELL_BG: u32 = 0xFF_2B2B2B;
pub const TEXT: u32 = 0xFF_FFFFFF;
pub const TEXT_DIM: u32 = 0xFF_B0B0B0;
pub const PANEL_ALPHA: u8 = 215;
pub const PANEL_RADIUS: i32 = 12;

pub const STRIP_HEADER_H: i32 = 44;
pub const STRIP_PADDING: i32 = 16;
pub const CELL_GAP: i32 = 16;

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
