//! Atajos globales de Windows, registrados en un hilo propio que atiende su cola de mensajes.
use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::ptr;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use dofustabs_core::{PlatformError, ShortcutAction};
use windows_sys::Win32::Foundation::{ERROR_HOTKEY_ALREADY_REGISTERED, POINT};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, PeekMessageW, PostThreadMessageW, MSG, PM_NOREMOVE, WM_APP, WM_HOTKEY, WM_USER,
};

use crate::keys::{action_of, Hotkey};
use crate::win32::{failure, succeeded};

const THREAD_NAME: &str = "dofustabs-hotkeys";
const WAKE_MESSAGE: u32 = WM_APP;
const START_TIMEOUT: Duration = Duration::from_secs(5);
const REPLY_TIMEOUT: Duration = Duration::from_secs(2);
const STOP_TIMEOUT: Duration = Duration::from_secs(2);

type Reply = Sender<Result<(), PlatformError>>;

enum Order {
    Replace(Vec<Hotkey>, Reply),
    Stop(Sender<()>),
}

pub(crate) struct Hotkeys {
    orders: Sender<Order>,
    thread_id: u32,
    worker: Option<JoinHandle<()>>,
}

impl Hotkeys {
    // Hilo de atajos en marcha, que avisa de cada atajo pulsado
    pub(crate) fn start(
        on_shortcut: impl Fn(ShortcutAction) + Send + 'static,
    ) -> Result<Self, PlatformError> {
        let (orders, pending) = mpsc::channel();
        let (ready, started) = mpsc::channel();
        let worker = thread::Builder::new()
            .name(THREAD_NAME.to_owned())
            .spawn(move || run(&pending, &ready, &on_shortcut))
            .map_err(|error| PlatformError::Unavailable(format!("{THREAD_NAME}: {error}")))?;
        let thread_id = started
            .recv_timeout(START_TIMEOUT)
            .map_err(|error| PlatformError::Unavailable(format!("{THREAD_NAME}: {error}")))?;
        Ok(Self {
            orders,
            thread_id,
            worker: Some(worker),
        })
    }

    // Reemplazo de todos los atajos registrados
    pub(crate) fn replace(&self, hotkeys: Vec<Hotkey>) -> Result<(), PlatformError> {
        let (reply, outcome) = mpsc::channel();
        self.orders
            .send(Order::Replace(hotkeys, reply))
            .map_err(|error| PlatformError::Unavailable(format!("{THREAD_NAME}: {error}")))?;
        self.wake()?;
        outcome
            .recv_timeout(REPLY_TIMEOUT)
            .map_err(|error| PlatformError::Io(format!("{THREAD_NAME}: {error}")))?
    }

    fn wake(&self) -> Result<(), PlatformError> {
        let posted = unsafe { PostThreadMessageW(self.thread_id, WAKE_MESSAGE, 0, 0) };
        succeeded(posted, "PostThreadMessageW")
    }
}

impl Drop for Hotkeys {
    fn drop(&mut self) {
        let (reply, stopped) = mpsc::channel();
        let asked = self.orders.send(Order::Stop(reply)).is_ok() && self.wake().is_ok();
        let worker = self.worker.take();
        let Some(worker) = worker.filter(|worker| asked && !is_current(worker)) else {
            return;
        };
        if stopped.recv_timeout(STOP_TIMEOUT).is_ok() {
            let _ = worker.join();
        }
    }
}

fn is_current(worker: &JoinHandle<()>) -> bool {
    worker.thread().id() == thread::current().id()
}

// Cola de mensajes del hilo hasta que piden parar
fn run(pending: &Receiver<Order>, ready: &Sender<u32>, on_shortcut: &impl Fn(ShortcutAction)) {
    let mut message = MSG {
        hwnd: ptr::null_mut(),
        message: 0,
        wParam: 0,
        lParam: 0,
        time: 0,
        pt: POINT { x: 0, y: 0 },
    };
    unsafe { PeekMessageW(&mut message, ptr::null_mut(), WM_USER, WM_USER, PM_NOREMOVE) };
    if ready.send(unsafe { GetCurrentThreadId() }).is_err() {
        return;
    }
    let mut registered: Vec<i32> = Vec::new();
    while unsafe { GetMessageW(&mut message, ptr::null_mut(), 0, 0) } > 0 {
        match message.message {
            WM_HOTKEY => {
                let action = i32::try_from(message.wParam).ok().and_then(action_of);
                if let Some(action) = action {
                    let _ = panic::catch_unwind(AssertUnwindSafe(|| on_shortcut(action)));
                }
            }
            WAKE_MESSAGE if !serve(pending, &mut registered) => break,
            _ => {}
        }
    }
    let _ = clear(&mut registered);
}

// Atención de las órdenes pendientes
fn serve(pending: &Receiver<Order>, registered: &mut Vec<i32>) -> bool {
    loop {
        match pending.try_recv() {
            Ok(Order::Replace(hotkeys, reply)) => {
                let _ = reply.send(replace(registered, &hotkeys));
            }
            Ok(Order::Stop(reply)) => {
                let _ = clear(registered);
                let _ = reply.send(());
                return false;
            }
            Err(TryRecvError::Disconnected) => return false,
            Err(TryRecvError::Empty) => return true,
        }
    }
}

// Reemplazo de los atajos registrados
fn replace(registered: &mut Vec<i32>, hotkeys: &[Hotkey]) -> Result<(), PlatformError> {
    clear(registered)?;
    for hotkey in hotkeys {
        let taken =
            unsafe { RegisterHotKey(ptr::null_mut(), hotkey.id, hotkey.modifiers, hotkey.key) };
        if taken == 0 {
            let refusal = refusal(hotkey);
            let _ = clear(registered);
            return Err(refusal);
        }
        registered.push(hotkey.id);
    }
    Ok(())
}

fn clear(registered: &mut Vec<i32>) -> Result<(), PlatformError> {
    let mut outcome = Ok(());
    for id in registered.drain(..) {
        let removed = unsafe { UnregisterHotKey(ptr::null_mut(), id) };
        if removed == 0 && outcome.is_ok() {
            outcome = Err(failure("UnregisterHotKey"));
        }
    }
    outcome
}

// Error de un atajo que Windows no dejó registrar
fn refusal(hotkey: &Hotkey) -> PlatformError {
    let error = io::Error::last_os_error();
    let detail = format!("RegisterHotKey {:?}: {error}", action_of(hotkey.id));
    let in_use = i32::try_from(ERROR_HOTKEY_ALREADY_REGISTERED).ok();
    if error.raw_os_error() == in_use {
        PlatformError::Unavailable(detail)
    } else {
        PlatformError::Io(detail)
    }
}
