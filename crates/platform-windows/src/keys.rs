//! Traducción de una combinación de teclas a los valores de un atajo global de Windows.
use dofustabs_core::{KeyChord, PlatformError, Shortcut, ShortcutAction};

pub(crate) const MOD_ALT: u32 = 0x0001;
pub(crate) const MOD_CONTROL: u32 = 0x0002;
pub(crate) const MOD_SHIFT: u32 = 0x0004;
pub(crate) const MOD_WIN: u32 = 0x0008;
pub(crate) const MOD_NOREPEAT: u32 = 0x4000;

const VK_A: u32 = 0x41;
const VK_0: u32 = 0x30;
const VK_NUMPAD0: u32 = 0x60;
const VK_F1: u32 = 0x70;
const LAST_FUNCTION_KEY: u32 = 24;
const NAMED_KEYS: [(&str, u32); 26] = [
    ("Backspace", 0x08),
    ("Tab", 0x09),
    ("Enter", 0x0D),
    ("NumpadEnter", 0x0D),
    ("Pause", 0x13),
    ("CapsLock", 0x14),
    ("Escape", 0x1B),
    ("Space", 0x20),
    ("PageUp", 0x21),
    ("PageDown", 0x22),
    ("End", 0x23),
    ("Home", 0x24),
    ("ArrowLeft", 0x25),
    ("ArrowUp", 0x26),
    ("ArrowRight", 0x27),
    ("ArrowDown", 0x28),
    ("PrintScreen", 0x2C),
    ("Insert", 0x2D),
    ("Delete", 0x2E),
    ("NumpadMultiply", 0x6A),
    ("NumpadAdd", 0x6B),
    ("NumpadSubtract", 0x6D),
    ("NumpadDecimal", 0x6E),
    ("NumpadDivide", 0x6F),
    ("NumLock", 0x90),
    ("ScrollLock", 0x91),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Hotkey {
    pub id: i32,
    pub modifiers: u32,
    pub key: u32,
}

// Atajos de Windows para los atajos del dominio
pub(crate) fn hotkeys_of(shortcuts: &[Shortcut]) -> Result<Vec<Hotkey>, PlatformError> {
    let mut hotkeys: Vec<Hotkey> = Vec::new();
    for shortcut in shortcuts {
        let hotkey = virtual_key(&shortcut.chord.key).map(|key| Hotkey {
            id: hotkey_id(shortcut.action),
            modifiers: modifiers_of(&shortcut.chord),
            key,
        });
        let repeated = |hotkey: &Hotkey| {
            hotkeys.iter().any(|other| {
                other.id == hotkey.id
                    || (other.modifiers == hotkey.modifiers && other.key == hotkey.key)
            })
        };
        let hotkey = hotkey.filter(|hotkey| !repeated(hotkey));
        hotkeys.push(hotkey.ok_or_else(|| PlatformError::InvalidInput(format!("{shortcut:?}")))?);
    }
    Ok(hotkeys)
}

// Identificador de Windows del atajo de una acción
pub(crate) fn hotkey_id(action: ShortcutAction) -> i32 {
    match action {
        ShortcutAction::Previous => 1,
        ShortcutAction::Next => 2,
        ShortcutAction::Primary => 3,
    }
}

// Acción del atajo que Windows avisa
pub(crate) fn action_of(id: i32) -> Option<ShortcutAction> {
    ShortcutAction::ALL
        .into_iter()
        .find(|action| hotkey_id(*action) == id)
}

// Modificadores de Windows de una combinación
pub(crate) fn modifiers_of(chord: &KeyChord) -> u32 {
    let modifiers = [
        (chord.ctrl, MOD_CONTROL),
        (chord.alt, MOD_ALT),
        (chord.shift, MOD_SHIFT),
        (chord.meta, MOD_WIN),
    ];
    modifiers
        .iter()
        .filter(|(held, _)| *held)
        .fold(MOD_NOREPEAT, |flags, (_, flag)| flags | flag)
}

// Tecla virtual de Windows para un código de la interfaz
pub(crate) fn virtual_key(code: &str) -> Option<u32> {
    let code = code.trim();
    if let Some((_, key)) = NAMED_KEYS.iter().find(|(named, _)| *named == code) {
        return Some(*key);
    }
    let offset = |prefix: &str, first: u8, last: u8| match code.strip_prefix(prefix)?.as_bytes() {
        [letter] if (first..=last).contains(letter) => Some(u32::from(letter - first)),
        _ => None,
    };
    offset("Key", b'A', b'Z')
        .map(|letter| VK_A + letter)
        .or_else(|| offset("Digit", b'0', b'9').map(|digit| VK_0 + digit))
        .or_else(|| offset("Numpad", b'0', b'9').map(|digit| VK_NUMPAD0 + digit))
        .or_else(|| function_key(code))
}

// Tecla virtual de una tecla de función
fn function_key(code: &str) -> Option<u32> {
    let digits = code.strip_prefix('F')?;
    let plain = !digits.starts_with('0') && digits.bytes().all(|digit| digit.is_ascii_digit());
    let number: u32 = digits.parse().ok().filter(|_| plain)?;
    (1..=LAST_FUNCTION_KEY)
        .contains(&number)
        .then(|| VK_F1 + number - 1)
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

    fn shortcut(action: ShortcutAction, key: &str) -> Shortcut {
        Shortcut {
            action,
            chord: chord(key),
        }
    }

    #[test]
    fn maps_the_function_keys() {
        for (code, key) in [
            ("F1", 0x70),
            ("F2", 0x71),
            ("F3", 0x72),
            ("F12", 0x7B),
            ("F24", 0x87),
        ] {
            assert_eq!(virtual_key(code), Some(key), "{code}");
        }
    }

    #[test]
    fn maps_the_letters() {
        for (code, key) in [("KeyA", 0x41), ("KeyM", 0x4D), ("KeyZ", 0x5A)] {
            assert_eq!(virtual_key(code), Some(key), "{code}");
        }
    }

    #[test]
    fn maps_the_digits_of_the_row_and_of_the_numpad() {
        for (code, key) in [
            ("Digit0", 0x30),
            ("Digit1", 0x31),
            ("Digit9", 0x39),
            ("Numpad0", 0x60),
            ("Numpad1", 0x61),
            ("Numpad9", 0x69),
        ] {
            assert_eq!(virtual_key(code), Some(key), "{code}");
        }
    }

    #[test]
    fn maps_the_named_keys() {
        for (code, key) in [
            ("Home", 0x24),
            ("End", 0x23),
            ("PageUp", 0x21),
            ("PageDown", 0x22),
            ("ArrowLeft", 0x25),
            ("ArrowDown", 0x28),
            ("Insert", 0x2D),
            ("Delete", 0x2E),
            ("Space", 0x20),
            ("Enter", 0x0D),
            ("Tab", 0x09),
            ("Escape", 0x1B),
            ("Pause", 0x13),
            ("NumpadAdd", 0x6B),
            (" F5 ", 0x74),
        ] {
            assert_eq!(virtual_key(code), Some(key), "{code}");
        }
    }

    #[test]
    fn maps_the_rest_of_the_named_keys() {
        for (code, key) in [
            ("Backspace", 0x08),
            ("NumpadEnter", 0x0D),
            ("CapsLock", 0x14),
            ("ArrowUp", 0x26),
            ("ArrowRight", 0x27),
            ("PrintScreen", 0x2C),
            ("NumpadMultiply", 0x6A),
            ("NumpadSubtract", 0x6D),
            ("NumpadDecimal", 0x6E),
            ("NumpadDivide", 0x6F),
            ("NumLock", 0x90),
            ("ScrollLock", 0x91),
        ] {
            assert_eq!(virtual_key(code), Some(key), "{code}");
        }
    }

    #[test]
    fn rejects_an_unknown_key() {
        for code in [
            "",
            "  ",
            "F0",
            "F25",
            "F01",
            "F+1",
            "F1x",
            "f1",
            "a",
            "A",
            "1",
            "Keya",
            "KeyAA",
            "KeyÑ",
            "Digit10",
            "NumpadX",
            "Minus",
            "ControlLeft",
            "MediaPlayPause",
        ] {
            assert_eq!(virtual_key(code), None, "{code}");
        }
    }

    #[test]
    fn maps_the_modifiers() {
        assert_eq!(modifiers_of(&chord("F1")), MOD_NOREPEAT);
        let all = KeyChord {
            key: "F1".to_owned(),
            ctrl: true,
            alt: true,
            shift: true,
            meta: true,
        };
        assert_eq!(
            modifiers_of(&all),
            MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_WIN | MOD_NOREPEAT
        );
        for (chord, modifier) in [
            (
                KeyChord {
                    ctrl: true,
                    ..chord("F1")
                },
                MOD_CONTROL,
            ),
            (
                KeyChord {
                    alt: true,
                    ..chord("F1")
                },
                MOD_ALT,
            ),
            (
                KeyChord {
                    shift: true,
                    ..chord("F1")
                },
                MOD_SHIFT,
            ),
            (
                KeyChord {
                    meta: true,
                    ..chord("F1")
                },
                MOD_WIN,
            ),
        ] {
            assert_eq!(modifiers_of(&chord), modifier | MOD_NOREPEAT, "{chord:?}");
        }
    }

    #[test]
    fn gives_each_action_its_own_identifier() {
        for action in ShortcutAction::ALL {
            assert_eq!(action_of(hotkey_id(action)), Some(action));
        }
        let mut ids = ShortcutAction::ALL.map(hotkey_id).to_vec();
        ids.dedup();
        assert_eq!(ids.len(), ShortcutAction::ALL.len());
        assert_eq!(action_of(0), None);
        assert_eq!(action_of(99), None);
    }

    #[test]
    fn translates_the_default_shortcuts() {
        let hotkeys = hotkeys_of(&[
            shortcut(ShortcutAction::Previous, "F1"),
            shortcut(ShortcutAction::Next, "F2"),
            shortcut(ShortcutAction::Primary, "F3"),
        ]);
        let expected = [
            (ShortcutAction::Previous, 0x70),
            (ShortcutAction::Next, 0x71),
            (ShortcutAction::Primary, 0x72),
        ]
        .map(|(action, key)| Hotkey {
            id: hotkey_id(action),
            modifiers: MOD_NOREPEAT,
            key,
        });
        assert_eq!(hotkeys, Ok(expected.to_vec()));
        assert_eq!(hotkeys_of(&[]), Ok(Vec::new()));
    }

    #[test]
    fn translates_a_shortcut_with_modifiers() {
        let held = KeyChord {
            ctrl: true,
            shift: true,
            ..chord("KeyQ")
        };
        let hotkeys = hotkeys_of(&[Shortcut {
            action: ShortcutAction::Next,
            chord: held,
        }]);
        let expected = Hotkey {
            id: hotkey_id(ShortcutAction::Next),
            modifiers: MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
            key: 0x51,
        };
        assert_eq!(hotkeys, Ok(vec![expected]));
    }

    #[test]
    fn rejects_shortcuts_it_cannot_register() {
        let unknown_key = [shortcut(ShortcutAction::Next, "Minus")];
        let repeated_action = [
            shortcut(ShortcutAction::Next, "F1"),
            shortcut(ShortcutAction::Next, "F2"),
        ];
        let repeated_chord = [
            shortcut(ShortcutAction::Previous, "Enter"),
            shortcut(ShortcutAction::Next, "NumpadEnter"),
        ];
        for shortcuts in [&unknown_key[..], &repeated_action, &repeated_chord] {
            assert!(
                matches!(hotkeys_of(shortcuts), Err(PlatformError::InvalidInput(_))),
                "{shortcuts:?}"
            );
        }
    }
}
