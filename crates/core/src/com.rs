//! الوصول إلى أسطح المكتب عبر واجهات الشل الداخلية (غير الموثقة).
//!
//! نعرّف شكل vtable يدويًا لأن `windows` crate لا يعرف هذه الواجهات، والأرقام
//! تختلف بين إصدارات ويندوز (انظر `builds::VtblSlots`). كل `unsafe` محصور هنا.

use std::ffi::c_void;
use std::ptr::null_mut;

use windows::core::{GUID, HRESULT, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};

use crate::builds::{profile_for, BuildProfile};

const CLSCTX_ALL: u32 = 0x17;
const RPC_C_AUTHN_LEVEL_DEFAULT: u32 = 0;
const RPC_C_IMP_LEVEL_IMPERSONATE: u32 = 3;
const EOAC_NONE: u32 = 0;
const RPC_E_TOO_LATE: u32 = 0x8001_0119;
const E_ACCESSDENIED: u32 = 0x8007_0005;

pub const IID_ISERVICE_PROVIDER: GUID = GUID::from_u128(0x6D51_40C1_7436_11CE_8034_00AA006009FA);
pub const CLSID_IMMERSIVE_SHELL: GUID = GUID::from_u128(0xC2F0_3A33_21F5_47FA_B4BB_156362A2F239);
pub const CLSID_MANAGER_INTERNAL: GUID = GUID::from_u128(0xC5E0_CDCA_7B6E_41B2_9FC4_D93975CC467B);

#[link(name = "ole32")]
extern "system" {
    fn CoCreateInstance(
        rclsid: *const GUID,
        punkouter: *mut c_void,
        dwclscontext: u32,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> HRESULT;

    fn CoInitializeSecurity(
        psecdesc: *mut c_void,
        cauthsvc: i32,
        asauthsvc: *mut c_void,
        preserved1: *mut c_void,
        dwauthnlevel: u32,
        dwimplevel: u32,
        pauthlist: *mut c_void,
        dwcapabilities: u32,
        preserved3: *mut c_void,
    ) -> HRESULT;
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("unsupported Windows build {build}")]
    UnsupportedBuild { build: u32 },
    #[error("COM failure: {0}")]
    Com(String),
    #[error("access denied (elevated window or shell)")]
    AccessDenied,
    #[error("window has no application view")]
    NoView,
    #[error("desktop index {index} out of range (count {count})")]
    IndexOutOfRange { index: u32, count: u32 },
}

/* ----------------------------- vtable shapes ----------------------------- */

#[repr(C)]
struct IVirtualDesktopManagerInternalVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_count: unsafe extern "system" fn(*mut c_void, *mut i32) -> HRESULT,
    move_view_to_desktop:
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void) -> HRESULT,
    can_view_move_desktops:
        unsafe extern "system" fn(*mut c_void, *mut c_void, *mut i32) -> HRESULT,
    get_current_desktop: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    get_desktops: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    get_adjacent_desktop:
        unsafe extern "system" fn(*mut c_void, *mut c_void, i32, *mut *mut c_void) -> HRESULT,
    switch_desktop: unsafe extern "system" fn(*mut c_void, *mut c_void) -> HRESULT,
}

#[repr(C)]
struct IObjectArrayVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_count: unsafe extern "system" fn(*mut c_void, *mut u32) -> HRESULT,
    get_at: unsafe extern "system" fn(*mut c_void, u32, *const GUID, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
struct IApplicationViewCollectionVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_views: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    get_views_by_z_order: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> HRESULT,
    get_views_by_app_user_model_id:
        unsafe extern "system" fn(*mut c_void, PCWSTR, *mut *mut c_void) -> HRESULT,
    get_view_for_hwnd: unsafe extern "system" fn(*mut c_void, HWND, *mut *mut c_void) -> HRESULT,
}

#[repr(C)]
struct IServiceProviderVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    query_service: unsafe extern "system" fn(
        *mut c_void,
        *const GUID,
        *const GUID,
        *mut *mut c_void,
    ) -> HRESULT,
}

/* ------------------------------- wrapper -------------------------------- */

/// مقبض حي على خدمة أسطح المكتب.
pub struct VirtualDesktops {
    manager: *mut c_void,
    views: *mut c_void,
    profile: &'static BuildProfile,
    com_initialized: bool,
}

