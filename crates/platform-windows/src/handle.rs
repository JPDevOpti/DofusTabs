//! Paso entre el identificador de una ventana del dominio y su manejador de Windows.

// Identificador del dominio para un manejador
pub(crate) fn window_id(handle: isize) -> String {
    (handle as usize).to_string()
}

// Manejador escrito en un identificador del dominio
pub(crate) fn parse_window_id(id: &str) -> Option<isize> {
    let plain = !id.is_empty() && id.bytes().all(|digit| digit.is_ascii_digit());
    let handle: usize = id.parse().ok().filter(|_| plain)?;
    (handle != 0).then_some(handle as isize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_handle_as_an_unsigned_decimal_number() {
        assert_eq!(window_id(0x0002_04F6), "132342");
        assert_eq!(window_id(-1), usize::MAX.to_string());
    }

    #[test]
    fn reads_back_the_identifier_it_wrote() {
        for handle in [1, 132_342, isize::MAX, -1, -5, isize::MIN] {
            assert_eq!(parse_window_id(&window_id(handle)), Some(handle));
        }
    }

    #[test]
    fn rejects_what_is_not_a_window_handle() {
        for id in [
            "",
            " ",
            "0",
            "-5",
            "0x204f6",
            "12a",
            "1 2",
            "99999999999999999999999",
        ] {
            assert_eq!(parse_window_id(id), None, "{id}");
        }
    }
}
