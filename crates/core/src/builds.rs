//! جدول إصدارات ويندوز المدعومة.
//!
//! كل إصدار يختلف في IID الخاص بـ `IVirtualDesktopManagerInternal`، وIID الخاص
//! بـ `IVirtualDesktop`، وأرقام الدوال داخل vtable. الأرقام هنا مطلقة:
//! 0 = QueryInterface، 1 = AddRef، 2 = Release.

/// أرقام الدوال داخل `IVirtualDesktopManagerInternal`.
#[derive(Debug, Clone, Copy)]
pub struct VtblSlots {
    pub move_view_to_desktop: usize,
    pub get_current_desktop: usize,
    pub get_desktops: usize,
    pub switch_desktop: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct BuildProfile {
    pub name: &'static str,
    pub min_build: u32,
    /// شامل؛ استخدم `u32::MAX` للإصدارات المفتوحة.
    pub max_build: u32,
    pub iid_manager_internal: u128,
    pub iid_desktop: u128,
    pub iid_view_collection: u128,
    pub slots: VtblSlots,
}

const IID_VIEW_COLLECTION: u128 = 0x1841_C6D7_4F9D_42C0_AF41_8747538F10E5;

/// Windows 10 2004 → 22H2 (19041–19045).
pub const WIN10_22H2: BuildProfile = BuildProfile {
    name: "Windows 10 2004-22H2",
    min_build: 19041,
    max_build: 19045,
    iid_manager_internal: 0xF315_74D6_B682_4CDC_BD56_1827860ABEC6,
    iid_desktop: 0xFF72_FFDD_BE7E_43FC_9C03_AD81681E88E4,
    iid_view_collection: IID_VIEW_COLLECTION,
    slots: VtblSlots {
        move_view_to_desktop: 4,
        get_current_desktop: 6,
        get_desktops: 7,
        switch_desktop: 9,
    },
};

/// Windows 11 24H2 / 25H2 / 26H2 (26100+).
///
/// 26H2 لم يُتحقق منه بعد؛ نفس المعرّفات حتى يثبت العكس عبر `--diagnose`.
pub const WIN11_24H2_PLUS: BuildProfile = BuildProfile {
    name: "Windows 11 24H2+ (26100+)",
    min_build: 26100,
    max_build: u32::MAX,
    iid_manager_internal: 0x53F5_CA0B_158F_4124_900C_057158060B27,
    iid_desktop: 0x3F07_F4BE_B107_441A_AF0F_39D82529072C,
    iid_view_collection: IID_VIEW_COLLECTION,
    slots: VtblSlots {
        move_view_to_desktop: 4,
        get_current_desktop: 6,
        get_desktops: 7,
        switch_desktop: 9,
    },
};

pub const SUPPORTED: &[BuildProfile] = &[WIN10_22H2, WIN11_24H2_PLUS];

pub fn profile_for(build: u32) -> Option<&'static BuildProfile> {
    SUPPORTED
        .iter()
        .find(|profile| build >= profile.min_build && build <= profile.max_build)
}

/// رقم البناء الحالي.
///
/// `GetVersionEx` مهجور ويعيد قيمًا مزيفة بدون manifest، لذلك نقرأ
/// `CurrentBuildNumber` من الريجستري.
pub fn current_build() -> u32 {
    static CACHE: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *CACHE.get_or_init(|| read_build().unwrap_or(0))
}

fn read_build() -> Option<u32> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};

    let subkey = wide("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion");
    let value = wide("CurrentBuildNumber");
    let mut buffer = [0u16; 32];
    let mut size = (buffer.len() * 2) as u32;

    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr() as *mut _),
            Some(&mut size),
        )
    };
    if status.0 != 0 {
        return None;
    }
    let chars = (size as usize / 2).saturating_sub(1).min(buffer.len());
    String::from_utf16_lossy(&buffer[..chars])
        .trim()
        .parse()
        .ok()
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn win10_builds_map_to_win10_profile() {
        for build in [19041u32, 19044, 19045] {
            assert_eq!(profile_for(build).unwrap().name, WIN10_22H2.name);
        }
    }

    #[test]
    fn win11_builds_map_to_24h2_profile() {
        for build in [26100u32, 26200, 26300] {
            assert_eq!(profile_for(build).unwrap().name, WIN11_24H2_PLUS.name);
        }
    }

    #[test]
    fn unsupported_builds_are_rejected() {
        for build in [19144u32, 22000, 22631] {
            assert!(
                profile_for(build).is_none(),
                "build {build} should be unsupported"
            );
        }
    }
}
