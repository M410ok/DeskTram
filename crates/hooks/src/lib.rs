//! `wd-hooks` — اعتراض الإدخال وتتبّع سحب النوافذ.
//!
//! لا حقن ولا تعديل عمليات أخرى: قراءة فقط، عدا ابتلاع الاختصار المخصّص
//! حتى لا ينفّذ ويندوز سلوكه الأصلي.

pub mod keyboard;
pub mod movesize;

pub use keyboard::{key_label, HotkeySpec};
pub use movesize::{DragEvent, DragPhase, MoveTracker};
