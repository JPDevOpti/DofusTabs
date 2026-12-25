//! Adaptadores de Windows: implementan los contratos del dominio con la API del sistema.
#![cfg_attr(not(windows), allow(dead_code))]

mod handle;
mod image;
mod keys;
mod styles;
mod watch;

#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod hotkeys;
#[cfg(windows)]
mod taskbar;
#[cfg(windows)]
mod win32;

#[cfg(windows)]
pub use desktop::{WindowsDesktop, WindowsOptions};
#[cfg(windows)]
pub use watch::WatchStopper;
