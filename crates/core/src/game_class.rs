//! Clases del juego y su reconocimiento en un texto en varios idiomas.
use crate::text::words;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameClass {
    Aniripsa,
    Anutrof,
    Feca,
    Forjalanza,
    Hipermago,
    Ocra,
    Osamodas,
    Pandawa,
    Sacrogrito,
    Sadida,
    Selotrop,
    Sram,
    Steamer,
    Tymador,
    Uginak,
    Xelor,
    Yopuka,
    Zobal,
    Zurcar,
}

impl GameClass {
    pub const ALL: [GameClass; 19] = [
        Self::Aniripsa,
        Self::Anutrof,
        Self::Feca,
        Self::Forjalanza,
        Self::Hipermago,
        Self::Ocra,
        Self::Osamodas,
        Self::Pandawa,
        Self::Sacrogrito,
        Self::Sadida,
        Self::Selotrop,
        Self::Sram,
        Self::Steamer,
        Self::Tymador,
        Self::Uginak,
        Self::Xelor,
        Self::Yopuka,
        Self::Zobal,
        Self::Zurcar,
    ];

    // Nombre canónico, igual al del icono
    pub fn name(self) -> &'static str {
        self.entry().0
    }

    // Clase nombrada en un texto
    pub fn from_text(text: &str) -> Option<GameClass> {
        words(text).iter().find_map(|word| {
            let named = |class: &GameClass| class.entry().1.contains(&word.as_str());
            Self::ALL.into_iter().find(named)
        })
    }

    // Nombre canónico y nombres en otros idiomas
    fn entry(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Self::Aniripsa => ("Aniripsa", &["aniripsa", "eniripsa"]),
            Self::Anutrof => ("Anutrof", &["anutrof", "enutrof"]),
            Self::Feca => ("Feca", &["feca"]),
            Self::Forjalanza => ("Forjalanza", &["forjalanza", "forgelance"]),
            Self::Hipermago => ("Hipermago", &["hipermago", "huppermage"]),
            Self::Ocra => ("Ocra", &["ocra", "cra"]),
            Self::Osamodas => ("Osamodas", &["osamodas"]),
            Self::Pandawa => ("Pandawa", &["pandawa"]),
            Self::Sacrogrito => ("Sacrogrito", &["sacrogrito", "sacrier", "sacrieur"]),
            Self::Sadida => ("Sadida", &["sadida"]),
            Self::Selotrop => ("Selotrop", &["selotrop", "eliotrope"]),
            Self::Sram => ("Sram", &["sram"]),
            Self::Steamer => ("Steamer", &["steamer", "foggernaut"]),
            Self::Tymador => ("Tymador", &["tymador", "roublard", "rogue"]),
            Self::Uginak => ("Uginak", &["uginak", "ouginak"]),
            Self::Xelor => ("Xelor", &["xelor"]),
            Self::Yopuka => ("Yopuka", &["yopuka", "iop"]),
            Self::Zobal => ("Zobal", &["zobal", "masqueraider"]),
            Self::Zurcar => ("Zurcar", &["zurcar", "zurcarak", "ecaflip"]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_names_match_the_icon_files() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src/assets/class-icons");
        let mut icons: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
            .collect();
        icons.sort();
        let mut names: Vec<&str> = GameClass::ALL.into_iter().map(GameClass::name).collect();
        names.sort_unstable();
        assert_eq!(names, icons);
    }

    #[test]
    fn resolves_names_from_other_languages() {
        for (alias, class) in [
            ("Eniripsa", GameClass::Aniripsa),
            ("Enutrof", GameClass::Anutrof),
            ("Forgelance", GameClass::Forjalanza),
            ("Huppermage", GameClass::Hipermago),
            ("Cra", GameClass::Ocra),
            ("Sacrier", GameClass::Sacrogrito),
            ("Sacrieur", GameClass::Sacrogrito),
            ("Eliotrope", GameClass::Selotrop),
            ("Foggernaut", GameClass::Steamer),
            ("Roublard", GameClass::Tymador),
            ("Rogue", GameClass::Tymador),
            ("Ouginak", GameClass::Uginak),
            ("Iop", GameClass::Yopuka),
            ("Masqueraider", GameClass::Zobal),
            ("Ecaflip", GameClass::Zurcar),
            ("Zurcarak", GameClass::Zurcar),
        ] {
            assert_eq!(GameClass::from_text(alias), Some(class), "{alias}");
        }
        for class in GameClass::ALL {
            assert_eq!(GameClass::from_text(class.name()), Some(class));
        }
    }

    #[test]
    fn ignores_case_and_accents() {
        assert_eq!(GameClass::from_text("FECA"), Some(GameClass::Feca));
        assert_eq!(
            GameClass::from_text("Sacrógrito"),
            Some(GameClass::Sacrogrito)
        );
        assert_eq!(GameClass::from_text("Crâ"), Some(GameClass::Ocra));
        assert_eq!(GameClass::from_text("Éliotrope"), Some(GameClass::Selotrop));
        assert_eq!(GameClass::from_text("ZURCARÁK"), Some(GameClass::Zurcar));
        assert_eq!(
            GameClass::from_text("Sacro\u{301}grito"),
            Some(GameClass::Sacrogrito)
        );
    }

    #[test]
    fn matches_whole_words_only() {
        assert_eq!(
            GameClass::from_text("mi feca favorita"),
            Some(GameClass::Feca)
        );
        assert_eq!(GameClass::from_text("fecapop"), None);
        assert_eq!(GameClass::from_text("Ocrania"), None);
        assert_eq!(GameClass::from_text("Piopio"), None);
        assert_eq!(GameClass::from_text(""), None);
    }
}
