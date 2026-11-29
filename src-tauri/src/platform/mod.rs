//! Sistema de ventanas de cada plataforma detrás de los contratos del dominio.
use std::sync::Arc;

use dofustabs_core::{
    GlobalShortcuts, PlatformError, PlatformEvent, Rect, ShortcutAction, WindowSystem,
};

mod idle;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signal {
    Event(PlatformEvent),
    Action(ShortcutAction),
    Quit,
}

pub(crate) type Sink = Arc<dyn Fn(Signal) + Send + Sync>;

pub(crate) trait Desktop: WindowSystem + GlobalShortcuts + Send + Sync {
    // Ventana sobre el área sin darle el foco
    fn place(&self, window_id: &str, area: Rect) -> Result<(), PlatformError>;

    // Ventana encima de la aplicación sin darle el foco
    fn raise(&self, window_id: &str) -> Result<(), PlatformError>;

    // Rectángulos medidos en píxeles físicos de pantalla
    fn physical_pixels(&self) -> bool;

    // Avisos del sistema hacia la aplicación
    fn listen(&self, sink: Sink);

    fn stop_listening(&self);
}

// Sistema de ventanas de esta plataforma
pub(crate) fn connect(main_title: &str) -> Arc<dyn Desktop> {
    #[cfg(target_os = "linux")]
    match linux::LinuxDesktop::connect(main_title) {
        Ok(desktop) => return Arc::new(desktop),
        Err(error) => eprintln!("dofustabs: {error}"),
    }
    #[cfg(windows)]
    match windows::WindowsPlatform::connect(main_title) {
        Ok(desktop) => return Arc::new(desktop),
        Err(error) => eprintln!("dofustabs: {error}"),
    }
    let _ = main_title;
    Arc::new(idle::IdleDesktop)
}

#[cfg(target_os = "linux")]
pub(crate) use linux::forward_action;

// Acción de un atajo reenviada a la aplicación en marcha
#[cfg(not(target_os = "linux"))]
pub(crate) fn forward_action(_arguments: &[String]) -> Option<Result<(), String>> {
    None
}
