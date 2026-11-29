//! Control de las cuentas: mantiene la sesión, acopla las ventanas del juego y registra los atajos.
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use dofustabs_core::{
    pick_game_windows, with_class_prefix, Layout, PlatformError, PlatformEvent, Rect, Session,
    Shortcut, ShortcutAction,
};

use crate::platform::{Desktop, Signal};
use crate::view::AccountsState;

const POLL_INTERVAL: Duration = Duration::from_millis(250);
const CLASS_PREFIX_VARIABLE: &str = "DOFUSTABS_CLASS_PREFIX";
const NO_SHORTCUTS_VARIABLE: &str = "DOFUSTABS_NO_SHORTCUTS";
const ENABLED: &str = "1";

pub(crate) enum Message {
    Event(PlatformEvent),
    Action(ShortcutAction),
    Select(String),
    Move(String, usize),
    Area(Rect),
    Scale(f64),
    Follow,
    Raise,
    Stop,
}

// Interruptores de desarrollo
struct Switches {
    class_prefix: Option<String>,
    no_shortcuts: bool,
}

impl Switches {
    fn from_env() -> Self {
        let value = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        Self {
            class_prefix: value(CLASS_PREFIX_VARIABLE),
            no_shortcuts: value(NO_SHORTCUTS_VARIABLE).as_deref() == Some(ENABLED),
        }
    }
}

pub(crate) struct Controller {
    sender: Sender<Message>,
    state: Arc<Mutex<AccountsState>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Controller {
    // Arranque del hilo que atiende a la interfaz y al sistema
    pub(crate) fn start(
        desktop: Arc<dyn Desktop>,
        notify: impl Fn(&AccountsState) + Send + 'static,
        quit: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let (sender, messages) = mpsc::channel();
        let state = Arc::new(Mutex::new(AccountsState::default()));
        let signals = sender.clone();
        desktop.listen(Arc::new(move |signal| {
            let message = match signal {
                Signal::Event(event) => Message::Event(event),
                Signal::Action(action) => Message::Action(action),
                Signal::Quit => return quit(),
            };
            let _ = signals.send(message);
        }));
        let worker = Worker {
            desktop,
            notify: Box::new(notify),
            state: Arc::clone(&state),
            switches: Switches::from_env(),
            session: Session::new(),
            area: None,
            scale: 1.0,
            layout: None,
            shortcuts_on: false,
            last_error: None,
        };
        Self {
            sender,
            state,
            worker: Mutex::new(Some(thread::spawn(move || worker.run(&messages)))),
        }
    }

    pub(crate) fn send(&self, message: Message) {
        let _ = self.sender.send(message);
    }

    pub(crate) fn accounts(&self) -> AccountsState {
        lock(&self.state).clone()
    }

    // Parada del hilo con las ventanas devueltas
    pub(crate) fn shutdown(&self) {
        if let Some(worker) = lock(&self.worker).take() {
            self.send(Message::Stop);
            let _ = worker.join();
        }
    }
}

struct Worker {
    desktop: Arc<dyn Desktop>,
    notify: Box<dyn Fn(&AccountsState) + Send>,
    state: Arc<Mutex<AccountsState>>,
    switches: Switches,
    session: Session,
    area: Option<Rect>,
    scale: f64,
    layout: Option<Layout>,
    shortcuts_on: bool,
    last_error: Option<String>,
}

impl Worker {
    fn run(mut self, messages: &Receiver<Message>) {
        self.sync();
        loop {
            match messages.recv_timeout(POLL_INTERVAL) {
                Ok(Message::Stop) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(message) => self.handle(message),
                Err(RecvTimeoutError::Timeout) => self.arrange(false, false),
            }
        }
        self.close();
    }

