//! Botones de la barra de tareas: quita y devuelve el de una ventana sin tocar la ventana.
use std::ffi::c_void;
use std::ptr;

use windows_sys::core::{GUID, HRESULT};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};

const CLSID_TASKBAR_LIST: GUID = GUID::from_u128(0x56FDF344_FD6D_11D0_958A_006097C9A090);
const IID_TASKBAR_LIST: GUID = GUID::from_u128(0x56FDF342_FD6D_11D0_958A_006097C9A090);

type Method = unsafe extern "system" fn(*mut TaskbarList) -> HRESULT;
type TabMethod = unsafe extern "system" fn(*mut TaskbarList, HWND) -> HRESULT;

#[repr(C)]
struct TaskbarList {
    methods: *const Methods,
}

#[repr(C)]
struct Methods {
    query_interface:
        unsafe extern "system" fn(*mut TaskbarList, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut TaskbarList) -> u32,
    release: unsafe extern "system" fn(*mut TaskbarList) -> u32,
    init: Method,
    add_tab: TabMethod,
    delete_tab: TabMethod,
    activate_tab: TabMethod,
    set_active_alt: TabMethod,
}

// Botón de una ventana puesto o quitado, sin avisar si falla
pub(crate) fn set_button(window: HWND, shown: bool) {
    unsafe {
        let apartment = CoInitializeEx(ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut list: *mut TaskbarList = ptr::null_mut();
        let created = CoCreateInstance(
            &CLSID_TASKBAR_LIST,
            ptr::null_mut(),
            CLSCTX_INPROC_SERVER,
            &IID_TASKBAR_LIST,
            ptr::from_mut(&mut list).cast(),
        );
        if created >= 0 && !list.is_null() {
            let methods = &*(*list).methods;
            if (methods.init)(list) >= 0 {
                let change = if shown {
                    methods.add_tab
                } else {
                    methods.delete_tab
                };
                change(list, window);
            }
            (methods.release)(list);
        }
        if apartment >= 0 {
            CoUninitialize();
        }
    }
}