impl VirtualDesktops {
    pub fn open() -> Result<Self, CoreError> {
        let build = crate::builds::current_build();
        let profile = profile_for(build).ok_or(CoreError::UnsupportedBuild { build })?;

        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr.is_err() {
            return Err(CoreError::Com(format!(
                "CoInitializeEx 0x{:08X}",
                hr.0 as u32
            )));
        }

        // .NET يفعل هذا تلقائيًا؛ بدونه يرفض ImmersiveShell التنشيط.
        unsafe {
            let hr = CoInitializeSecurity(
                null_mut(),
                -1,
                null_mut(),
                null_mut(),
                RPC_C_AUTHN_LEVEL_DEFAULT,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                null_mut(),
                EOAC_NONE,
                null_mut(),
            );
            if hr.is_err() && hr.0 as u32 != RPC_E_TOO_LATE {
                return Err(CoreError::Com(format!(
                    "CoInitializeSecurity 0x{:08X}",
                    hr.0 as u32
                )));
            }
        }

        unsafe {
            let mut provider: *mut c_void = null_mut();
            let hr = CoCreateInstance(
                &CLSID_IMMERSIVE_SHELL,
                null_mut(),
                CLSCTX_ALL,
                &IID_ISERVICE_PROVIDER,
                &mut provider,
            );
            if hr.is_err() || provider.is_null() {
                return Err(map_hresult(hr, "CoCreateInstance(ImmersiveShell)"));
            }

            let manager_iid = guid(profile.iid_manager_internal);
            let views_iid = guid(profile.iid_view_collection);
            let manager = query_service(provider, &CLSID_MANAGER_INTERNAL, &manager_iid);
            let views = query_service(provider, &views_iid, &views_iid);
            release(provider);

            Ok(Self {
                manager: manager?,
                views: views?,
                profile,
                com_initialized: true,
            })
        }
    }

    pub fn profile(&self) -> &'static BuildProfile {
        self.profile
    }

    pub fn count(&self) -> Result<u32, CoreError> {
        unsafe {
            let array = self.desktops_array()?;
            let count = object_array_count(array);
            release(array);
            count
        }
    }

    pub fn current_index(&self) -> Result<u32, CoreError> {
        unsafe {
            let mut current: *mut c_void = null_mut();
            check(((*self.manager_vtbl()).get_current_desktop)(
                self.manager,
                &mut current,
            ))?;

            let array = match self.desktops_array() {
                Ok(array) => array,
                Err(err) => {
                    release(current);
                    return Err(err);
                }
            };
            let count = match object_array_count(array) {
                Ok(count) => count,
                Err(err) => {
                    release(current);
                    release(array);
                    return Err(err);
                }
            };
            let iid = guid(self.profile.iid_desktop);
            let mut found = None;
            for index in 0..count {
                let mut desktop: *mut c_void = null_mut();
                let hr = ((*object_array_vtbl(array)).get_at)(array, index, &iid, &mut desktop);
                if hr.is_ok() && !desktop.is_null() {
                    if desktop == current {
                        found = Some(index);
                    }
                    release(desktop);
                }
            }
            release(array);
            release(current);
            found.ok_or_else(|| CoreError::Com("current desktop not found".into()))
        }
    }

    pub fn move_window(&self, hwnd: HWND, index: u32) -> Result<(), CoreError> {
        unsafe {
            let mut view: *mut c_void = null_mut();
            check(((*self.views_vtbl()).get_view_for_hwnd)(
                self.views, hwnd, &mut view,
            ))?;
            if view.is_null() {
                return Err(CoreError::NoView);
            }

            let array = match self.desktops_array() {
                Ok(array) => array,
                Err(err) => {
                    release(view);
                    return Err(err);
                }
            };

            let count = match object_array_count(array) {
                Ok(count) => count,
                Err(err) => {
                    release(view);
                    release(array);
                    return Err(err);
                }
            };
            if index >= count {
                release(view);
                release(array);
                return Err(CoreError::IndexOutOfRange { index, count });
            }

            let iid = guid(self.profile.iid_desktop);
            let mut desktop: *mut c_void = null_mut();
            let hr = ((*object_array_vtbl(array)).get_at)(array, index, &iid, &mut desktop);
            if hr.is_err() || desktop.is_null() {
                release(view);
                release(array);
                return Err(map_hresult(hr, "IObjectArray::GetAt"));
            }

            let hr = ((*self.manager_vtbl()).move_view_to_desktop)(self.manager, view, desktop);
            release(desktop);
            release(array);
            release(view);
            check(hr)
        }
    }

    pub fn switch_to(&self, index: u32) -> Result<(), CoreError> {
        unsafe {
            let array = self.desktops_array()?;
            let count = match object_array_count(array) {
                Ok(count) => count,
                Err(err) => {
                    release(array);
                    return Err(err);
                }
            };
            if index >= count {
                release(array);
                return Err(CoreError::IndexOutOfRange { index, count });
            }
            let iid = guid(self.profile.iid_desktop);
            let mut desktop: *mut c_void = null_mut();
            let hr = ((*object_array_vtbl(array)).get_at)(array, index, &iid, &mut desktop);
            if hr.is_err() || desktop.is_null() {
                release(array);
                return Err(map_hresult(hr, "IObjectArray::GetAt"));
            }
            let hr = ((*self.manager_vtbl()).switch_desktop)(self.manager, desktop);
            release(desktop);
            release(array);
            check(hr)
        }
    }

    unsafe fn desktops_array(&self) -> Result<*mut c_void, CoreError> {
        let mut array: *mut c_void = null_mut();
        let hr = ((*self.manager_vtbl()).get_desktops)(self.manager, &mut array);
        if hr.is_err() || array.is_null() {
            return Err(map_hresult(hr, "GetDesktops"));
        }
        Ok(array)
    }

    unsafe fn manager_vtbl(&self) -> *const IVirtualDesktopManagerInternalVtbl {
        *(self.manager as *const *const IVirtualDesktopManagerInternalVtbl)
    }

    unsafe fn views_vtbl(&self) -> *const IApplicationViewCollectionVtbl {
        *(self.views as *const *const IApplicationViewCollectionVtbl)
    }
}

