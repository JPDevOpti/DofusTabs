//! Lectura de la lista de ventanas que entrega Hyprland.
use dofustabs_core::{pick_game_windows, GameWindow, PlatformError, Rect};
use serde::Deserialize;

use crate::lua::Address;

const SPECIAL_PREFIX: &str = "special:";
const NAMED_PREFIX: &str = "name:";

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub(crate) struct Workspace {
    #[serde(default)]
    pub(crate) id: i64,
    #[serde(default)]
    pub(crate) name: String,
}

impl Workspace {
    // Destino para la orden de mover
    pub(crate) fn target(&self) -> String {
        if self.name.starts_with(SPECIAL_PREFIX) {
            self.name.clone()
        } else if self.id > 0 {
            self.id.to_string()
        } else {
            format!("{NAMED_PREFIX}{}", self.name)
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub(crate) struct Client {
    pub(crate) address: String,
    #[serde(default)]
    class: String,
    #[serde(default, rename = "initialClass")]
    initial_class: String,
    #[serde(default)]
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) pid: i64,
    #[serde(default)]
    pub(crate) at: [i32; 2],
    #[serde(default)]
    pub(crate) size: [i32; 2],
    #[serde(default)]
    pub(crate) floating: bool,
    #[serde(default)]
    pub(crate) workspace: Workspace,
    #[serde(default = "mapped_by_default")]
    pub(crate) mapped: bool,
}

fn mapped_by_default() -> bool {
    true
}

impl Client {
    pub(crate) fn class(&self) -> &str {
        if self.class.trim().is_empty() {
            &self.initial_class
        } else {
            &self.class
        }
    }

    pub(crate) fn rect(&self) -> Rect {
        Rect {
            x: self.at[0],
            y: self.at[1],
            width: self.size[0],
            height: self.size[1],
        }
    }

    pub(crate) fn is_at(&self, address: &Address) -> bool {
        Address::parse(&self.address).as_ref() == Some(address)
    }
}

pub(crate) fn parse_clients(json: &str) -> Result<Vec<Client>, PlatformError> {
    serde_json::from_str(json).map_err(|error| PlatformError::Protocol(error.to_string()))
}

// Ventanas del juego según la regla del dominio
pub(crate) fn game_windows(clients: &[Client]) -> Vec<GameWindow> {
    let windows: Vec<GameWindow> = clients
        .iter()
        .filter(|client| client.mapped)
        .filter_map(|client| {
            Some(GameWindow {
                id: Address::parse(&client.address)?.as_str().to_owned(),
                pid: u32::try_from(client.pid).ok()?,
                class: client.class().to_owned(),
                title: client.title.clone(),
            })
        })
        .collect();
    pick_game_windows(&windows)
}

// Ventana principal de la aplicación
pub(crate) fn main_window<'a>(clients: &'a [Client], pid: u32, title: &str) -> Option<&'a Client> {
    clients
        .iter()
        .find(|client| client.mapped && client.pid == i64::from(pid) && client.title == title)
}

pub(crate) fn find<'a>(clients: &'a [Client], address: &Address) -> Option<&'a Client> {
    clients.iter().find(|client| client.is_at(address))
}