    fn handle(&mut self, message: Message) {
        match message {
            Message::Event(PlatformEvent::WindowsChanged) => self.sync(),
            Message::Event(PlatformEvent::MainWindowMoved) => self.arrange(true, false),
            Message::Event(PlatformEvent::EnvironmentReset) => {
                self.shortcuts_on = false;
                self.update_shortcuts();
                self.arrange(true, false);
            }
            Message::Action(action) => {
                let change = match action {
                    ShortcutAction::Previous => self.session.select_previous(),
                    ShortcutAction::Next => self.session.select_next(),
                    ShortcutAction::Primary => self.session.select_primary(),
                };
                if change.changed {
                    self.publish();
                }
                self.arrange(true, true);
            }
            Message::Select(id) => {
                self.session.select(&id);
                self.publish();
                self.arrange(true, true);
            }
            Message::Move(id, to) => {
                self.session.move_account(&id, to);
                self.publish();
            }
            Message::Area(area) => {
                self.area = Some(area);
                self.arrange(false, false);
            }
            Message::Scale(scale) => {
                self.scale = scale;
                self.arrange(false, false);
            }
            Message::Follow => self.arrange(false, false),
            Message::Raise => self.raise(),
            Message::Stop => {}
        }
    }

    // Sesión al día con las ventanas del juego abiertas
    fn sync(&mut self) {
        match self.desktop.game_windows() {
            Ok(windows) => {
                let windows = match &self.switches.class_prefix {
                    Some(prefix) => with_class_prefix(&windows, prefix),
                    None => windows,
                };
                if self.session.sync(&pick_game_windows(&windows)).changed {
                    self.publish();
                }
                self.update_shortcuts();
                self.arrange(false, false);
            }
            Err(error) => self.report(&error),
        }
    }

    // Ventana activa sobre el área y las demás ocultas
    fn arrange(&mut self, force: bool, focus: bool) {
        if self.session.accounts().is_empty() {
            self.layout = None;
            return;
        }
        let main = match self.desktop.main_window_rect() {
            Ok(main) => main,
            Err(error) => return self.report(&error),
        };
        let Some(layout) = Layout::of(&self.session, main, self.game_area()) else {
            return;
        };
        if !force && self.layout.as_ref() == Some(&layout) {
            return;
        }
        let desktop = Arc::clone(&self.desktop);
        let docked = layout.docked.iter().map(|id| {
            if focus {
                desktop.dock(id, layout.area)
            } else {
                desktop.place(id, layout.area)
            }
        });
        let hidden = layout.hidden.iter().map(|id| desktop.hide(id));
        let failures: Vec<PlatformError> = docked.chain(hidden).filter_map(Result::err).collect();
        for error in &failures {
            self.report(error);
        }
        self.layout = failures.is_empty().then_some(layout);
    }

    // Área de juego en los píxeles de la ventana principal
    fn game_area(&self) -> Option<Rect> {
        let scale = if self.desktop.physical_pixels() {
            self.scale
        } else {
            1.0
        };
        self.area.map(|area| area.scaled(scale))
    }

    // Ventana acoplada encima de la aplicación sin darle el foco
    fn raise(&mut self) {
        let docked = self
            .layout
            .as_ref()
            .and_then(|layout| layout.docked.clone());
        if let Some(Err(error)) = docked.map(|id| self.desktop.raise(&id)) {
            self.report(&error);
        }
    }

    // Atajos registrados solo mientras hay cuentas
    fn update_shortcuts(&mut self) {
        let wanted = !self.session.accounts().is_empty();
        if self.switches.no_shortcuts || wanted == self.shortcuts_on {
            return;
        }
        let outcome = if wanted {
            self.desktop.register(&Shortcut::defaults())
        } else {
            self.desktop.unregister()
        };
        match outcome {
            Ok(()) => self.shortcuts_on = wanted,
            Err(error) => self.report(&error),
        }
    }

    // Estado nuevo guardado y avisado a la interfaz
    fn publish(&self) {
        let state = AccountsState::of(&self.session);
        *lock(&self.state) = state.clone();
        (self.notify)(&state);
    }

    // Ventanas devueltas, atajos quitados y escucha detenida
    fn close(&mut self) {
        if let Err(error) = self.desktop.release_all() {
            self.report(&error);
        }
        if !self.switches.no_shortcuts {
            if let Err(error) = self.desktop.unregister() {
                self.report(&error);
            }
        }
        self.desktop.stop_listening();
    }

    // Fallo anotado una vez mientras se repite
    fn report(&mut self, error: &PlatformError) {
        let message = error.to_string();
        if self.last_error.as_ref() != Some(&message) {
            eprintln!("dofustabs: {message}");
            self.last_error = Some(message);
        }
    }
}

fn lock<V>(mutex: &Mutex<V>) -> MutexGuard<'_, V> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
