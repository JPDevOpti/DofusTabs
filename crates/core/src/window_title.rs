//! Lectura del personaje y de la clase desde el título de una ventana del juego.
use crate::game_class::GameClass;

const SEPARATORS: [&str; 4] = ["-", "|", "–", "—"];
const GAME_WORD: &str = "dofus";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowTitle {
    pub name: Option<String>,
    pub class: Option<GameClass>,
}

// Personaje y clase de un título
pub fn parse_title(title: &str) -> WindowTitle {
    let segments = segments(title);
    let mut parts = segments[..game_start(&segments)].iter();
    let name = parts.next().cloned();
    let class = parts.find_map(|part| GameClass::from_text(part));
    WindowTitle { name, class }
}

// Partes del título entre separadores sueltos
fn segments(title: &str) -> Vec<String> {
    let spaced = title.replace('|', " | ");
    let tokens: Vec<&str> = spaced.split_whitespace().collect();
    tokens
        .split(|word| SEPARATORS.contains(word))
        .map(|part| part.join(" "))
        .filter(|part| !part.is_empty())
        .collect()
}

// Posición de la primera parte que describe al juego
fn game_start(segments: &[String]) -> usize {
    segments
        .iter()
        .position(|part| is_version(part) || is_game_with_detail(part))
        .or_else(|| segments.iter().rposition(|part| is_game_word(part)))
        .unwrap_or(segments.len())
}

// Parte que es solo el nombre del juego
fn is_game_word(part: &str) -> bool {
    part.eq_ignore_ascii_case(GAME_WORD)
}

// Parte con el nombre del juego seguido de su edición o versión
fn is_game_with_detail(part: &str) -> bool {
    part.split_once(' ')
        .is_some_and(|(first, _)| is_game_word(first))
}

// Parte que es un número de versión
fn is_version(part: &str) -> bool {
    part.contains(|letter: char| letter.is_ascii_digit())
        && part
            .chars()
            .all(|letter| letter.is_ascii_digit() || letter == '.')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(name: Option<&str>, class: Option<GameClass>) -> WindowTitle {
        WindowTitle {
            name: name.map(str::to_owned),
            class,
        }
    }

    #[test]
    fn reads_name_and_class_separated_by_dashes() {
        assert_eq!(
            parse_title("Nombre - Feca - Dofus"),
            title(Some("Nombre"), Some(GameClass::Feca))
        );
    }

    #[test]
    fn reads_name_and_class_separated_by_pipes() {
        assert_eq!(
            parse_title("Alma | Pandawa | Dofus"),
            title(Some("Alma"), Some(GameClass::Pandawa))
        );
    }

    #[test]
    fn reads_nothing_from_a_bare_game_title() {
        assert_eq!(parse_title("Dofus"), title(None, None));
        assert_eq!(parse_title("   "), title(None, None));
    }

    #[test]
    fn reads_only_the_name_when_there_is_no_class() {
        assert_eq!(
            parse_title("Nombre - Dofus Retro v1.47.5"),
            title(Some("Nombre"), None)
        );
    }

    #[test]
    fn keeps_hyphens_inside_a_name() {
        assert_eq!(
            parse_title("Juan-Perez - Sacrógrito - Dofus"),
            title(Some("Juan-Perez"), Some(GameClass::Sacrogrito))
        );
    }

    #[test]
    fn does_not_read_the_class_from_the_name() {
        assert_eq!(
            parse_title("Iop-Killer - Feca - Dofus"),
            title(Some("Iop-Killer"), Some(GameClass::Feca))
        );
        assert_eq!(parse_title("Feca - Dofus"), title(Some("Feca"), None));
    }

    #[test]
    fn reads_name_and_class_from_a_unity_title() {
        assert_eq!(
            parse_title("Pseudo - Iop - 3.7.14.18 - Release"),
            title(Some("Pseudo"), Some(GameClass::Yopuka))
        );
    }

    #[test]
    fn reads_nothing_before_a_character_is_picked() {
        assert_eq!(parse_title("Dofus 3.7.14.18 - Release"), title(None, None));
        assert_eq!(parse_title("Dofus Retro v1.48.21"), title(None, None));
    }

    #[test]
    fn reads_a_name_that_starts_like_the_game() {
        assert_eq!(
            parse_title("Dofus-killer - Dofus Retro v1.48.21"),
            title(Some("Dofus-killer"), None)
        );
        assert_eq!(
            parse_title("Dofus - Dofus Retro v1.48.21"),
            title(Some("Dofus"), None)
        );
        assert_eq!(
            parse_title("Dofus - Iop - 3.7.14.18 - Release"),
            title(Some("Dofus"), Some(GameClass::Yopuka))
        );
    }
}
