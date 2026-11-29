//! Dominio de DofusTabs: reglas y contratos que no dependen de Windows, de Linux ni de Tauri.
mod account;
mod game;
mod game_class;
mod game_window;
mod layout;
mod ports;
mod session;
mod text;
mod window_title;

pub use account::Account;
pub use game::Game;
pub use game_class::GameClass;
pub use game_window::{
    is_game_class, is_noise_title, pick_game_windows, with_class_prefix, GameWindow,
};
pub use layout::Layout;
pub use ports::{
    GlobalShortcuts, KeyChord, PlatformError, PlatformEvent, Rect, Shortcut, ShortcutAction,
    WindowSystem,
};
pub use session::{Change, Session};
pub use window_title::{parse_title, WindowTitle};
