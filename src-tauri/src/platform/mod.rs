//! Sistema de ventanas de Windows detrás de los contratos del dominio.
use std::sync::Arc;

use dofustabs_core::{
    GlobalShortcuts, PlatformError, PlatformEvent, Rect, ShortcutAction, WindowSystem,
};

mod idle;
mod windows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Signal {
    Event(PlatformEvent),
    Action(ShortcutAction),
}

pub(crate) type Sink = Arc<dyn Fn(Signal) + Send + Sync>;

pub(crate) trait Desktop: WindowSystem + GlobalShortcuts + Send + Sync {
    // Ventana sobre el área sin darle el foco
    fn place(&self, window_id: &str, area: Rect) -> Result<(), PlatformError>;

    // Ventana encima de la aplicación sin darle el foco
    fn raise(&self, window_id: &str) -> Result<(), PlatformError>;

    // Avisos del sistema hacia la aplicación
    fn listen(&self, sink: Sink);

    fn stop_listening(&self);
}

// Sistema de ventanas en marcha, o uno sin efecto si no arranca
pub(crate) fn connect(main_title: &str) -> Arc<dyn Desktop> {
    match windows::WindowsPlatform::connect(main_title) {
        Ok(desktop) => Arc::new(desktop),
        Err(error) => {
            eprintln!("dofustabs: {error}");
            Arc::new(idle::IdleDesktop)
        }
    }
}
