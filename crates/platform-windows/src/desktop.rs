//! Adaptador de Windows: acopla, oculta y devuelve las ventanas del juego y registra los atajos.
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use dofustabs_core::{
    pick_game_windows, GameWindow, GlobalShortcuts, PlatformError, PlatformEvent, Rect, Shortcut,
    ShortcutAction, WindowSystem,
};

use crate::hotkeys::Hotkeys;
use crate::image::class_of_image;
use crate::keys::hotkeys_of;
use crate::styles::{
    docked_ex_style, docked_style, is_topmost, original_style, restored_ex_style, restored_style,
};
use crate::watch::{self, WatchStopper};
use crate::win32::{self, Placement, Window};

const POLL_INTERVAL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowsOptions {
    pub app_pid: u32,
    pub main_title: String,
}

#[derive(Clone, Copy)]
struct Original {
    pid: u32,
    style: u32,
    ex_style: u32,
    placement: Placement,
    hidden: bool,
}

pub struct WindowsDesktop {
    options: WindowsOptions,
    originals: Mutex<HashMap<Window, Original>>,
    hotkeys: Hotkeys,
}

// Adaptador compartible entre hilos
const _: fn() = || {
    fn shared<T: Send + Sync>() {}
    shared::<WindowsDesktop>();
};

impl WindowsDesktop {
    // Adaptador con su hilo de atajos en marcha
    pub fn start(
        options: WindowsOptions,
        on_shortcut: impl Fn(ShortcutAction) + Send + 'static,
    ) -> Result<Self, PlatformError> {
        Ok(Self {
            options,
            originals: Mutex::new(HashMap::new()),
            hotkeys: Hotkeys::start(on_shortcut)?,
        })
    }

    // Ventana sobre el área sin darle el foco
    pub fn place(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.put_over(window_id, area, false)
    }

    // Ventana encima de las demás sin darle el foco
    pub fn raise(&self, window_id: &str) -> Result<(), PlatformError> {
        let (window, _) = self.find(window_id)?;
        if is_topmost(window.ex_style()?) {
            return Ok(());
        }
        window.put_on_top()
    }

    // Vigilancia de las ventanas del juego hasta que piden parar
    pub fn watch(
        &self,
        stopper: &WatchStopper,
        on_event: impl FnMut(PlatformEvent),
    ) -> Result<(), PlatformError> {
        let snapshot = || {
            self.forget_closed();
            self.game_windows()
        };
        watch::poll(stopper, POLL_INTERVAL, snapshot, on_event)
    }

    fn main_window(&self) -> Result<Option<Window>, PlatformError> {
        let is_main = |window: &Window| {
            window.is_visible()
                && window
                    .owner()
                    .is_some_and(|owner| owner.pid == self.options.app_pid)
                && window.title() == self.options.main_title
        };
        Ok(win32::top_level_windows()?.into_iter().find(is_main))
    }

    // Ventana abierta de un identificador, con su proceso
    fn find(&self, window_id: &str) -> Result<(Window, u32), PlatformError> {
        let window = parse_window(window_id)?;
        let owner = window.owner();
        let owner = owner.ok_or_else(|| PlatformError::WindowNotFound(window_id.to_owned()))?;
        Ok((window, owner.pid))
    }

    // Estado de la ventana antes del primer cambio
    fn remember(&self, window: Window, pid: u32) -> Result<(), PlatformError> {
        let mut originals = lock(&self.originals);
        let known = originals
            .get(&window)
            .is_some_and(|original| original.pid == pid);
        if !known {
            let style = window.style()?;
            let original = Original {
                pid,
                style: original_style(style),
                ex_style: window.ex_style()?,
                placement: window.placement()?.as_original(style),
                hidden: false,
            };
            originals.insert(window, original);
        }
        Ok(())
    }

    fn mark_hidden(&self, window: Window, hidden: bool) {
        if let Some(original) = lock(&self.originals).get_mut(&window) {
            original.hidden = hidden;
        }
    }

    // Estado original recordado de una ventana que sigue abierta
    fn original_of(&self, window: Window) -> Option<Original> {
        let pid = window.owner()?.pid;
        lock(&self.originals)
            .get(&window)
            .filter(|original| original.pid == pid)
            .copied()
    }

    fn forget_closed(&self) {
        lock(&self.originals).retain(|window, original| {
            window
                .owner()
                .is_some_and(|owner| owner.pid == original.pid)
        });
    }