#[cfg(test)]
pub(crate) mod samples {
    pub(crate) const CLIENTS: &str = r#"[
      {"address": "0x55b07c7bab00", "mapped": true, "hidden": false, "at": [1928, 1708],
       "size": [936, 556], "workspace": {"id": 1, "name": "1"}, "floating": false,
       "class": "kitty", "title": "Dofus", "initialClass": "kitty", "pid": 37792,
       "xwayland": false},
      {"address": "0x55b07c8374c0", "mapped": true, "hidden": false, "at": [976, 1136],
       "size": [1888, 1128], "workspace": {"id": 3, "name": "3"}, "floating": false,
       "class": "", "title": "Ana - Feca - Dofus", "initialClass": "Dofus.x64", "pid": 196237,
       "xwayland": true},
      {"address": "0x55b07c8374c9", "mapped": true, "hidden": false, "at": [0, 0],
       "size": [1, 1], "workspace": {"id": 3, "name": "3"}, "floating": true,
       "class": "Dofus.x64", "title": "Default IME", "initialClass": "Dofus.x64", "pid": 196237,
       "xwayland": true},
      {"address": "0x55b07abb67b0", "mapped": true, "hidden": true, "at": [1234, 1567],
       "size": [333, 217], "workspace": {"address": "special:dtprobe", "type": "special",
       "name": "special:dtprobe"}, "floating": true, "class": "dofus-sim",
       "title": "probe-A", "initialClass": "dofus-sim", "pid": 224847, "xwayland": false},
      {"address": "0x55b07abb0000", "mapped": false, "hidden": false, "at": [0, 0],
       "size": [10, 10], "workspace": {"id": 6, "name": "6"}, "floating": false,
       "class": "dofus-sim", "title": "probe-B", "initialClass": "dofus-sim", "pid": 224900,
       "xwayland": false},
      {"address": "0x55b07c8d9880", "mapped": true, "hidden": false, "at": [976, 1136],
       "size": [1888, 1128], "workspace": {"id": 6, "name": "6"}, "floating": false,
       "class": "dofustabs-dev", "title": "DofusTabs", "initialClass": "dofustabs-dev",
       "pid": 214409, "xwayland": false},
      {"address": "0x55b07c8d9999", "mapped": true, "hidden": false, "at": [1200, 1300],
       "size": [560, 420], "workspace": {"id": 6, "name": "6"}, "floating": true,
       "class": "dofustabs-dev", "title": "Configuración", "initialClass": "dofustabs-dev",
       "pid": 214409, "xwayland": false}
    ]"#;
}

#[cfg(test)]
mod tests {
    use super::samples::CLIENTS;
    use super::*;

    fn clients() -> Vec<Client> {
        parse_clients(CLIENTS).expect("valid sample")
    }

    #[test]
    fn reads_every_field_of_a_window() {
        let clients = clients();
        let probe = &clients[3];
        assert_eq!(probe.address, "0x55b07abb67b0");
        assert_eq!(probe.class(), "dofus-sim");
        assert_eq!(probe.title, "probe-A");
        assert_eq!(probe.pid, 224847);
        assert_eq!((probe.at, probe.size), ([1234, 1567], [333, 217]));
        assert!(probe.floating && probe.mapped);
        assert_eq!(probe.workspace.name, "special:dtprobe");
        assert_eq!(
            probe.rect(),
            Rect {
                x: 1234,
                y: 1567,
                width: 333,
                height: 217
            }
        );
    }

    #[test]
    fn uses_the_initial_class_when_the_class_is_empty() {
        assert_eq!(clients()[1].class(), "Dofus.x64");
    }

    #[test]
    fn rejects_text_that_is_not_a_window_list() {
        assert!(matches!(
            parse_clients("unknown request"),
            Err(PlatformError::Protocol(_))
        ));
    }

    #[test]
    fn lists_one_mapped_game_window_per_process() {
        let windows = game_windows(&clients());
        assert_eq!(
            windows,
            [
                GameWindow {
                    id: "0x55b07c8374c0".to_owned(),
                    pid: 196237,
                    class: "Dofus.x64".to_owned(),
                    title: "Ana - Feca - Dofus".to_owned(),
                },
                GameWindow {
                    id: "0x55b07abb67b0".to_owned(),
                    pid: 224847,
                    class: "dofus-sim".to_owned(),
                    title: "probe-A".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn finds_the_main_window_by_process_and_title() {
        let clients = clients();
        let main = main_window(&clients, 214409, "DofusTabs").expect("main window");
        assert_eq!(main.address, "0x55b07c8d9880");
        assert_eq!(
            main.rect(),
            Rect {
                x: 976,
                y: 1136,
                width: 1888,
                height: 1128
            }
        );
        assert_eq!(main_window(&clients, 37792, "DofusTabs"), None);
        assert_eq!(main_window(&clients, 214409, "Registro de cambios"), None);
    }

    #[test]
    fn finds_a_window_by_address() {
        let clients = clients();
        let address = Address::parse("55b07abb67b0").expect("valid address");
        assert_eq!(
            find(&clients, &address).map(|window| window.pid),
            Some(224847)
        );
        let missing = Address::parse("0xdead").expect("valid address");
        assert_eq!(find(&clients, &missing), None);
    }

    #[test]
    fn names_the_workspace_for_a_move() {
        let workspace = |id, name: &str| Workspace {
            id,
            name: name.to_owned(),
        };
        assert_eq!(workspace(6, "6").target(), "6");
        assert_eq!(workspace(0, "special:dtprobe").target(), "special:dtprobe");
        assert_eq!(workspace(-1337, "juego").target(), "name:juego");
    }
}
