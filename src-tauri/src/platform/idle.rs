//! Sistema de ventanas sin efecto, para cuando la plataforma no tiene adaptador.
use dofustabs_core::{GameWindow, GlobalShortcuts, PlatformError, Rect, Shortcut, WindowSystem};

use super::{Desktop, Sink};

pub(crate) struct IdleDesktop;

impl WindowSystem for IdleDesktop {
    fn game_windows(&self) -> Result<Vec<GameWindow>, PlatformError> {
        Ok(Vec::new())
    }

    fn main_window_rect(&self) -> Result<Option<Rect>, PlatformError> {
        Ok(None)
    }

    fn dock(&self, _window_id: &str, _area: Rect) -> Result<(), PlatformError> {
        Ok(())
    }

    fn hide(&self, _window_id: &str) -> Result<(), PlatformError> {
        Ok(())
    }

    fn release(&self, _window_id: &str) -> Result<(), PlatformError> {
        Ok(())
    }

    fn release_all(&self) -> Result<(), PlatformError> {
        Ok(())
    }
}

impl GlobalShortcuts for IdleDesktop {
    fn register(&self, _shortcuts: &[Shortcut]) -> Result<(), PlatformError> {
        Ok(())
    }

    fn unregister(&self) -> Result<(), PlatformError> {
        Ok(())
    }
}

impl Desktop for IdleDesktop {
    fn place(&self, _window_id: &str, _area: Rect) -> Result<(), PlatformError> {
        Ok(())
    }

    fn raise(&self, _window_id: &str) -> Result<(), PlatformError> {
        Ok(())
    }

    fn physical_pixels(&self) -> bool {
        false
    }

    fn listen(&self, _sink: Sink) {}

    fn stop_listening(&self) {}
}
