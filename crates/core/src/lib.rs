//! `wd-core` — كل ما لا يعرف شيئًا عن الواجهة: إصدارات ويندوز وIIDs، والوصول إلى
//! أسطح المكتب عبر واجهات الشل الداخلية، واستعلامات النوافذ، والنصوص، والإعدادات.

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
