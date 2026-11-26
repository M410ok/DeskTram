//! أحداث قائمة التراي (تُبنى في M2 عند ربط الواجهة).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    ToggleStartup(bool),
    Settings,
    About,
    Exit,
}
