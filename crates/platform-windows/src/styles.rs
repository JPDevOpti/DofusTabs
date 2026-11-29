//! Cálculo de los estilos de una ventana del juego acoplada y de su devolución.

pub(crate) const WS_BORDER: u32 = 0x0080_0000;
pub(crate) const WS_CAPTION: u32 = 0x00C0_0000;
pub(crate) const WS_SYSMENU: u32 = 0x0008_0000;
pub(crate) const WS_THICKFRAME: u32 = 0x0004_0000;
pub(crate) const WS_MINIMIZEBOX: u32 = 0x0002_0000;
pub(crate) const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
pub(crate) const WS_EX_DLGMODALFRAME: u32 = 0x0000_0001;
pub(crate) const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;
pub(crate) const WS_EX_STATICEDGE: u32 = 0x0002_0000;
pub(crate) const WS_EX_TOPMOST: u32 = 0x0000_0008;

pub(crate) const SW_SHOWNORMAL: u32 = 1;
pub(crate) const SW_SHOWMINIMIZED: u32 = 2;
pub(crate) const SW_SHOWNOACTIVATE: u32 = 4;
pub(crate) const SW_SHOWMINNOACTIVE: u32 = 7;
pub(crate) const SW_RESTORE: u32 = 9;

const FRAME_STYLE: u32 =
    WS_BORDER | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
const FRAME_EX_STYLE: u32 = WS_EX_DLGMODALFRAME | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE;

// Estilo original de una ventana vista por primera vez
pub(crate) fn original_style(style: u32) -> u32 {
    if has_caption(style) {
        style
    } else {
        style | FRAME_STYLE
    }
}

// Orden de mostrar original de una ventana vista por primera vez
pub(crate) fn original_show(style: u32, command: u32) -> u32 {
    let minimized = matches!(command, SW_SHOWMINIMIZED | SW_SHOWMINNOACTIVE);
    if minimized && !has_caption(style) {
        SW_SHOWNORMAL
    } else {
        command
    }
}

fn has_caption(style: u32) -> bool {
    style & WS_CAPTION == WS_CAPTION
}

// Estilo sin título ni marco
pub(crate) fn docked_style(style: u32) -> u32 {
    style & !FRAME_STYLE
}

// Estilo extendido sin bordes
pub(crate) fn docked_ex_style(ex_style: u32) -> u32 {
    ex_style & !FRAME_EX_STYLE
}

// Estilo actual con el título y el marco originales
pub(crate) fn restored_style(original: u32, current: u32) -> u32 {
    (current & !FRAME_STYLE) | (original & FRAME_STYLE)
}

// Estilo extendido actual con los bordes originales
pub(crate) fn restored_ex_style(original: u32, current: u32) -> u32 {
    (current & !FRAME_EX_STYLE) | (original & FRAME_EX_STYLE)
}

// Ventana fijada encima de las demás
pub(crate) fn is_topmost(ex_style: u32) -> bool {
    ex_style & WS_EX_TOPMOST != 0
}

