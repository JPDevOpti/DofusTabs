//! Traducción de una combinación de teclas al texto que entiende Hyprland.
use dofustabs_core::KeyChord;

const SEPARATOR: &str = " + ";
const NAMED_KEYS: [(&str, &str); 11] = [
    ("Space", "space"),
    ("Enter", "Return"),
    ("NumpadEnter", "KP_Enter"),
    ("Backspace", "BackSpace"),
    ("PageUp", "Prior"),
    ("PageDown", "Next"),
    ("ArrowUp", "Up"),
    ("ArrowDown", "Down"),
    ("ArrowLeft", "Left"),
    ("ArrowRight", "Right"),
    ("Escape", "Escape"),
];

// Combinación en la sintaxis de Hyprland
pub(crate) fn hyprland_key(chord: &KeyChord) -> Option<String> {
    let key = key_name(chord.key.trim())?;
    let modifiers = [
        (chord.meta, "SUPER"),
        (chord.ctrl, "CTRL"),
        (chord.alt, "ALT"),
        (chord.shift, "SHIFT"),
    ];
    let mut parts: Vec<&str> = modifiers
        .iter()
        .filter(|(held, _)| *held)
        .map(|(_, name)| *name)
        .collect();
    parts.push(&key);
    Some(parts.join(SEPARATOR))
}

// Nombre de tecla de Hyprland para un código de la interfaz
fn key_name(code: &str) -> Option<String> {
    let plain = !code.is_empty()
        && code
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
    if !plain {
        return None;
    }
    if let Some((_, name)) = NAMED_KEYS.iter().find(|(named, _)| *named == code) {
        return Some((*name).to_owned());
    }
    let single = |prefix: &str| {
        code.strip_prefix(prefix)
            .filter(|rest| rest.len() == 1)
            .map(str::to_owned)
    };
    let name = single("Key")
        .or_else(|| single("Digit"))
        .or_else(|| single("Numpad").map(|digit| format!("KP_{digit}")))
        .unwrap_or_else(|| code.to_owned());
    Some(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chord(key: &str) -> KeyChord {
        KeyChord {
            key: key.to_owned(),
            ..KeyChord::default()
        }
    }

    #[test]
    fn writes_a_single_key() {
        assert_eq!(hyprland_key(&chord("F1")).as_deref(), Some("F1"));
    }

    #[test]
    fn writes_the_modifiers_before_the_key() {
        let all = KeyChord {
            key: "F12".to_owned(),
            ctrl: true,
            alt: true,
            shift: false,
            meta: true,
        };
        assert_eq!(
            hyprland_key(&all).as_deref(),
            Some("SUPER + CTRL + ALT + F12")
        );
        let shifted = KeyChord {
            shift: true,
            ..chord("Tab")
        };
        assert_eq!(hyprland_key(&shifted).as_deref(), Some("SHIFT + Tab"));
    }

    #[test]
    fn translates_the_key_names_of_the_interface() {
        for (code, key) in [
            ("KeyA", "A"),
            ("Digit7", "7"),
            ("Numpad3", "KP_3"),
            ("NumpadEnter", "KP_Enter"),
            ("Enter", "Return"),
            ("Space", "space"),
            ("PageUp", "Prior"),
            ("PageDown", "Next"),
            ("ArrowLeft", "Left"),
            ("Backspace", "BackSpace"),
            ("Home", "Home"),
        ] {
            assert_eq!(hyprland_key(&chord(code)).as_deref(), Some(key), "{code}");
        }
    }

    #[test]
    fn rejects_a_key_that_is_not_a_plain_name() {
        for key in ["", "  ", "F1\")", "F1 + F2", "a;b"] {
            assert_eq!(hyprland_key(&chord(key)), None, "{key}");
        }
    }
}