impl Drop for VirtualDesktops {
    fn drop(&mut self) {
        unsafe {
            if !self.manager.is_null() {
                release(self.manager);
            }
            if !self.views.is_null() {
                release(self.views);
            }
            if self.com_initialized {
                CoUninitialize();
            }
        }
    }
}

/* ------------------------------- helpers -------------------------------- */

unsafe fn query_service(
    provider: *mut c_void,
    service: &GUID,
    iid: &GUID,
) -> Result<*mut c_void, CoreError> {
    let vtbl = *(provider as *const *const IServiceProviderVtbl);
    let mut out: *mut c_void = null_mut();
    let hr = ((*vtbl).query_service)(provider, service, iid, &mut out);
    if hr.is_err() || out.is_null() {
        return Err(map_hresult(hr, "IServiceProvider::QueryService"));
    }
    Ok(out)
}

unsafe fn object_array_vtbl(array: *mut c_void) -> *const IObjectArrayVtbl {
    *(array as *const *const IObjectArrayVtbl)
}

unsafe fn object_array_count(array: *mut c_void) -> Result<u32, CoreError> {
    let mut count: u32 = 0;
    check(((*object_array_vtbl(array)).get_count)(array, &mut count))?;
    Ok(count)
}

unsafe fn release(object: *mut c_void) {
    if object.is_null() {
        return;
    }
    let vtbl = *(object as *const *const [usize; 3]);
    let release_fn: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute((*vtbl)[2]);
    release_fn(object);
}

fn check(hr: HRESULT) -> Result<(), CoreError> {
    if hr.is_ok() {
        return Ok(());
    }
    if hr.0 as u32 == E_ACCESSDENIED {
        return Err(CoreError::AccessDenied);
    }
    Err(CoreError::Com(format!("0x{:08X}", hr.0 as u32)))
}

fn map_hresult(hr: HRESULT, context: &str) -> CoreError {
    if hr.0 as u32 == E_ACCESSDENIED {
        CoreError::AccessDenied
    } else {
        CoreError::Com(format!("{context} 0x{:08X}", hr.0 as u32))
    }
}

pub fn guid(value: u128) -> GUID {
    GUID::from_u128(value)
}
