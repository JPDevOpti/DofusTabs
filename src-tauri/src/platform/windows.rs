//! Plataforma Windows: une el adaptador de Windows, sus atajos y la vigilancia de las ventanas del juego.
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};

use dofustabs_core::{GameWindow, GlobalShortcuts, PlatformError, Rect, Shortcut, WindowSystem};
use dofustabs_platform_windows::{WatchStopper, WindowsDesktop, WindowsOptions};

use super::{Desktop, Signal, Sink};

const WATCH_THREAD: &str = "dofustabs-watch";

type SinkSlot = Arc<Mutex<Option<Sink>>>;

pub(crate) struct WindowsPlatform {
    desktop: Arc<WindowsDesktop>,
    sink: SinkSlot,
    watching: Mutex<Option<(WatchStopper, JoinHandle<()>)>>,
}

impl WindowsPlatform {
    pub(crate) fn connect(main_title: &str) -> Result<Self, PlatformError> {
        let options = WindowsOptions {
            app_pid: std::process::id(),
            main_title: main_title.to_owned(),
        };
        let sink = SinkSlot::default();
        let actions = Arc::clone(&sink);
        let desktop = WindowsDesktop::start(options, move |action| {
            let sink = lock(&actions).clone();
            if let Some(sink) = sink {
                sink(Signal::Action(action));
            }
        })?;
        Ok(Self {
            desktop: Arc::new(desktop),
            sink,
            watching: Mutex::new(None),
        })
    }

    // Hilo que vigila las ventanas del juego
    fn watch_windows(&self, sink: Sink) -> Result<(WatchStopper, JoinHandle<()>), PlatformError> {
        let stopper = WatchStopper::new();
        let (desktop, remote) = (Arc::clone(&self.desktop), stopper.clone());
        let thread = thread::Builder::new()
            .name(WATCH_THREAD.to_owned())
            .spawn(move || {
                let watched = desktop.watch(&remote, |event| sink(Signal::Event(event)));
                if let Err(error) = watched {
                    eprintln!("dofustabs: {error}");
                }
            })
            .map_err(|error| PlatformError::Unavailable(format!("{WATCH_THREAD}: {error}")))?;
        Ok((stopper, thread))
    }
}

impl Drop for WindowsPlatform {
    fn drop(&mut self) {
        self.stop_listening();
    }
}

impl WindowSystem for WindowsPlatform {
    fn game_windows(&self) -> Result<Vec<GameWindow>, PlatformError> {
        self.desktop.game_windows()
    }

    fn main_window_rect(&self) -> Result<Option<Rect>, PlatformError> {
        self.desktop.main_window_rect()
    }

    fn dock(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.desktop.dock(window_id, area)
    }

    fn hide(&self, window_id: &str) -> Result<(), PlatformError> {
        self.desktop.hide(window_id)
    }

    fn release(&self, window_id: &str) -> Result<(), PlatformError> {
        self.desktop.release(window_id)
    }

    fn release_all(&self) -> Result<(), PlatformError> {
        self.desktop.release_all()
    }
}

impl GlobalShortcuts for WindowsPlatform {
    fn register(&self, shortcuts: &[Shortcut]) -> Result<(), PlatformError> {
        self.desktop.register(shortcuts)
    }

    fn unregister(&self) -> Result<(), PlatformError> {
        self.desktop.unregister()
    }
}

impl Desktop for WindowsPlatform {
    fn place(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.desktop.place(window_id, area)
    }

    fn raise(&self, window_id: &str) -> Result<(), PlatformError> {
        self.desktop.raise(window_id)
    }

    fn physical_pixels(&self) -> bool {
        true
    }

    fn listen(&self, sink: Sink) {
        let mut watching = lock(&self.watching);
        if watching.is_some() {
            return;
        }
        *lock(&self.sink) = Some(Arc::clone(&sink));
        match self.watch_windows(sink) {
            Ok(started) => *watching = Some(started),
            Err(error) => eprintln!("dofustabs: {error}"),
        }
    }

    fn stop_listening(&self) {
        let sink = lock(&self.sink).take();
        drop(sink);
        let Some((stopper, thread)) = lock(&self.watching).take() else {
            return;
        };
        stopper.stop();
        let _ = thread.join();
    }
}

fn lock<V>(mutex: &Mutex<V>) -> MutexGuard<'_, V> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
