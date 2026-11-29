//! Juego al que pertenece una ventana y clases que existen en él.
use crate::game_class::GameClass;
use crate::game_window::GameWindow;

const RETRO_WORD: &str = "retro";
const RETRO_TITLE: &str = "dofus retro";
const RETRO_CLASSES: [GameClass; 12] = [
    GameClass::Aniripsa,
    GameClass::Anutrof,
    GameClass::Feca,
    GameClass::Ocra,
    GameClass::Osamodas,
    GameClass::Pandawa,
    GameClass::Sacrogrito,
    GameClass::Sadida,
    GameClass::Sram,
    GameClass::Xelor,
    GameClass::Yopuka,
    GameClass::Zurcar,
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Game {
    #[default]
    Dofus3,
    Retro,
}

impl Game {
    // Juego de una ventana
    pub fn of(window: &GameWindow) -> Game {
        let class = window.class.to_lowercase();
        let title = window.title.to_lowercase();
        if class.contains(RETRO_WORD) || title.contains(RETRO_TITLE) {
            Game::Retro
        } else {
            Game::Dofus3
        }
    }

    // Nombre del juego para la interfaz
    pub fn key(self) -> &'static str {
        match self {
            Game::Dofus3 => "dofus3",
            Game::Retro => "retro",
        }
    }

    // Clases que se pueden jugar
    pub fn classes(self) -> &'static [GameClass] {
        match self {
            Game::Dofus3 => &GameClass::ALL,
            Game::Retro => &RETRO_CLASSES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(class: &str, title: &str) -> Game {
        Game::of(&GameWindow {
            id: "w1".to_owned(),
            pid: 1,
            class: class.to_owned(),
            title: title.to_owned(),
        })
    }

    #[test]
    fn recognises_retro_by_its_class_or_its_title() {
        for (class, title) in [
            ("Dofus Retro.exe", "Ana - Dofus Retro v1.48.21"),
            ("Dofus Retro.exe", ""),
            ("dofus-retro", "Dofus Retro"),
            ("dofus", "Ana - Dofus Retro v1.48.21"),
            ("dofus", "Dofus Retro v1.48.21"),
        ] {
            assert_eq!(game(class, title), Game::Retro, "{class} / {title}");
        }
    }

    #[test]
    fn takes_any_other_client_as_dofus_3() {
        for (class, title) in [
            ("Dofus.exe", "Ana - Iop - 3.7.14.18 - Release"),
            ("Dofus.exe", "Dofus 3.7.14.18 - Release"),
            ("Dofus.x64", "Dofus"),
            ("Dofus.exe", "Retro - Iop - 3.7.14.18 - Release"),
            ("Dofus.exe", "Dofus-Retro - Iop - 3.7.14.18 - Release"),
        ] {
            assert_eq!(game(class, title), Game::Dofus3, "{class} / {title}");
        }
    }

    #[test]
    fn retro_has_its_twelve_classes() {
        let classes = Game::Retro.classes();
        assert_eq!(classes.len(), 12);
        for class in [GameClass::Feca, GameClass::Yopuka, GameClass::Pandawa] {
            assert!(classes.contains(&class), "{class:?}");
        }
        for class in [GameClass::Steamer, GameClass::Zobal, GameClass::Forjalanza] {
            assert!(!classes.contains(&class), "{class:?}");
        }
        assert_eq!(Game::Dofus3.classes(), GameClass::ALL);
    }

    #[test]
    fn names_each_game_for_the_interface() {
        assert_eq!(Game::Dofus3.key(), "dofus3");
        assert_eq!(Game::Retro.key(), "retro");
    }
}