// Orden de mostrar equivalente que no activa la ventana
pub(crate) fn quiet_show(command: u32) -> u32 {
    match command {
        SW_SHOWNORMAL | SW_RESTORE => SW_SHOWNOACTIVATE,
        SW_SHOWMINIMIZED => SW_SHOWMINNOACTIVE,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_MINIMIZE: u32 = 0x2000_0000;
    const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
    const WS_EX_WINDOWEDGE: u32 = 0x0000_0100;
    const WS_EX_APPWINDOW: u32 = 0x0004_0000;
    const SW_SHOWMAXIMIZED: u32 = 3;
    const OVERLAPPED_WINDOW: u32 =
        WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
    const GAME_STYLE: u32 = OVERLAPPED_WINDOW | WS_VISIBLE | WS_CLIPSIBLINGS;
    const GAME_EX_STYLE: u32 = WS_EX_WINDOWEDGE | WS_EX_APPWINDOW | WS_EX_CLIENTEDGE;

    #[test]
    fn remembers_the_own_style_of_a_normal_window() {
        assert_eq!(original_style(GAME_STYLE), GAME_STYLE);
        let fixed_size = WS_CAPTION | WS_SYSMENU | WS_VISIBLE;
        assert_eq!(original_style(fixed_size), fixed_size);
    }

    #[test]
    fn remembers_a_frameless_window_with_its_frame() {
        assert_eq!(original_style(docked_style(GAME_STYLE)), GAME_STYLE);
        assert_eq!(
            original_style(WS_VISIBLE | WS_BORDER),
            WS_VISIBLE | OVERLAPPED_WINDOW
        );
    }

    #[test]
    fn remembers_the_state_of_a_frameless_window_untouched() {
        let hidden = docked_style(GAME_STYLE) | WS_MINIMIZE;
        assert_eq!(original_style(hidden), GAME_STYLE | WS_MINIMIZE);
        assert_eq!(
            original_style(WS_CLIPSIBLINGS),
            WS_CLIPSIBLINGS | OVERLAPPED_WINDOW
        );
    }

    #[test]
    fn remembers_a_minimized_frameless_window_as_restored() {
        let frameless = docked_style(GAME_STYLE) | WS_MINIMIZE;
        assert_eq!(original_show(frameless, SW_SHOWMINIMIZED), SW_SHOWNORMAL);
        assert_eq!(original_show(frameless, SW_SHOWMINNOACTIVE), SW_SHOWNORMAL);
        assert_eq!(original_show(frameless, SW_SHOWMAXIMIZED), SW_SHOWMAXIMIZED);
        assert_eq!(original_show(frameless, SW_SHOWNORMAL), SW_SHOWNORMAL);
    }

    #[test]
    fn remembers_the_show_state_of_a_normal_window() {
        for command in [SW_SHOWNORMAL, SW_SHOWMINIMIZED, SW_SHOWMAXIMIZED] {
            assert_eq!(original_show(GAME_STYLE, command), command, "{command}");
        }
    }

    #[test]
    fn strips_the_caption_and_the_frame() {
        assert_eq!(docked_style(GAME_STYLE), WS_VISIBLE | WS_CLIPSIBLINGS);
        assert_eq!(docked_style(WS_VISIBLE | WS_BORDER), WS_VISIBLE);
    }

    #[test]
    fn strips_the_extended_edges() {
        assert_eq!(
            docked_ex_style(GAME_EX_STYLE | WS_EX_DLGMODALFRAME | WS_EX_STATICEDGE),
            WS_EX_WINDOWEDGE | WS_EX_APPWINDOW
        );
    }

    #[test]
    fn leaves_a_docked_style_as_it_is() {
        let docked = docked_style(GAME_STYLE);
        assert_eq!(docked_style(docked), docked);
        let docked_ex = docked_ex_style(GAME_EX_STYLE);
        assert_eq!(docked_ex_style(docked_ex), docked_ex);
    }

    #[test]
    fn restores_the_original_styles() {
        assert_eq!(
            restored_style(GAME_STYLE, docked_style(GAME_STYLE)),
            GAME_STYLE
        );
        assert_eq!(
            restored_ex_style(GAME_EX_STYLE, docked_ex_style(GAME_EX_STYLE)),
            GAME_EX_STYLE
        );
    }

    #[test]
    fn restores_a_window_that_had_no_frame_without_adding_one() {
        let borderless = WS_VISIBLE | WS_CLIPSIBLINGS;
        assert_eq!(restored_style(borderless, borderless), borderless);
        assert_eq!(restored_ex_style(WS_EX_APPWINDOW, 0), 0);
    }

    #[test]
    fn keeps_the_current_state_when_restoring() {
        let hidden = docked_style(GAME_STYLE) | WS_MINIMIZE;
        assert_eq!(restored_style(GAME_STYLE, hidden), GAME_STYLE | WS_MINIMIZE);
        assert_eq!(
            restored_style(GAME_STYLE | WS_MINIMIZE, docked_style(GAME_STYLE)),
            GAME_STYLE
        );
    }

    #[test]
    fn tells_a_window_pinned_on_top_from_the_others() {
        assert!(is_topmost(GAME_EX_STYLE | WS_EX_TOPMOST));
        assert!(!is_topmost(GAME_EX_STYLE));
        assert!(!is_topmost(0));
    }

    #[test]
    fn shows_a_restored_window_without_activating_it() {
        for (command, quiet) in [
            (SW_SHOWNORMAL, SW_SHOWNOACTIVATE),
            (SW_RESTORE, SW_SHOWNOACTIVATE),
            (SW_SHOWMINIMIZED, SW_SHOWMINNOACTIVE),
            (SW_SHOWMAXIMIZED, SW_SHOWMAXIMIZED),
            (SW_SHOWMINNOACTIVE, SW_SHOWMINNOACTIVE),
        ] {
            assert_eq!(quiet_show(command), quiet, "{command}");
        }
    }
}