    fn put_over(&self, window_id: &str, area: Rect, focus: bool) -> Result<(), PlatformError> {
        if area.is_empty() {
            return Err(PlatformError::InvalidInput(format!("área {area:?}")));
        }
        let (window, pid) = self.find(window_id)?;
        self.remember(window, pid)?;
        strip_frame(window)?;
        if window.is_minimized() || !window.is_visible() {
            window.restore_quietly();
        }
        if window.is_maximized() {
            window.restore_quietly();
        }
        self.mark_hidden(window, false);
        if focus {
            window.dock_over(area)?;
            window.bring_to_front();
            if let Some(main) = self.main_window()? {
                main.put_behind(window)?;
            }
        } else {
            window.place_over(area)?;
        }
        window.leave_taskbar();
        Ok(())
    }
}

impl WindowSystem for WindowsDesktop {
    fn game_windows(&self) -> Result<Vec<GameWindow>, PlatformError> {
        let mut classes: HashMap<u32, Option<String>> = HashMap::new();
        let mut windows = Vec::new();
        for window in win32::top_level_windows()? {
            let hidden = || {
                self.original_of(window)
                    .is_some_and(|original| original.hidden)
            };
            if !window.is_visible() && !hidden() {
                continue;
            }
            let title = window.title();
            let Some(owner) = window.owner().filter(|_| !title.trim().is_empty()) else {
                continue;
            };
            let class = classes.entry(owner.pid).or_insert_with(|| {
                let image = win32::process_image(owner.pid).ok()?;
                class_of_image(&image)
            });
            if let Some(class) = class.clone() {
                windows.push(GameWindow {
                    id: window.id(),
                    pid: owner.pid,
                    class,
                    title,
                });
            }
        }
        Ok(pick_game_windows(&windows))
    }

    fn main_window_rect(&self) -> Result<Option<Rect>, PlatformError> {
        self.main_window()?.map(Window::client_rect).transpose()
    }

    fn dock(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.put_over(window_id, area, true)
    }

    fn hide(&self, window_id: &str) -> Result<(), PlatformError> {
        let (window, pid) = self.find(window_id)?;
        self.remember(window, pid)?;
        if !window.is_minimized() {
            window.minimize_quietly();
        }
        if !window.is_minimized() {
            return Err(PlatformError::Io(format!("ShowWindow {window_id}")));
        }
        self.mark_hidden(window, true);
        window.leave_taskbar();
        Ok(())
    }

    fn release(&self, window_id: &str) -> Result<(), PlatformError> {
        let window = parse_window(window_id)?;
        if let Some(original) = self.original_of(window) {
            restore(window, &original)?;
        }
        lock(&self.originals).remove(&window);
        Ok(())
    }

    fn release_all(&self) -> Result<(), PlatformError> {
        let remembered: Vec<Window> = lock(&self.originals).keys().copied().collect();
        let mut outcome = Ok(());
        for window in remembered {
            let restored = match self.original_of(window) {
                Some(original) => restore(window, &original),
                None => Ok(()),
            };
            match restored {
                Ok(()) => {
                    lock(&self.originals).remove(&window);
                }
                Err(error) => outcome = outcome.and(Err(error)),
            }
        }
        outcome
    }
}

impl GlobalShortcuts for WindowsDesktop {
    fn register(&self, shortcuts: &[Shortcut]) -> Result<(), PlatformError> {
        self.hotkeys.replace(hotkeys_of(shortcuts)?)
    }

    fn unregister(&self) -> Result<(), PlatformError> {
        self.hotkeys.replace(Vec::new())
    }
}

fn lock<V>(mutex: &Mutex<V>) -> MutexGuard<'_, V> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn parse_window(window_id: &str) -> Result<Window, PlatformError> {
    Window::from_id(window_id)
        .ok_or_else(|| PlatformError::InvalidInput(format!("ventana {window_id:?}")))
}

// Ventana sin título ni marco
fn strip_frame(window: Window) -> Result<(), PlatformError> {
    let style = window.style()?;
    let ex_style = window.ex_style()?;
    if docked_style(style) != style {
        window.set_style(docked_style(style))?;
    }
    if docked_ex_style(ex_style) != ex_style {
        window.set_ex_style(docked_ex_style(ex_style))?;
    }
    Ok(())
}

// Ventana con sus estilos y su posición originales
fn restore(window: Window, original: &Original) -> Result<(), PlatformError> {
    window.set_style(restored_style(original.style, window.style()?))?;
    window.set_ex_style(restored_ex_style(original.ex_style, window.ex_style()?))?;
    window.refresh_frame()?;
    window.restore_placement(original.placement)?;
    window.join_taskbar();
    Ok(())
}
