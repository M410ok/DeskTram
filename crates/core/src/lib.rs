//! `wd-core` â€” ÙƒÙ„ Ù…Ø§ Ù„Ø§ ÙŠØ¹Ø±Ù Ø´ÙŠØ¦Ù‹Ø§ Ø¹Ù† Ø§Ù„ÙˆØ§Ø¬Ù‡Ø©.
//!
//! - `builds`: Ø¬Ø¯ÙˆÙ„ Ø¥ØµØ¯Ø§Ø±Ø§Øª ÙˆÙŠÙ†Ø¯ÙˆØ² (IIDs + vtable slots).
//! - `com`: Ø§Ù„ÙˆØµÙˆÙ„ Ø¥Ù„Ù‰ Ø£Ø³Ø·Ø­ Ø§Ù„Ù…ÙƒØªØ¨ Ø¹Ø¨Ø± ÙˆØ§Ø¬Ù‡Ø§Øª Ø§Ù„Ø´Ù„ Ø§Ù„Ø¯Ø§Ø®Ù„ÙŠØ©.
//! - `window`: Ø§Ø³ØªØ¹Ù„Ø§Ù…Ø§Øª Ø§Ù„Ù†ÙˆØ§ÙØ° ÙˆØ§Ù„Ø¹Ù…Ù„ÙŠØ§Øª ÙˆØ§Ù„Ø£Ø³Ù…Ø§Ø¡.
//! - `locales`: Ù†ØµÙˆØµ Ø¹Ø±Ø¨ÙŠØ©/Ø¥Ù†Ø¬Ù„ÙŠØ²ÙŠØ©.
//! - `config`: Ø¥Ø¹Ø¯Ø§Ø¯Ø§Øª Ø§Ù„Ù…Ø³ØªØ®Ø¯Ù….

#![allow(dead_code)]
// معرّفات COM مكتوبة بمجموعات مكونات GUID (8-4-4-4-12) لا بمجموعات بايت متساوية.
#![allow(clippy::unusual_byte_groupings)]

pub mod builds;
pub mod com;
pub mod config;
pub mod locales;
pub mod window;

pub use builds::{profile_for, BuildProfile};
pub use com::{CoreError, VirtualDesktops};
pub use config::Config;
