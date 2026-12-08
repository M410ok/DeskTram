//! `wd-ui` — التراي والـOverlay ونافذة الإعدادات.
//!
//! M1: الهندسة والثيم جاهزان ومُختبران. ربط النوافذ يتم في M2.

#![allow(dead_code)]

pub mod overlay;
pub mod theme;

pub use overlay::{layout, CellRect, Layout, OverlayMode};
