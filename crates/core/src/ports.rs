//! Contratos del sistema de ventanas y de los atajos globales que implementa cada plataforma.
use std::fmt;

use crate::game_window::GameWindow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Rect {
    pub fn is_empty(&self) -> bool {
        self.width <= 0 || self.height <= 0
    }

    // Rectángulo relativo llevado a las coordenadas de su contenedor
    pub fn placed_in(self, parent: Rect) -> Rect {
        Rect {
            x: parent.x + self.x,
            y: parent.y + self.y,
            ..self
        }
    }

    // Rectángulo en los píxeles de una pantalla con ese factor de escala
    pub fn scaled(self, factor: f64) -> Rect {
        let edge = |value: f64| (value * factor).round() as i32;
        let (left, top) = (f64::from(self.x), f64::from(self.y));
        let (x, y) = (edge(left), edge(top));
        Rect {
            x,
            y,
            width: edge(left + f64::from(self.width)).saturating_sub(x),
            height: edge(top + f64::from(self.height)).saturating_sub(y),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShortcutAction {
    Previous,
    Next,
    Primary,
}

impl ShortcutAction {
    pub const ALL: [ShortcutAction; 3] = [Self::Previous, Self::Next, Self::Primary];

    pub fn name(self) -> &'static str {
        match self {
            Self::Previous => "previous",
            Self::Next => "next",
            Self::Primary => "primary",
        }
    }

    pub fn from_name(name: &str) -> Option<ShortcutAction> {
        Self::ALL.into_iter().find(|action| action.name() == name)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyChord {
    pub key: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shortcut {
    pub action: ShortcutAction,
    pub chord: KeyChord,
}

impl Shortcut {
    // Atajos por defecto
    pub fn defaults() -> Vec<Shortcut> {
        let shortcut = |action, key: &str| Shortcut {
            action,
            chord: KeyChord {
                key: key.to_owned(),
                ..KeyChord::default()
            },
        };
        vec![
            shortcut(ShortcutAction::Previous, "F1"),
            shortcut(ShortcutAction::Next, "F2"),
            shortcut(ShortcutAction::Primary, "F3"),
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformEvent {
    WindowsChanged,
    MainWindowMoved,
    EnvironmentReset,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlatformError {
    Unavailable(String),
    Io(String),
    Protocol(String),
    WindowNotFound(String),
    InvalidInput(String),
}

impl fmt::Display for PlatformError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unavailable(detail) => write!(formatter, "sistema no disponible: {detail}"),
            Self::Io(detail) => write!(formatter, "fallo de comunicación: {detail}"),
            Self::Protocol(detail) => write!(formatter, "respuesta inesperada: {detail}"),
            Self::WindowNotFound(id) => write!(formatter, "ventana no encontrada: {id}"),
            Self::InvalidInput(detail) => write!(formatter, "dato no válido: {detail}"),
        }
    }
}

impl std::error::Error for PlatformError {}

pub trait WindowSystem {
    fn game_windows(&self) -> Result<Vec<GameWindow>, PlatformError>;

    fn main_window_rect(&self) -> Result<Option<Rect>, PlatformError>;

    // Ventana sobre el área, al frente y con el foco
    fn dock(&self, window_id: &str, area: Rect) -> Result<(), PlatformError>;

    fn hide(&self, window_id: &str) -> Result<(), PlatformError>;

    // Ventana devuelta como estaba
    fn release(&self, window_id: &str) -> Result<(), PlatformError>;

    fn release_all(&self) -> Result<(), PlatformError>;
}

pub trait GlobalShortcuts {
    // Reemplazo de los atajos registrados
    fn register(&self, shortcuts: &[Shortcut]) -> Result<(), PlatformError>;

    fn unregister(&self) -> Result<(), PlatformError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rect_without_area_is_empty() {
        let rect = |width, height| Rect {
            x: 10,
            y: -20,
            width,
            height,
        };
        assert!(rect(0, 100).is_empty());
        assert!(rect(100, -1).is_empty());
        assert!(!rect(1, 1).is_empty());
    }

    #[test]
    fn lists_the_three_shortcut_actions() {
        assert_eq!(
            ShortcutAction::ALL,
            [
                ShortcutAction::Previous,
                ShortcutAction::Next,
                ShortcutAction::Primary
            ]
        );
    }

    #[test]
    fn places_a_relative_rect_inside_its_parent() {
        let parent = Rect {
            x: 1920,
            y: -40,
            width: 1280,
            height: 800,
        };
        let area = Rect {
            x: 84,
            y: 36,
            width: 1196,
            height: 764,
        };
        let placed = Rect {
            x: 2004,
            y: -4,
            width: 1196,
            height: 764,
        };
        assert_eq!(area.placed_in(parent), placed);
    }

    #[test]
    fn a_scale_factor_of_one_leaves_the_rect_unchanged() {
        let area = Rect {
            x: 80,
            y: 32,
            width: 1200,
            height: 768,
        };
        assert_eq!(area.scaled(1.0), area);
    }

    #[test]
    fn scales_the_position_and_the_size_by_the_factor() {
        let area = Rect {
            x: 80,
            y: 32,
            width: 1200,
            height: 768,
        };
        let scaled = Rect {
            x: 120,
            y: 48,
            width: 1800,
            height: 1152,
        };
        assert_eq!(area.scaled(1.5), scaled);
    }

    #[test]
    fn rounds_each_scaled_edge_to_the_nearest_pixel() {
        let area = Rect {
            x: 1,
            y: 2,
            width: 1,
            height: 3,
        };
        let scaled = Rect {
            x: 1,
            y: 3,
            width: 2,
            height: 3,
        };
        assert_eq!(area.scaled(1.25), scaled);
    }

    #[test]
    fn names_each_shortcut_action() {
        for (name, action) in [
            ("previous", ShortcutAction::Previous),
            ("next", ShortcutAction::Next),
            ("primary", ShortcutAction::Primary),
        ] {
            assert_eq!(action.name(), name);
            assert_eq!(ShortcutAction::from_name(name), Some(action));
        }
        for name in ["", "Next", "next ", "pause"] {
            assert_eq!(ShortcutAction::from_name(name), None, "{name:?}");
        }
    }

    #[test]
    fn default_shortcuts_are_f1_f2_and_f3_without_modifiers() {
        let shortcut = |action, key: &str| Shortcut {
            action,
            chord: KeyChord {
                key: key.to_owned(),
                ..KeyChord::default()
            },
        };
        assert_eq!(
            Shortcut::defaults(),
            [
                shortcut(ShortcutAction::Previous, "F1"),
                shortcut(ShortcutAction::Next, "F2"),
                shortcut(ShortcutAction::Primary, "F3"),
            ]
        );
    }
}
