//! Adaptadores de Linux: implementan los contratos del dominio sobre Hyprland.
#![cfg(target_os = "linux")]

mod clients;
mod events;
mod hyprland;
mod keys;
mod lua;
mod socket;

pub use hyprland::{Hyprland, HyprlandOptions, ShortcutCommands, HIDDEN_WORKSPACE};
pub use lua::shell_quote;
pub use socket::{EventStopper, HyprSocket, Transport};
