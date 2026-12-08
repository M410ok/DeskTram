//! هندسة شريط الأسطح أثناء السحب.
//!
//! التصميم الكامل في `docs/overlay.md`. هنا: الأوضاع وحساب المواضع (نقي وقابل للاختبار).

use wd_core::config::OverlayConfig;

use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayMode {
    /// حافة علوية + ثبات (افتراضي).
    Edge,
    /// Ctrl+Alt أثناء السحب.
    Modifier,
    /// الاثنان.
    Both,
    /// معطّل.
    Off,
}

impl OverlayMode {
    pub fn parse(value: &str) -> Self {
        match value {
            "modifier" => Self::Modifier,
            "both" => Self::Both,
            "off" => Self::Off,
            _ => Self::Edge,
        }
    }

    pub fn edge_enabled(self) -> bool {
        matches!(self, Self::Edge | Self::Both)
    }

    pub fn modifier_enabled(self) -> bool {
        matches!(self, Self::Modifier | Self::Both)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Screen {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct CellRect {
    pub index: u32,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl CellRect {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }

    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

#[derive(Debug, Clone)]
pub struct Layout {
    pub cells: Vec<CellRect>,
    pub strip: CellRect,
}

/// يحسب مواضع الخلايا: متمركزة أفقيًا، تحت منطقة Snap، وRTL تعكس الترتيب.
pub fn layout(count: u32, rtl: bool, screen: Screen, config: &OverlayConfig) -> Layout {
    let count = count.max(1) as i32;
    let gap = theme::CELL_GAP;
    let available = screen.width - 64;
    // الحد الأدنى صغير حتى تبقى كل الخلايا داخل الشاشة مهما زاد العدد.
    let floor = 8;
    let max_width = ((available - (count - 1) * gap) / count).max(floor);
    let cell_width = config.cell_width.min(max_width).max(floor);
    let cell_height = config.cell_height;

    let total_width = count * cell_width + (count - 1) * gap;
    let start_x = screen.x + (screen.width - total_width) / 2;
    let top = screen.y + config.top_offset_px;

    let mut cells = Vec::with_capacity(count as usize);
    for index in 0..count {
        let x = if rtl {
            start_x + (count - 1 - index) * (cell_width + gap)
        } else {
            start_x + index * (cell_width + gap)
        };
        cells.push(CellRect {
            index: index as u32,
            left: x,
            top,
            right: x + cell_width,
            bottom: top + cell_height,
        });
    }

    let strip = CellRect {
        index: u32::MAX,
        left: start_x - theme::STRIP_PADDING,
        top: top - theme::STRIP_HEADER_H,
        right: start_x + total_width + theme::STRIP_PADDING,
        bottom: top + cell_height + theme::STRIP_PADDING,
    };

    Layout { cells, strip }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen() -> Screen {
        Screen {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        }
    }

    #[test]
    fn ltr_orders_left_to_right() {
        let config = OverlayConfig::default();
        let layout = layout(3, false, screen(), &config);
        assert_eq!(layout.cells.len(), 3);
        assert!(layout.cells[0].left < layout.cells[1].left);
        assert!(layout.cells[1].left < layout.cells[2].left);
    }

    #[test]
    fn rtl_orders_right_to_left() {
        let config = OverlayConfig::default();
        let layout = layout(3, true, screen(), &config);
        assert!(layout.cells[0].left > layout.cells[1].left);
        assert!(layout.cells[1].left > layout.cells[2].left);
    }

    #[test]
    fn strip_is_centered() {
        let config = OverlayConfig::default();
        let layout = layout(2, false, screen(), &config);
        let left_gap = layout.cells[0].left;
        let right_gap = 1920 - layout.cells[1].right;
        assert!((left_gap - right_gap).abs() <= 1);
    }

    #[test]
    fn cells_stay_below_snap_zone() {
        let config = OverlayConfig::default();
        let layout = layout(2, false, screen(), &config);
        assert!(layout.cells[0].top >= 64);
    }

    #[test]
    fn uses_monitor_origin() {
        let config = OverlayConfig::default();
        let second = Screen {
            x: 1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let layout = layout(2, false, second, &config);
        assert!(layout.cells.iter().all(|cell| cell.left >= 1920));
    }

    #[test]
    fn handles_negative_origin_monitor() {
        let config = OverlayConfig::default();
        let left = Screen {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        let layout = layout(3, false, left, &config);
        assert!(layout.cells[0].left >= -1920);
        assert!(layout.cells[2].right <= 0);
    }

    #[test]
    fn many_desktops_stay_on_screen() {
        let config = OverlayConfig::default();
        let layout = layout(40, false, screen(), &config);
        assert!(layout.cells[39].right <= 1920);
        assert!(layout.cells[0].left >= 0);
    }
    #[test]
    fn many_desktops_fit_on_screen() {
        let config = OverlayConfig::default();
        let layout = layout(8, false, screen(), &config);
        assert!(layout.cells[0].width() <= config.cell_width);
        assert!(layout.cells[7].right <= 1920 - 16);
    }
}
