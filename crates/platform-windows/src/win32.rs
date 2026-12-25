//! Llamadas a la API de Windows sobre ventanas y procesos, con sus fallos como errores del dominio.
use std::io;
use std::ptr;

use dofustabs_core::{PlatformError, Rect};
use windows_sys::core::BOOL;
use windows_sys::Win32::Foundation::{
    CloseHandle, SetLastError, HANDLE, HWND, LPARAM, POINT, RECT,
};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::System::Threading::{
    AttachThreadInput, GetCurrentThreadId, OpenProcess, QueryFullProcessImageNameW,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse as input;
use windows_sys::Win32::UI::WindowsAndMessaging as wm;

use crate::handle::{parse_window_id, window_id};
use crate::keys;
use crate::styles;
use crate::taskbar;

const TITLE_CAPACITY: i32 = 512;
const IMAGE_PATH_CAPACITY: u32 = 32_768;
const PLACEMENT_SIZE: u32 = size_of::<wm::WINDOWPLACEMENT>() as u32;
const DOCK_FLAGS: u32 =
    wm::SWP_FRAMECHANGED | wm::SWP_NOACTIVATE | wm::SWP_NOOWNERZORDER | wm::SWP_SHOWWINDOW;
const PLACE_FLAGS: u32 = DOCK_FLAGS | wm::SWP_NOZORDER;
const FRAME_FLAGS: u32 = wm::SWP_FRAMECHANGED
    | wm::SWP_NOACTIVATE
    | wm::SWP_NOMOVE
    | wm::SWP_NOOWNERZORDER
    | wm::SWP_NOSIZE
    | wm::SWP_NOZORDER;
const ORDER_FLAGS: u32 = wm::SWP_ASYNCWINDOWPOS
    | wm::SWP_NOACTIVATE
    | wm::SWP_NOMOVE
    | wm::SWP_NOOWNERZORDER
    | wm::SWP_NOSIZE;

// Valores propios iguales a los de Windows
const _: () = {
    assert!(styles::WS_BORDER == wm::WS_BORDER);
    assert!(styles::WS_CAPTION == wm::WS_CAPTION);
    assert!(styles::WS_SYSMENU == wm::WS_SYSMENU);
    assert!(styles::WS_THICKFRAME == wm::WS_THICKFRAME);
    assert!(styles::WS_MINIMIZEBOX == wm::WS_MINIMIZEBOX);
    assert!(styles::WS_MAXIMIZEBOX == wm::WS_MAXIMIZEBOX);
    assert!(styles::WS_EX_DLGMODALFRAME == wm::WS_EX_DLGMODALFRAME);
    assert!(styles::WS_EX_CLIENTEDGE == wm::WS_EX_CLIENTEDGE);
    assert!(styles::WS_EX_STATICEDGE == wm::WS_EX_STATICEDGE);
    assert!(styles::WS_EX_TOPMOST == wm::WS_EX_TOPMOST);
    assert!(styles::SW_SHOWNORMAL == wm::SW_SHOWNORMAL as u32);
    assert!(styles::SW_SHOWMINIMIZED == wm::SW_SHOWMINIMIZED as u32);
    assert!(styles::SW_SHOWNOACTIVATE == wm::SW_SHOWNOACTIVATE as u32);
    assert!(styles::SW_SHOWMINNOACTIVE == wm::SW_SHOWMINNOACTIVE as u32);
    assert!(styles::SW_RESTORE == wm::SW_RESTORE as u32);
    assert!(keys::MOD_ALT == input::MOD_ALT);
    assert!(keys::MOD_CONTROL == input::MOD_CONTROL);
    assert!(keys::MOD_SHIFT == input::MOD_SHIFT);
    assert!(keys::MOD_WIN == input::MOD_WIN);
    assert!(keys::MOD_NOREPEAT == input::MOD_NOREPEAT);
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Window(isize);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Owner {
    pub pid: u32,
    pub thread: u32,
}

#[derive(Clone, Copy)]
pub(crate) struct Placement(wm::WINDOWPLACEMENT);

struct ProcessHandle(HANDLE);

impl Drop for ProcessHandle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

struct InputLink {
    from: u32,
    to: u32,
}

impl InputLink {
    // Cola de entrada de este hilo unida a la de otro
    fn open(from: u32, to: u32) -> Option<Self> {
        if to == 0 || to == from {
            return None;
        }
        let attached = unsafe { AttachThreadInput(from, to, 1) } != 0;
        attached.then_some(Self { from, to })
    }
}

impl Drop for InputLink {
    fn drop(&mut self) {
        unsafe { AttachThreadInput(self.from, self.to, 0) };
    }
}

impl Placement {
    // Posición original de una ventana con ese estilo
    pub(crate) fn as_original(self, style: u32) -> Self {
        let mut original = self.0;
        original.showCmd = styles::original_show(style, original.showCmd);
        Self(original)
    }
}

impl Window {
    pub(crate) fn from_id(id: &str) -> Option<Self> {
        parse_window_id(id).map(Self)
    }

    pub(crate) fn id(self) -> String {
        window_id(self.0)
    }

    fn raw(self) -> HWND {
        self.0 as HWND
    }

    // Proceso e hilo dueños de una ventana que existe
    pub(crate) fn owner(self) -> Option<Owner> {
        let mut pid = 0;
        let thread = unsafe { wm::GetWindowThreadProcessId(self.raw(), &mut pid) };
        (thread != 0 && pid != 0).then_some(Owner { pid, thread })
    }

    pub(crate) fn is_visible(self) -> bool {
        unsafe { wm::IsWindowVisible(self.raw()) != 0 }
    }

    pub(crate) fn is_minimized(self) -> bool {
        unsafe { wm::IsIconic(self.raw()) != 0 }
    }

    pub(crate) fn is_maximized(self) -> bool {
        unsafe { wm::IsZoomed(self.raw()) != 0 }
    }

    pub(crate) fn title(self) -> String {
        let mut text = [0u16; TITLE_CAPACITY as usize];
        let copied =
            unsafe { wm::InternalGetWindowText(self.raw(), text.as_mut_ptr(), TITLE_CAPACITY) };
        let length = usize::try_from(copied).unwrap_or(0).min(text.len());
        String::from_utf16_lossy(&text[..length])
    }

    pub(crate) fn style(self) -> Result<u32, PlatformError> {
        self.long(wm::GWL_STYLE, "GetWindowLongW(GWL_STYLE)")
    }

    pub(crate) fn ex_style(self) -> Result<u32, PlatformError> {
        self.long(wm::GWL_EXSTYLE, "GetWindowLongW(GWL_EXSTYLE)")
    }

    pub(crate) fn set_style(self, style: u32) -> Result<(), PlatformError> {
        self.set_long(wm::GWL_STYLE, style, "SetWindowLongW(GWL_STYLE)")
    }

    pub(crate) fn set_ex_style(self, ex_style: u32) -> Result<(), PlatformError> {
        self.set_long(wm::GWL_EXSTYLE, ex_style, "SetWindowLongW(GWL_EXSTYLE)")
    }

    fn long(self, index: i32, call: &str) -> Result<u32, PlatformError> {
        let value = unsafe {
            SetLastError(0);
            wm::GetWindowLongW(self.raw(), index)
        };
        if value == 0 {
            check_last_error(call)?;
        }
        Ok(u32::from_ne_bytes(value.to_ne_bytes()))
    }

    fn set_long(self, index: i32, value: u32, call: &str) -> Result<(), PlatformError> {
        let value = i32::from_ne_bytes(value.to_ne_bytes());
        let previous = unsafe {
            SetLastError(0);
            wm::SetWindowLongW(self.raw(), index, value)
        };
        if previous == 0 {
            check_last_error(call)?;
        }
        Ok(())
    }

    pub(crate) fn placement(self) -> Result<Placement, PlatformError> {
        let mut placement = wm::WINDOWPLACEMENT {
            length: PLACEMENT_SIZE,
            flags: 0,
            showCmd: 0,
            ptMinPosition: POINT { x: 0, y: 0 },
            ptMaxPosition: POINT { x: 0, y: 0 },
            rcNormalPosition: EMPTY_RECT,
        };
        let read = unsafe { wm::GetWindowPlacement(self.raw(), &mut placement) };
        succeeded(read, "GetWindowPlacement")?;
        Ok(Placement(placement))
    }

    // Posición y estado guardados, sin activar la ventana
    pub(crate) fn restore_placement(self, placement: Placement) -> Result<(), PlatformError> {
        let mut quiet = placement.0;
        quiet.length = PLACEMENT_SIZE;
        quiet.showCmd = styles::quiet_show(quiet.showCmd);
        let written = unsafe { wm::SetWindowPlacement(self.raw(), &quiet) };
        succeeded(written, "SetWindowPlacement")
    }

    pub(crate) fn restore_quietly(self) {
        unsafe { wm::ShowWindow(self.raw(), wm::SW_SHOWNOACTIVATE) };
    }

    pub(crate) fn leave_taskbar(self) {
        taskbar::set_button(self.raw(), false);
    }

    pub(crate) fn join_taskbar(self) {
        taskbar::set_button(self.raw(), true);
    }

    pub(crate) fn minimize_quietly(self) {
        unsafe { wm::ShowWindow(self.raw(), wm::SW_SHOWMINNOACTIVE) };
    }

    // Ventana sobre el área y encima de las demás
    pub(crate) fn dock_over(self, area: Rect) -> Result<(), PlatformError> {
        self.set_position(wm::HWND_TOP, area, DOCK_FLAGS)
    }

    // Ventana sobre el área sin cambiar su orden
    pub(crate) fn place_over(self, area: Rect) -> Result<(), PlatformError> {
        self.set_position(ptr::null_mut(), area, PLACE_FLAGS)
    }

    pub(crate) fn refresh_frame(self) -> Result<(), PlatformError> {
        self.set_position(ptr::null_mut(), NO_AREA, FRAME_FLAGS)
    }

    // Ventana encima de las no fijadas sin activarla
    pub(crate) fn put_on_top(self) -> Result<(), PlatformError> {
        self.set_position(wm::HWND_TOPMOST, NO_AREA, ORDER_FLAGS)?;
        self.set_position(wm::HWND_NOTOPMOST, NO_AREA, ORDER_FLAGS)
    }

    pub(crate) fn put_behind(self, front: Window) -> Result<(), PlatformError> {
        self.set_position(front.raw(), NO_AREA, ORDER_FLAGS)
    }

    fn set_position(self, after: HWND, area: Rect, flags: u32) -> Result<(), PlatformError> {
        let Rect {
            x,
            y,
            width,
            height,
        } = area;
        let moved = unsafe { wm::SetWindowPos(self.raw(), after, x, y, width, height, flags) };
        succeeded(moved, "SetWindowPos")
    }

    // Área cliente en píxeles de pantalla
    pub(crate) fn client_rect(self) -> Result<Rect, PlatformError> {
        let mut client = EMPTY_RECT;
        let read = unsafe { wm::GetClientRect(self.raw(), &mut client) };
        succeeded(read, "GetClientRect")?;
        let mut origin = POINT { x: 0, y: 0 };
        let mapped = unsafe { ClientToScreen(self.raw(), &mut origin) };
        if mapped == 0 {
            return Err(PlatformError::Io("ClientToScreen".to_owned()));
        }
        Ok(Rect {
            x: origin.x,
            y: origin.y,
            width: client.right - client.left,
            height: client.bottom - client.top,
        })
    }

    // Ventana en primer plano y con el foco del teclado
    pub(crate) fn bring_to_front(self) {
        let Some(owner) = self.owner() else {
            return;
        };
        let current = unsafe { GetCurrentThreadId() };
        let front = Window(unsafe { wm::GetForegroundWindow() } as isize);
        let front_thread = front.owner().map_or(0, |owner| owner.thread);
        let front_link = InputLink::open(current, front_thread);
        let own_link = (owner.thread != front_thread)
            .then(|| InputLink::open(current, owner.thread))
            .flatten();
        unsafe { wm::SetForegroundWindow(self.raw()) };
        unsafe { input::SetFocus(self.raw()) };
        drop(own_link);
        drop(front_link);
    }
}

const EMPTY_RECT: RECT = RECT {
    left: 0,
    top: 0,
    right: 0,
    bottom: 0,
};
const NO_AREA: Rect = Rect {
    x: 0,
    y: 0,
    width: 0,
    height: 0,
};

// Ventanas de primer nivel del escritorio
pub(crate) fn top_level_windows() -> Result<Vec<Window>, PlatformError> {
    let mut windows: Vec<Window> = Vec::new();
    let list = ptr::from_mut(&mut windows) as LPARAM;
    let listed = unsafe { wm::EnumWindows(Some(collect_window), list) };
    succeeded(listed, "EnumWindows")?;
    Ok(windows)
}

unsafe extern "system" fn collect_window(window: HWND, list: LPARAM) -> BOOL {
    let windows = unsafe { &mut *(list as *mut Vec<Window>) };
    windows.push(Window(window as isize));
    1
}

// Ruta del ejecutable de un proceso
pub(crate) fn process_image(pid: u32) -> Result<String, PlatformError> {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if handle.is_null() {
        return Err(failure("OpenProcess"));
    }
    let process = ProcessHandle(handle);
    let mut path = vec![0u16; IMAGE_PATH_CAPACITY as usize];
    let mut length = IMAGE_PATH_CAPACITY;
    let read = unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            path.as_mut_ptr(),
            &mut length,
        )
    };
    succeeded(read, "QueryFullProcessImageNameW")?;
    let length = usize::try_from(length).unwrap_or(0).min(path.len());
    Ok(String::from_utf16_lossy(&path[..length]))
}

// Error con el último fallo que anotó Windows
pub(crate) fn failure(call: &str) -> PlatformError {
    PlatformError::Io(format!("{call}: {}", io::Error::last_os_error()))
}

pub(crate) fn succeeded(outcome: BOOL, call: &str) -> Result<(), PlatformError> {
    if outcome == 0 {
        Err(failure(call))
    } else {
        Ok(())
    }
}

// Fallo anotado por Windows, si lo hay
fn check_last_error(call: &str) -> Result<(), PlatformError> {
    let error = io::Error::last_os_error();
    if error.raw_os_error().unwrap_or(0) == 0 {
        Ok(())
    } else {
        Err(PlatformError::Io(format!("{call}: {error}")))
    }
}
