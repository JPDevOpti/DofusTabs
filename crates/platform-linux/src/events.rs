//! Lectura de los avisos del socket de eventos de Hyprland.
use crate::lua::Address;

const SEPARATOR: &str = ">>";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HyprEvent {
    Opened(Address),
    Closed(Address),
    Retitled(Address),
    Moved(Address),
    ConfigReloaded,
}

// Aviso de una línea del socket
pub(crate) fn parse_event(line: &str) -> Option<HyprEvent> {
    let (name, data) = line.trim_end_matches(['\r', '\n']).split_once(SEPARATOR)?;
    let address = || Address::parse(data.split(',').next()?);
    match name {
        "openwindow" => address().map(HyprEvent::Opened),
        "closewindow" => address().map(HyprEvent::Closed),
        "windowtitlev2" => address().map(HyprEvent::Retitled),
        "movewindowv2" => address().map(HyprEvent::Moved),
        "configreloaded" => Some(HyprEvent::ConfigReloaded),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn address(text: &str) -> Address {
        Address::parse(text).expect("valid address")
    }

    #[test]
    fn reads_an_opened_window() {
        assert_eq!(
            parse_event("openwindow>>55b07c8d9880,special:dtprobe,dofus-sim-probe,probe-C\n"),
            Some(HyprEvent::Opened(address("0x55b07c8d9880")))
        );
    }

    #[test]
    fn reads_a_new_title_even_with_commas() {
        assert_eq!(
            parse_event("windowtitlev2>>55b07c8d9880,new title, with >> marks"),
            Some(HyprEvent::Retitled(address("0x55b07c8d9880")))
        );
    }

    #[test]
    fn reads_a_closed_window() {
        assert_eq!(
            parse_event("closewindow>>55b07c8d9880"),
            Some(HyprEvent::Closed(address("0x55b07c8d9880")))
        );
    }

    #[test]
    fn reads_a_window_moved_to_another_workspace() {
        assert_eq!(
            parse_event("movewindowv2>>55b07abb67b0,special:dtprobe,special:dtprobe"),
            Some(HyprEvent::Moved(address("0x55b07abb67b0")))
        );
    }

    #[test]
    fn reads_a_config_reload() {
        assert_eq!(
            parse_event("configreloaded>>"),
            Some(HyprEvent::ConfigReloaded)
        );
    }

    #[test]
    fn ignores_other_lines() {
        for line in [
            "changefloatingmode>>55b07abb67b0,1",
            "workspacev2>>6,6",
            "windowtitle>>55b07c8d9880",
            "openwindow>>not-an-address,6,kitty,x",
            "closewindow",
            "",
        ] {
            assert_eq!(parse_event(line), None, "{line}");
        }
    }
}
