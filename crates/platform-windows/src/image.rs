//! Clase que el dominio recibe para una ventana a partir del ejecutable de su proceso.

const EXTENSION: &str = ".exe";

// Nombre del ejecutable sin carpeta ni extensión
pub(crate) fn class_of_image(path: &str) -> Option<String> {
    let file = path.rsplit(['\\', '/']).next()?;
    let stem = file.len().checked_sub(EXTENSION.len());
    let name = stem
        .and_then(|stem| file.split_at_checked(stem))
        .filter(|(_, extension)| extension.eq_ignore_ascii_case(EXTENSION))
        .map_or(file, |(name, _)| name)
        .trim();
    (!name.is_empty()).then(|| name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_executable_name_without_its_extension() {
        assert_eq!(
            class_of_image(r"C:\Games\Dofus\Dofus.exe").as_deref(),
            Some("Dofus")
        );
    }

    #[test]
    fn keeps_spaces_and_accepts_an_upper_case_extension() {
        assert_eq!(
            class_of_image(r"C:\Program Files (x86)\Ankama\Dofus Retro\Dofus Retro.EXE").as_deref(),
            Some("Dofus Retro")
        );
    }

    #[test]
    fn accepts_other_shapes_of_path() {
        for (path, class) in [
            ("D:/Juegos/Dofus/Dofus.exe", "Dofus"),
            (r"C:\Games\Dofus\Dofus", "Dofus"),
            ("DofusTabs.exe", "DofusTabs"),
            (r"C:\Games\Dofus.x64\Dofus.x64.exe", "Dofus.x64"),
            (r"C:\Juegos\Ñandú.exe", "Ñandú"),
        ] {
            assert_eq!(class_of_image(path).as_deref(), Some(class), "{path}");
        }
    }

    #[test]
    fn rejects_a_path_without_a_file_name() {
        for path in ["", r"C:\Games\Dofus\", ".exe", r"C:\Games\.EXE", "   "] {
            assert_eq!(class_of_image(path), None, "{path}");
        }
    }
}
