//! Plataforma Linux: une el adaptador de Hyprland, el socket de los atajos y las señales de cierre.
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use dofustabs_core::{
    GameWindow, GlobalShortcuts, PlatformError, Rect, Shortcut, ShortcutAction, WindowSystem,
};
use dofustabs_platform_linux::{
    shell_quote, EventStopper, Hyprland, HyprlandOptions, ShortcutCommands,
};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::{Handle, Signals};

use super::{Desktop, Signal, Sink};

const SEND_FLAG: &str = "--send";
const RUNTIME_DIR_VARIABLE: &str = "XDG_RUNTIME_DIR";
const SOCKET_PREFIX: &str = "dofustabs.";
const SOCKET_SUFFIX: &str = ".sock";
const SOCKET_TIMEOUT: Duration = Duration::from_secs(1);
const MAX_ACTION_LENGTH: u64 = 32;

pub(crate) struct LinuxDesktop {
    hyprland: Arc<Hyprland>,
    socket_path: PathBuf,
    listening: Mutex<Option<Listening>>,
}

struct Listening {
    signals: Option<(Handle, JoinHandle<()>)>,
    events: Option<(EventStopper, JoinHandle<()>)>,
    actions: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
}

impl LinuxDesktop {
    pub(crate) fn connect(main_title: &str) -> Result<Self, PlatformError> {
        let executable = std::env::current_exe().map_err(io_error)?;
        let socket_path = socket_path(&executable)?;
        let quoted = shell_quote(&executable.to_string_lossy());
        let command = |action: ShortcutAction| format!("{quoted} {SEND_FLAG} {}", action.name());
        let options = HyprlandOptions {
            app_pid: std::process::id(),
            main_title: main_title.to_owned(),
            commands: ShortcutCommands {
                previous: command(ShortcutAction::Previous),
                next: command(ShortcutAction::Next),
                primary: command(ShortcutAction::Primary),
            },
        };
        Ok(Self {
            hyprland: Arc::new(Hyprland::connect(options)?),
            socket_path,
            listening: Mutex::new(None),
        })
    }

    // Hilo que lee los eventos de Hyprland
    fn watch_events(&self, sink: Sink) -> Result<(EventStopper, JoinHandle<()>), PlatformError> {
        let (lines, stopper) = self.hyprland.open_events()?;
        let hyprland = Arc::clone(&self.hyprland);
        let thread = thread::spawn(move || {
            let _ = hyprland.watch(lines, |event| sink(Signal::Event(event)));
        });
        Ok((stopper, thread))
    }

    // Hilo que recibe las acciones de los atajos
    fn watch_actions(
        &self,
        sink: Sink,
    ) -> Result<(Arc<AtomicBool>, JoinHandle<()>), PlatformError> {
        let listener = bind(&self.socket_path)?;
        let running = Arc::new(AtomicBool::new(true));
        let active = Arc::clone(&running);
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if !active.load(Ordering::SeqCst) {
                    break;
                }
                if let Some(action) = stream.ok().and_then(read_action) {
                    sink(Signal::Action(action));
                }
            }
        });
        Ok((running, thread))
    }
}

impl WindowSystem for LinuxDesktop {
    fn game_windows(&self) -> Result<Vec<GameWindow>, PlatformError> {
        self.hyprland.game_windows()
    }

    fn main_window_rect(&self) -> Result<Option<Rect>, PlatformError> {
        self.hyprland.main_window_rect()
    }

    fn dock(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.hyprland.dock(window_id, area)
    }

    fn hide(&self, window_id: &str) -> Result<(), PlatformError> {
        self.hyprland.hide(window_id)
    }

    fn release(&self, window_id: &str) -> Result<(), PlatformError> {
        self.hyprland.release(window_id)
    }

    fn release_all(&self) -> Result<(), PlatformError> {
        self.hyprland.release_all()
    }
}

impl GlobalShortcuts for LinuxDesktop {
    fn register(&self, shortcuts: &[Shortcut]) -> Result<(), PlatformError> {
        self.hyprland.register(shortcuts)
    }

    fn unregister(&self) -> Result<(), PlatformError> {
        self.hyprland.unregister()
    }
}

impl Desktop for LinuxDesktop {
    fn place(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.hyprland.place(window_id, area)
    }

    fn raise(&self, _window_id: &str) -> Result<(), PlatformError> {
        Ok(())
    }

