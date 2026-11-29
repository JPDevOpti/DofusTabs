//! Ventanas que reporta el sistema y reglas para reconocer las del juego.
use crate::window_title::parse_title;

const GAME_CLASS_PREFIX: &str = "dofus";
const OWN_CLASS_PREFIX: &str = "dofustabs";
const NOISE_TITLES: [&str; 3] = ["MSCTFIME UI", "Default IME", "Release"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameWindow {
    pub id: String,
    pub pid: u32,
    pub class: String,
    pub title: String,
}

// Clase de ventana de un cliente del juego
pub fn is_game_class(class: &str) -> bool {
    let class = class.trim().to_lowercase();
    class.starts_with(GAME_CLASS_PREFIX) && !class.starts_with(OWN_CLASS_PREFIX)
}

// Título de una ventana auxiliar
pub fn is_noise_title(title: &str) -> bool {
    let title = title.trim();
    title.is_empty()
        || NOISE_TITLES
            .iter()
            .any(|noise| noise.eq_ignore_ascii_case(title))
}

// Una ventana del juego por proceso
pub fn pick_game_windows(windows: &[GameWindow]) -> Vec<GameWindow> {
    let mut picked: Vec<GameWindow> = Vec::new();
    let candidates = windows
        .iter()
        .filter(|window| is_game_class(&window.class) && !is_noise_title(&window.title));
    for window in candidates {
        match picked.iter_mut().find(|other| other.pid == window.pid) {
            Some(other) if is_better(window, other) => *other = window.clone(),
            Some(_) => {}
            None => picked.push(window.clone()),
        }
    }
    picked
}

// Ventanas cuya clase empieza por un prefijo
pub fn with_class_prefix(windows: &[GameWindow], prefix: &str) -> Vec<GameWindow> {
    let prefix = prefix.trim().to_lowercase();
    let matches = |window: &&GameWindow| window.class.trim().to_lowercase().starts_with(&prefix);
    windows.iter().filter(matches).cloned().collect()
}

// Preferencia entre dos ventanas del mismo proceso
fn is_better(window: &GameWindow, other: &GameWindow) -> bool {
    let detail = |window: &GameWindow| {
        let title = parse_title(&window.title);
        usize::from(title.name.is_some()) + usize::from(title.class.is_some())
    };
    let (ours, theirs) = (detail(window), detail(other));
    ours > theirs || (ours == theirs && window.id < other.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(id: &str, pid: u32, class: &str, title: &str) -> GameWindow {
        GameWindow {
            id: id.to_owned(),
            pid,
            class: class.to_owned(),
            title: title.to_owned(),
        }
    }

    fn ids(windows: &[GameWindow]) -> Vec<&str> {
        windows.iter().map(|window| window.id.as_str()).collect()
    }

    #[test]
    fn recognises_the_window_class_of_a_game_client() {
        for class in ["Dofus.x64", "dofus", " DOFUS-sim ", "Dofus Retro"] {
            assert!(is_game_class(class), "{class}");
        }
        for class in [
            "DofusTabs",
            " dofustabs-settings",
            "Ankama Launcher",
            "kitty",
            "",
        ] {
            assert!(!is_game_class(class), "{class}");
        }
    }

    #[test]
    fn recognises_noise_titles() {
        for title in [
            "MSCTFIME UI",
            "Default IME",
            "Release",
            " release ",
            "",
            "  ",
        ] {
            assert!(is_noise_title(title), "{title}");
        }
        for title in ["Dofus", "Release notes", "Ana - Feca - Dofus"] {
            assert!(!is_noise_title(title), "{title}");
        }
    }

    #[test]
    fn picks_one_game_window_per_process() {
        let picked = pick_game_windows(&[
            window("w1", 10, "Dofus.x64", "Default IME"),
            window("w2", 10, "Dofus.x64", "Dofus"),
            window("w3", 20, "Dofus.x64", "Dofus"),
            window("w4", 30, "kitty", "Dofus"),
            window("w5", 10, "Dofus.x64", "Ana - Feca - Dofus"),
            window("w6", 40, "Dofus.x64", "Release"),
        ]);
        assert_eq!(ids(&picked), ["w5", "w3"]);
    }

    #[test]
    fn picks_the_same_window_whatever_the_order() {
        let first = window("w8", 40, "Dofus.x64", "Dofus");
        let second = window("w9", 40, "Dofus.x64", "Dofus");
        let picked = pick_game_windows(&[second.clone(), first.clone()]);
        assert_eq!(ids(&picked), ["w8"]);
        assert_eq!(ids(&pick_game_windows(&[first, second])), ["w8"]);
    }

    #[test]
    fn keeps_only_the_windows_whose_class_starts_with_a_prefix() {
        let windows = [
            window("w1", 10, "Dofus.x64", "Dofus"),
            window("w2", 20, "dofus-sim", "Ana - Feca - Dofus"),
            window("w3", 30, " Dofus-Sim-probe", "Beto - Sram - Dofus"),
            window("w4", 40, "my-dofus-sim", "Caro - Iop - Dofus"),
        ];
        assert_eq!(ids(&with_class_prefix(&windows, "dofus-sim")), ["w2", "w3"]);
        assert_eq!(
            ids(&with_class_prefix(&windows, " DOFUS-SIM-PROBE ")),
            ["w3"]
        );
        assert_eq!(ids(&with_class_prefix(&windows, "kitty")), [""; 0]);
    }

    #[test]
    fn keeps_every_window_without_a_prefix() {
        let windows = [
            window("w1", 10, "Dofus.x64", "Dofus"),
            window("w2", 20, "dofus-sim", "Ana - Feca - Dofus"),
        ];
        assert_eq!(ids(&with_class_prefix(&windows, "")), ["w1", "w2"]);
        assert_eq!(ids(&with_class_prefix(&windows, "  ")), ["w1", "w2"]);
    }
}