    fn physical_pixels(&self) -> bool {
        false
    }

    fn listen(&self, sink: Sink) {
        let mut listening = lock(&self.listening);
        if listening.is_some() {
            return;
        }
        *listening = Some(Listening {
            signals: started(watch_signals(Arc::clone(&sink))),
            events: started(self.watch_events(Arc::clone(&sink))),
            actions: started(self.watch_actions(sink)),
        });
    }

    fn stop_listening(&self) {
        let Some(listening) = lock(&self.listening).take() else {
            return;
        };
        if let Some((handle, thread)) = listening.signals {
            handle.close();
            let _ = thread.join();
        }
        if let Some((stopper, thread)) = listening.events {
            stopper.stop();
            let _ = thread.join();
        }
        if let Some((running, thread)) = listening.actions {
            running.store(false, Ordering::SeqCst);
            if UnixStream::connect(&self.socket_path).is_ok() {
                let _ = thread.join();
            }
            let _ = std::fs::remove_file(&self.socket_path);
        }
    }
}

// Hilo que pide el cierre al recibir una señal
fn watch_signals(sink: Sink) -> Result<(Handle, JoinHandle<()>), PlatformError> {
    let mut signals = Signals::new([SIGHUP, SIGINT, SIGTERM]).map_err(io_error)?;
    let handle = signals.handle();
    let thread = thread::spawn(move || {
        for _ in signals.forever() {
            sink(Signal::Quit);
        }
    });
    Ok((handle, thread))
}

// Acción de un atajo reenviada a la aplicación en marcha
pub(crate) fn forward_action(arguments: &[String]) -> Option<Result<(), String>> {
    if arguments.first()? != SEND_FLAG {
        return None;
    }
    let name = arguments.get(1).map(String::as_str).unwrap_or_default();
    Some(send_action(name))
}

fn send_action(name: &str) -> Result<(), String> {
    let action =
        ShortcutAction::from_name(name).ok_or_else(|| format!("acción desconocida: {name:?}"))?;
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let path = socket_path(&executable).map_err(|error| error.to_string())?;
    let mut stream = UnixStream::connect(&path)
        .map_err(|error| format!("DofusTabs no está abierto: {error}"))?;
    stream
        .set_write_timeout(Some(SOCKET_TIMEOUT))
        .and_then(|()| stream.write_all(action.name().as_bytes()))
        .map_err(|error| error.to_string())
}

// Acción escrita por un cliente del socket
fn read_action(stream: UnixStream) -> Option<ShortcutAction> {
    stream.set_read_timeout(Some(SOCKET_TIMEOUT)).ok()?;
    let mut name = String::new();
    stream
        .take(MAX_ACTION_LENGTH)
        .read_to_string(&mut name)
        .ok()?;
    ShortcutAction::from_name(name.trim())
}

// Socket propio de cada ejecutable
fn socket_path(executable: &Path) -> Result<PathBuf, PlatformError> {
    let folder = std::env::var_os(RUNTIME_DIR_VARIABLE)
        .filter(|folder| !folder.is_empty())
        .ok_or_else(|| PlatformError::Unavailable(format!("falta {RUNTIME_DIR_VARIABLE}")))?;
    let name = executable
        .file_name()
        .ok_or_else(|| PlatformError::Unavailable("ejecutable sin nombre".to_owned()))?;
    let file = format!("{SOCKET_PREFIX}{}{SOCKET_SUFFIX}", name.to_string_lossy());
    Ok(Path::new(&folder).join(file))
}

// Socket nuevo si ninguna otra instancia lo atiende
fn bind(path: &Path) -> Result<UnixListener, PlatformError> {
    if UnixStream::connect(path).is_ok() {
        let detail = format!("{} ya está en uso", path.display());
        return Err(PlatformError::Unavailable(detail));
    }
    let _ = std::fs::remove_file(path);
    UnixListener::bind(path).map_err(io_error)
}

// Resultado de arrancar un hilo, con su fallo anotado
fn started<T>(outcome: Result<T, PlatformError>) -> Option<T> {
    match outcome {
        Ok(thread) => Some(thread),
        Err(error) => {
            eprintln!("dofustabs: {error}");
            None
        }
    }
}

fn lock<V>(mutex: &Mutex<V>) -> MutexGuard<'_, V> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn io_error(error: std::io::Error) -> PlatformError {
    PlatformError::Io(error.to_string())
}
