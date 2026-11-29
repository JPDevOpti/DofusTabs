//! Adaptador de Hyprland: coloca, oculta y devuelve las ventanas del juego y registra los atajos.
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::sync::{Mutex, MutexGuard, PoisonError};

use dofustabs_core::{
    is_game_class, GameWindow, GlobalShortcuts, PlatformError, PlatformEvent, Rect, Shortcut,
    ShortcutAction, WindowSystem,
};
use serde::Deserialize;

use crate::clients::{self, Client, Workspace};
use crate::events::{parse_event, HyprEvent};
use crate::keys::hyprland_key;
use crate::lua::{self, Address, PropValue};
use crate::socket::{EventStopper, HyprSocket, Transport};

pub const HIDDEN_WORKSPACE: &str = "special:dofustabs";

const CLIENTS_REQUEST: &str = "j/clients";
const BINDS_REQUEST: &str = "j/binds";
const ACTIVE_WORKSPACE_REQUEST: &str = "j/activeworkspace";
const ORDER_REPLY: &str = "ok";
const NO_ANIMATION: &str = "no_anim";
const DOCKED_LOOK: [(&str, i32); 3] = [("border_size", 0), ("rounding", 0), ("no_shadow", 1)];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutCommands {
    pub previous: String,
    pub next: String,
    pub primary: String,
}

impl ShortcutCommands {
    fn of(&self, action: ShortcutAction) -> &str {
        match action {
            ShortcutAction::Previous => &self.previous,
            ShortcutAction::Next => &self.next,
            ShortcutAction::Primary => &self.primary,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HyprlandOptions {
    pub app_pid: u32,
    pub main_title: String,
    pub commands: ShortcutCommands,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Original {
    pid: i64,
    floating: bool,
    workspace: Workspace,
    at: [i32; 2],
    size: [i32; 2],
}

impl Original {
    fn of(window: &Client) -> Self {
        Self {
            pid: window.pid,
            floating: window.floating,
            workspace: window.workspace.clone(),
            at: window.at,
            size: window.size,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Bind {
    #[serde(default)]
    description: String,
}

#[derive(Debug)]
pub struct Hyprland<T = HyprSocket> {
    transport: T,
    options: HyprlandOptions,
    originals: Mutex<HashMap<Address, Original>>,
    ignored: Mutex<HashSet<Address>>,
}

impl Hyprland<HyprSocket> {
    // Adaptador sobre la instancia de Hyprland de la sesión
    pub fn connect(options: HyprlandOptions) -> Result<Self, PlatformError> {
        let hyprland = Self::with_transport(HyprSocket::from_env()?, options);
        hyprland.clients()?;
        Ok(hyprland)
    }

    // Flujo de eventos para `watch` y su parada
    pub fn open_events(&self) -> Result<(BufReader<UnixStream>, EventStopper), PlatformError> {
        self.transport.open_events()
    }
}

impl<T: Transport> Hyprland<T> {
    pub fn with_transport(transport: T, options: HyprlandOptions) -> Self {
        Self {
            transport,
            options,
            originals: Mutex::new(HashMap::new()),
            ignored: Mutex::new(HashSet::new()),
        }
    }

    // Ventana sobre el área sin darle el foco
    pub fn place(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.put_over(window_id, area, false)
    }

    // Lectura de eventos hasta que el flujo termina
    pub fn watch(
        &self,
        mut lines: impl BufRead,
        mut on_event: impl FnMut(PlatformEvent),
    ) -> Result<(), PlatformError> {
        let mut line = Vec::new();
        loop {
            line.clear();
            let read = lines
                .read_until(b'\n', &mut line)
                .map_err(|error| PlatformError::Io(error.to_string()))?;
            if read == 0 {
                return Ok(());
            }
            let event = parse_event(&String::from_utf8_lossy(&line));
            if let Some(event) = event.and_then(|event| self.translate(event)) {
                on_event(event);
            }
        }
    }

    // Evento del contrato para un aviso de Hyprland
    fn translate(&self, event: HyprEvent) -> Option<PlatformEvent> {
        match event {
            HyprEvent::Retitled(address) => self
                .may_be_game(&address)
                .then_some(PlatformEvent::WindowsChanged),
            HyprEvent::Opened(address) => {
                lock(&self.ignored).remove(&address);
                Some(PlatformEvent::WindowsChanged)
            }
            HyprEvent::Closed(address) => {
                lock(&self.originals).remove(&address);
                lock(&self.ignored).remove(&address);
                Some(PlatformEvent::WindowsChanged)
            }
            HyprEvent::Moved(address) => self
                .is_main_window(&address)
                .then_some(PlatformEvent::MainWindowMoved),
            HyprEvent::ConfigReloaded => Some(PlatformEvent::EnvironmentReset),
        }
    }

    fn is_main_window(&self, address: &Address) -> bool {
        self.clients().is_ok_and(|clients| {
            self.main_window(&clients)
                .is_some_and(|main| main.is_at(address))
        })
    }

    // Ventana del juego o todavía sin clasificar
    fn may_be_game(&self, address: &Address) -> bool {
        if lock(&self.ignored).contains(address) {
            return false;
        }
        let Ok(clients) = self.clients() else {
            return true;
        };
        let class = clients::find(&clients, address).map(Client::class);
        let other = class.is_some_and(|class| !class.trim().is_empty() && !is_game_class(class));
        if other {
            lock(&self.ignored).insert(address.clone());
        }
        !other
    }

    fn clients(&self) -> Result<Vec<Client>, PlatformError> {
        clients::parse_clients(&self.transport.request(CLIENTS_REQUEST)?)
    }

    fn main_window<'a>(&self, clients: &'a [Client]) -> Option<&'a Client> {
        clients::main_window(clients, self.options.app_pid, &self.options.main_title)
    }

    // Envío de órdenes en una petición con su respuesta comprobada
    fn send(&self, orders: &[String]) -> Result<(), PlatformError> {
        if orders.is_empty() {
            return Ok(());
        }
        let reply = self.transport.request(&lua::batch(orders))?;
        let compact: String = reply.split_whitespace().collect();
        if compact == ORDER_REPLY.repeat(orders.len()) {
            Ok(())
        } else {
            Err(PlatformError::Protocol(reply.trim().to_owned()))
        }
    }

    fn evaluate(&self, request: &str) -> Result<(), PlatformError> {
        let reply = self.transport.request(request)?;
        if reply.trim() == ORDER_REPLY {
            Ok(())
        } else {
            Err(PlatformError::Protocol(reply.trim().to_owned()))
        }
    }

    // Estado de la ventana antes del primer cambio
    fn remember(&self, address: &Address, window: &Client) {
        let mut originals = lock(&self.originals);
        let known = originals
            .get(address)
            .is_some_and(|original| original.pid == window.pid);
        if !known {
            originals.insert(address.clone(), Original::of(window));
        }
    }

    fn put_over(&self, window_id: &str, area: Rect, focus: bool) -> Result<(), PlatformError> {
        if area.is_empty() {
            return Err(PlatformError::InvalidInput(format!("área {area:?}")));
        }
        let address = parse_address(window_id)?;
        let clients = self.clients()?;
        let window = find(&clients, &address)?;
        self.remember(&address, window);
        let mut orders = vec![without_animation(&address)];
        if !window.floating {
            orders.push(lua::float(&address, true));
        }
        for (prop, value) in DOCKED_LOOK {
            orders.push(lua::set_prop(&address, prop, PropValue::Number(value)));
        }
        let workspace = self.main_window(&clients).map(|main| &main.workspace);
        if let Some(workspace) = workspace.filter(|workspace| **workspace != window.workspace) {
            orders.push(lua::move_to_workspace(&address, &workspace.target()));
        }
        orders.push(lua::resize(&address, area.width, area.height));
        orders.push(lua::move_to(&address, area.x, area.y));
        orders.push(lua::raise(&address));
        if focus {
            orders.push(lua::focus(&address));
        }
        self.send(&orders)
    }

    // Espacio de trabajo al que vuelve una ventana sin origen visible
    fn fallback_workspace(&self, clients: &[Client]) -> Result<Workspace, PlatformError> {
        if let Some(main) = self.main_window(clients) {
            return Ok(main.workspace.clone());
        }
        let reply = self.transport.request(ACTIVE_WORKSPACE_REQUEST)?;
        serde_json::from_str(&reply).map_err(|error| PlatformError::Protocol(error.to_string()))
    }

    // Órdenes que devuelven una ventana a su estado original
    fn release_orders(
        &self,
        clients: &[Client],
        address: &Address,
        window: &Client,
        original: Option<&Original>,
    ) -> Result<Vec<String>, PlatformError> {
        let visible = |workspace: &&Workspace| workspace.name != HIDDEN_WORKSPACE;
        let home = original
            .map(|original| &original.workspace)
            .filter(visible)
            .or(Some(&window.workspace).filter(visible));
        let home = match home {
            Some(home) => home.clone(),
            None => self.fallback_workspace(clients)?,
        };
        let props = std::iter::once(NO_ANIMATION).chain(DOCKED_LOOK.map(|(prop, _)| prop));
        let mut orders: Vec<String> = props
            .map(|prop| lua::set_prop(address, prop, PropValue::Unset))
            .collect();
        if home != window.workspace {
            orders.push(lua::move_to_workspace(address, &home.target()));
        }
        match original {
            Some(original) if original.floating => {
                if !window.floating {
                    orders.push(lua::float(address, true));
                }
                orders.push(lua::resize(address, original.size[0], original.size[1]));
                orders.push(lua::move_to(address, original.at[0], original.at[1]));
            }
            Some(_) if window.floating => orders.push(lua::float(address, false)),
            _ => {}
        }
        Ok(orders)
    }

    // Estado original recordado de una ventana que sigue abierta
    fn original_of(&self, address: &Address, window: &Client) -> Option<Original> {
        lock(&self.originals)
            .get(address)
            .filter(|original| original.pid == window.pid)
            .cloned()
    }
}

impl<T: Transport> WindowSystem for Hyprland<T> {
    fn game_windows(&self) -> Result<Vec<GameWindow>, PlatformError> {
        Ok(clients::game_windows(&self.clients()?))
    }

    fn main_window_rect(&self) -> Result<Option<Rect>, PlatformError> {
        let clients = self.clients()?;
        Ok(self.main_window(&clients).map(Client::rect))
    }

    fn dock(&self, window_id: &str, area: Rect) -> Result<(), PlatformError> {
        self.put_over(window_id, area, true)
    }

    fn hide(&self, window_id: &str) -> Result<(), PlatformError> {
        let address = parse_address(window_id)?;
        let clients = self.clients()?;
        let window = find(&clients, &address)?;
        self.remember(&address, window);
        if window.workspace.name == HIDDEN_WORKSPACE {
            return Ok(());
        }
        self.send(&[
            without_animation(&address),
            lua::move_to_workspace(&address, HIDDEN_WORKSPACE),
        ])
    }

    fn release(&self, window_id: &str) -> Result<(), PlatformError> {
        let address = parse_address(window_id)?;
        let clients = self.clients()?;
        if let Some(window) = clients::find(&clients, &address) {
            let original = self.original_of(&address, window);
            let orders = self.release_orders(&clients, &address, window, original.as_ref())?;
            self.send(&orders)?;
        }
        lock(&self.originals).remove(&address);
        Ok(())
    }

    fn release_all(&self) -> Result<(), PlatformError> {
        let clients = self.clients()?;
        let remembered: Vec<Address> = lock(&self.originals).keys().cloned().collect();
        let mut orders = Vec::new();
        for address in &remembered {
            let Some(window) = clients::find(&clients, address) else {
                continue;
            };
            if let Some(original) = self.original_of(address, window) {
                orders.extend(self.release_orders(&clients, address, window, Some(&original))?);
            }
        }
        self.send(&orders)?;
        lock(&self.originals).clear();
        Ok(())
    }
}

impl<T: Transport> GlobalShortcuts for Hyprland<T> {
    fn register(&self, shortcuts: &[Shortcut]) -> Result<(), PlatformError> {
        let mut binds = Vec::new();
        for (index, shortcut) in shortcuts.iter().enumerate() {
            let repeated = shortcuts[..index]
                .iter()
                .any(|other| other.action == shortcut.action);
            let key = hyprland_key(&shortcut.chord).filter(|_| !repeated);
            let key = key.ok_or_else(|| PlatformError::InvalidInput(format!("{shortcut:?}")))?;
            let command = self.options.commands.of(shortcut.action);
            let description = description_of(shortcut.action);
            let global = global_of(shortcut.action);
            binds.push((lua::bind(global, &key, command, description), description));
        }
        self.unregister()?;
        for (request, _) in &binds {
            self.evaluate(request)?;
        }
        if binds.is_empty() {
            return Ok(());
        }
        let reply = self.transport.request(BINDS_REQUEST)?;
        let bound: Vec<Bind> = serde_json::from_str(&reply)
            .map_err(|error| PlatformError::Protocol(error.to_string()))?;
        let missing = binds
            .iter()
            .find(|(_, description)| !bound.iter().any(|bind| bind.description == *description));
        match missing {
            Some((_, description)) => Err(PlatformError::Protocol(format!(
                "atajo sin registrar: {description}"
            ))),
            None => Ok(()),
        }
    }

    fn unregister(&self) -> Result<(), PlatformError> {
        ShortcutAction::ALL
            .iter()
            .try_for_each(|action| self.evaluate(&lua::unbind(global_of(*action))))
    }
}

fn lock<V>(mutex: &Mutex<V>) -> MutexGuard<'_, V> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn parse_address(window_id: &str) -> Result<Address, PlatformError> {
    Address::parse(window_id)
        .ok_or_else(|| PlatformError::InvalidInput(format!("dirección {window_id:?}")))
}

fn find<'a>(clients: &'a [Client], address: &Address) -> Result<&'a Client, PlatformError> {
    clients::find(clients, address)
        .ok_or_else(|| PlatformError::WindowNotFound(address.as_str().to_owned()))
}

// Orden que deja una ventana sin animaciones
fn without_animation(address: &Address) -> String {
    lua::set_prop(address, NO_ANIMATION, PropValue::Number(1))
}

// Variable global de Lua que guarda el atajo de una acción
fn global_of(action: ShortcutAction) -> &'static str {
    match action {
        ShortcutAction::Previous => "dofustabs_bind_previous",
        ShortcutAction::Next => "dofustabs_bind_next",
        ShortcutAction::Primary => "dofustabs_bind_primary",
    }
}

fn description_of(action: ShortcutAction) -> &'static str {
    match action {
        ShortcutAction::Previous => "DofusTabs: cuenta anterior",
        ShortcutAction::Next => "DofusTabs: cuenta siguiente",
        ShortcutAction::Primary => "DofusTabs: cuenta principal",
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use dofustabs_core::KeyChord;

    use super::*;

    const APP_PID: u32 = 214409;
    const APP: &str = "0x55b07c8d9880";
    const GAME: &str = "0x55b07abb67b0";
    const OTHER: &str = "0x55b07abb0001";

    struct Fake {
        clients: Mutex<String>,
        binds: String,
        order_reply: String,
        sent: Mutex<Vec<String>>,
    }

    impl Transport for Fake {
        fn request(&self, request: &str) -> Result<String, PlatformError> {
            self.sent.lock().unwrap().push(request.to_owned());
            Ok(match request {
                "j/clients" => self.clients.lock().unwrap().clone(),
                "j/binds" => self.binds.clone(),
                "j/activeworkspace" => r#"{"id": 2, "name": "2"}"#.to_owned(),
                _ if self.order_reply.is_empty() => {
                    "ok\n\n\n".repeat(request.matches("/dispatch ").count().max(1))
                }
                _ => self.order_reply.clone(),
            })
        }
    }

    fn workspace(name: &str) -> String {
        match name.parse::<i64>() {
            Ok(id) => format!(r#"{{"id": {id}, "name": "{name}"}}"#),
            Err(_) => format!(r#"{{"type": "special", "name": "{name}"}}"#),
        }
    }

    fn window_at(address: &str, pid: u32, place: &str, floating: bool, rect: [i32; 4]) -> String {
        let [x, y, width, height] = rect;
        let (class, title) = if pid == APP_PID {
            ("dofustabs", "DofusTabs")
        } else {
            ("dofus-sim", "Ana - Feca - Dofus")
        };
        format!(
            r#"{{"address": "{address}", "mapped": true, "at": [{x}, {y}], "size": [{width}, {height}],
                "workspace": {}, "floating": {floating}, "class": "{class}", "title": "{title}",
                "initialClass": "{class}", "pid": {pid}}}"#,
            workspace(place)
        )
    }

    fn window(address: &str, pid: u32, place: &str, floating: bool) -> String {
        window_at(address, pid, place, floating, [976, 1136, 1888, 1128])
    }

    fn list(windows: &[String]) -> String {
        format!("[{}]", windows.join(","))
    }

    fn app() -> String {
        window(APP, APP_PID, "6", false)
    }

    fn adapter(windows: &[String]) -> Hyprland<Fake> {
        let fake = Fake {
            clients: Mutex::new(list(windows)),
            binds: "[]".to_owned(),
            order_reply: String::new(),
            sent: Mutex::new(Vec::new()),
        };
        let options = HyprlandOptions {
            app_pid: APP_PID,
            main_title: "DofusTabs".to_owned(),
            commands: ShortcutCommands {
                previous: "app --send previous".to_owned(),
                next: "app --send next".to_owned(),
                primary: "app --send primary".to_owned(),
            },
        };
        Hyprland::with_transport(fake, options)
    }

    fn show(hyprland: &Hyprland<Fake>, windows: &[String]) {
        *hyprland.transport.clients.lock().unwrap() = list(windows);
    }

    // Peticiones enviadas desde la última lectura
    fn sent(hyprland: &Hyprland<Fake>) -> Vec<String> {
        std::mem::take(&mut *hyprland.transport.sent.lock().unwrap())
    }

    fn batch_of(address: &str, orders: &[&str]) -> String {
        let orders: Vec<String> = orders
            .iter()
            .map(|order| format!("/dispatch {}", order.replace("@", address)))
            .collect();
        format!("[[BATCH]]{}", orders.join(" ; "))
    }

    const FOCUS: &str = r#"(function() local at = hl.get_cursor_pos() hl.dispatch(hl.dsp.focus({window="address:@"})) return at and hl.dsp.cursor.move({x=at.x, y=at.y}) or hl.dsp.no_op() end)()"#;

    const AREA: Rect = Rect {
        x: 1200,
        y: 1180,
        width: 1600,
        height: 1000,
    };

    #[test]
    fn can_be_shared_between_threads() {
        fn shared<S: Send + Sync>() {}
        shared::<Hyprland<HyprSocket>>();
    }

    #[test]
    fn lists_the_game_windows() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        let windows = hyprland.game_windows().expect("windows");
        assert_eq!(windows.len(), 1);
        assert_eq!((windows[0].id.as_str(), windows[0].pid), (GAME, 7));
        assert_eq!(sent(&hyprland), ["j/clients"]);
    }

    #[test]
    fn gives_the_rect_of_the_main_window() {
        let hyprland = adapter(&[window(GAME, 7, "3", false), app()]);
        assert_eq!(
            hyprland.main_window_rect(),
            Ok(Some(Rect {
                x: 976,
                y: 1136,
                width: 1888,
                height: 1128
            }))
        );
        show(&hyprland, &[window(GAME, 7, "3", false)]);
        assert_eq!(hyprland.main_window_rect(), Ok(None));
    }

    #[test]
    fn docks_a_tiled_window_over_the_area_in_one_batch() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        assert_eq!(hyprland.dock(GAME, AREA), Ok(()));
        let expected = batch_of(
            GAME,
            &[
                r#"hl.dsp.window.set_prop({prop="no_anim", value=1, window="address:@"})"#,
                r#"hl.dsp.window.float({action="enable", window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="border_size", value=0, window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="rounding", value=0, window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="no_shadow", value=1, window="address:@"})"#,
                r#"hl.dsp.window.move({workspace="6", follow=false, window="address:@"})"#,
                r#"hl.dsp.window.resize({x=1600, y=1000, window="address:@"})"#,
                r#"hl.dsp.window.move({x=1200, y=1180, window="address:@"})"#,
                r#"hl.dsp.window.alter_zorder({mode="top", window="address:@"})"#,
                FOCUS,
            ],
        );
        assert_eq!(sent(&hyprland), ["j/clients".to_owned(), expected]);
    }

    #[test]
    fn docks_again_without_the_orders_already_applied() {
        let hyprland = adapter(&[app(), window(GAME, 7, "6", true)]);
        assert_eq!(hyprland.dock(GAME, AREA), Ok(()));
        let expected = batch_of(
            GAME,
            &[
                r#"hl.dsp.window.set_prop({prop="no_anim", value=1, window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="border_size", value=0, window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="rounding", value=0, window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="no_shadow", value=1, window="address:@"})"#,
                r#"hl.dsp.window.resize({x=1600, y=1000, window="address:@"})"#,
                r#"hl.dsp.window.move({x=1200, y=1180, window="address:@"})"#,
                r#"hl.dsp.window.alter_zorder({mode="top", window="address:@"})"#,
                FOCUS,
            ],
        );
        assert_eq!(sent(&hyprland)[1], expected);
    }

    #[test]
    fn places_a_window_without_focus_and_stays_put_without_a_main_window() {
        let hyprland = adapter(&[window(GAME, 7, "special:dtprobe", true)]);
        assert_eq!(hyprland.place(GAME, AREA), Ok(()));
        let orders = sent(&hyprland)[1].clone();
        assert!(!orders.contains("hl.dsp.focus"), "{orders}");
        assert!(!orders.contains("hl.dsp.cursor"), "{orders}");
        assert!(!orders.contains("workspace="), "{orders}");
        assert!(orders.ends_with(r#"alter_zorder({mode="top", window="address:0x55b07abb67b0"})"#));
    }

    #[test]
    fn refuses_to_dock_with_bad_input_before_sending_anything() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        let empty = Rect { width: 0, ..AREA };
        assert!(matches!(
            hyprland.dock(GAME, empty),
            Err(PlatformError::InvalidInput(_))
        ));
        assert!(matches!(
            hyprland.dock(r#"0x1"}) os.exit() --"#, AREA),
            Err(PlatformError::InvalidInput(_))
        ));
        assert_eq!(sent(&hyprland), Vec::<String>::new());
    }

    #[test]
    fn reports_a_window_that_is_not_open() {
        let hyprland = adapter(&[app()]);
        assert_eq!(
            hyprland.dock(GAME, AREA),
            Err(PlatformError::WindowNotFound(GAME.to_owned()))
        );
        assert_eq!(
            hyprland.hide(GAME),
            Err(PlatformError::WindowNotFound(GAME.to_owned()))
        );
        assert_eq!(sent(&hyprland), ["j/clients", "j/clients"]);
    }

    #[test]
    fn reports_an_order_that_did_not_answer_ok() {
        let mut hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        hyprland.transport.order_reply = "ok\n\n\nerror: bad argument".to_owned();
        assert!(matches!(
            hyprland.hide(GAME),
            Err(PlatformError::Protocol(_))
        ));
    }

    #[test]
    fn hides_a_window_on_the_hidden_workspace() {
        let hyprland = adapter(&[app(), window(GAME, 7, "6", true)]);
        assert_eq!(hyprland.hide(GAME), Ok(()));
        let expected = batch_of(
            GAME,
            &[
                r#"hl.dsp.window.set_prop({prop="no_anim", value=1, window="address:@"})"#,
                r#"hl.dsp.window.move({workspace="special:dofustabs", follow=false, window="address:@"})"#,
            ],
        );
        assert_eq!(sent(&hyprland), ["j/clients".to_owned(), expected]);
        show(&hyprland, &[app(), window(GAME, 7, HIDDEN_WORKSPACE, true)]);
        assert_eq!(hyprland.hide(GAME), Ok(()));
        assert_eq!(sent(&hyprland), ["j/clients"]);
    }

    #[test]
    fn releases_a_window_that_was_tiled_back_to_its_workspace() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        hyprland.dock(GAME, AREA).expect("dock");
        show(&hyprland, &[app(), window(GAME, 7, HIDDEN_WORKSPACE, true)]);
        hyprland.hide(GAME).expect("hide");
        sent(&hyprland);
        assert_eq!(hyprland.release(GAME), Ok(()));
        let expected = batch_of(
            GAME,
            &[
                r#"hl.dsp.window.set_prop({prop="no_anim", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="border_size", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="rounding", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="no_shadow", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.move({workspace="3", follow=false, window="address:@"})"#,
                r#"hl.dsp.window.float({action="disable", window="address:@"})"#,
            ],
        );
        assert_eq!(sent(&hyprland), ["j/clients".to_owned(), expected]);
    }

    #[test]
    fn releases_a_window_that_was_floating_with_its_place_and_size() {
        let original = window_at(GAME, 7, "special:dtprobe", true, [1234, 1567, 333, 217]);
        let hyprland = adapter(&[app(), original]);
        hyprland.dock(GAME, AREA).expect("dock");
        show(&hyprland, &[app(), window(GAME, 7, "6", true)]);
        sent(&hyprland);
        assert_eq!(hyprland.release(GAME), Ok(()));
        let expected = batch_of(
            GAME,
            &[
                r#"hl.dsp.window.set_prop({prop="no_anim", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="border_size", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="rounding", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.set_prop({prop="no_shadow", value="unset", window="address:@"})"#,
                r#"hl.dsp.window.move({workspace="special:dtprobe", follow=false, window="address:@"})"#,
                r#"hl.dsp.window.resize({x=333, y=217, window="address:@"})"#,
                r#"hl.dsp.window.move({x=1234, y=1567, window="address:@"})"#,
            ],
        );
        assert_eq!(sent(&hyprland)[1], expected);
    }

    #[test]
    fn releases_a_window_found_hidden_to_the_workspace_of_the_app() {
        let hyprland = adapter(&[app(), window(GAME, 7, HIDDEN_WORKSPACE, true)]);
        assert_eq!(hyprland.release(GAME), Ok(()));
        let orders = sent(&hyprland)[1].clone();
        assert!(
            orders.ends_with(
                r#"/dispatch hl.dsp.window.move({workspace="6", follow=false, window="address:0x55b07abb67b0"})"#
            ),
            "{orders}"
        );
    }

    #[test]
    fn releases_a_window_found_hidden_to_the_active_workspace_without_the_app() {
        let hyprland = adapter(&[window(GAME, 7, HIDDEN_WORKSPACE, true)]);
        assert_eq!(hyprland.release(GAME), Ok(()));
        let requests = sent(&hyprland);
        assert_eq!(requests[1], "j/activeworkspace");
        assert!(
            requests[2].contains(r#"workspace="2", follow=false"#),
            "{}",
            requests[2]
        );
    }

    #[test]
    fn forgets_a_window_after_releasing_it() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        hyprland.hide(GAME).expect("hide");
        hyprland.release(GAME).expect("release");
        show(&hyprland, &[app(), window(GAME, 7, "3", false)]);
        sent(&hyprland);
        assert_eq!(hyprland.release_all(), Ok(()));
        assert_eq!(sent(&hyprland), ["j/clients"]);
    }

    #[test]
    fn releasing_a_closed_window_sends_no_orders() {
        let hyprland = adapter(&[app()]);
        assert_eq!(hyprland.release(GAME), Ok(()));
        assert_eq!(sent(&hyprland), ["j/clients"]);
    }

    #[test]
    fn releases_every_window_it_touched_in_one_batch() {
        let hyprland = adapter(&[
            app(),
            window(GAME, 7, "3", false),
            window(OTHER, 8, "4", false),
            window("0x55b07abb0002", 9, "5", false),
        ]);
        hyprland.dock(GAME, AREA).expect("dock");
        hyprland.hide(OTHER).expect("hide");
        show(
            &hyprland,
            &[
                app(),
                window(GAME, 7, "6", true),
                window(OTHER, 8, HIDDEN_WORKSPACE, false),
                window("0x55b07abb0002", 9, "5", false),
            ],
        );
        sent(&hyprland);
        assert_eq!(hyprland.release_all(), Ok(()));
        let requests = sent(&hyprland);
        assert_eq!(requests.len(), 2);
        let orders = &requests[1];
        assert_eq!(orders.matches(r#"value="unset""#).count(), 8, "{orders}");
        assert!(orders
            .contains(r#"move({workspace="3", follow=false, window="address:0x55b07abb67b0"})"#));
        assert!(orders.contains(r#"float({action="disable", window="address:0x55b07abb67b0"})"#));
        assert!(orders
            .contains(r#"move({workspace="4", follow=false, window="address:0x55b07abb0001"})"#));
        assert!(!orders.contains("0x55b07abb0002"), "{orders}");
        assert_eq!(hyprland.release_all(), Ok(()));
        assert_eq!(sent(&hyprland), ["j/clients"]);
    }

    #[test]
    fn does_not_release_an_address_reused_by_another_process() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        hyprland.hide(GAME).expect("hide");
        show(&hyprland, &[app(), window(GAME, 99, "1", false)]);
        sent(&hyprland);
        assert_eq!(hyprland.release_all(), Ok(()));
        assert_eq!(sent(&hyprland), ["j/clients"]);
    }

    fn shortcut(action: ShortcutAction, key: &str) -> Shortcut {
        Shortcut {
            action,
            chord: KeyChord {
                key: key.to_owned(),
                ..KeyChord::default()
            },
        }
    }

    const BOUND: &str = r#"[{"key": "Escape", "description": ""},
        {"key": "F1", "description": "DofusTabs: cuenta anterior"},
        {"key": "F3", "description": "DofusTabs: cuenta principal"}]"#;

    #[test]
    fn registers_the_shortcuts_replacing_the_old_ones() {
        let mut hyprland = adapter(&[app()]);
        hyprland.transport.binds = BOUND.to_owned();
        let shortcuts = [
            shortcut(ShortcutAction::Previous, "F1"),
            shortcut(ShortcutAction::Primary, "F3"),
        ];
        assert_eq!(hyprland.register(&shortcuts), Ok(()));
        let remove = |name: &str| {
            format!("/eval if _G.{name} then pcall(function() _G.{name}:remove() end) _G.{name} = nil end")
        };
        assert_eq!(
            sent(&hyprland),
            [
                remove("dofustabs_bind_previous"),
                remove("dofustabs_bind_next"),
                remove("dofustabs_bind_primary"),
                r#"/eval _G.dofustabs_bind_previous = hl.bind("F1", hl.dsp.exec_cmd("app --send previous"), { description = "DofusTabs: cuenta anterior" })"#.to_owned(),
                r#"/eval _G.dofustabs_bind_primary = hl.bind("F3", hl.dsp.exec_cmd("app --send primary"), { description = "DofusTabs: cuenta principal" })"#.to_owned(),
                "j/binds".to_owned(),
            ]
        );
    }

    #[test]
    fn reports_a_shortcut_that_is_not_bound_afterwards() {
        let mut hyprland = adapter(&[app()]);
        hyprland.transport.binds = BOUND.to_owned();
        assert!(matches!(
            hyprland.register(&[shortcut(ShortcutAction::Next, "F2")]),
            Err(PlatformError::Protocol(_))
        ));
    }

    #[test]
    fn refuses_bad_shortcuts_before_sending_anything() {
        let hyprland = adapter(&[app()]);
        let repeated = [
            shortcut(ShortcutAction::Next, "F2"),
            shortcut(ShortcutAction::Next, "F4"),
        ];
        assert!(matches!(
            hyprland.register(&repeated),
            Err(PlatformError::InvalidInput(_))
        ));
        assert!(matches!(
            hyprland.register(&[shortcut(ShortcutAction::Next, "F2\")")]),
            Err(PlatformError::InvalidInput(_))
        ));
        assert_eq!(sent(&hyprland), Vec::<String>::new());
    }

    #[test]
    fn unregisters_the_three_shortcuts() {
        let hyprland = adapter(&[app()]);
        assert_eq!(hyprland.unregister(), Ok(()));
        let requests = sent(&hyprland);
        assert_eq!(requests.len(), 3);
        assert!(requests.iter().all(|request| request.contains(":remove()")));
    }

    fn watched(hyprland: &Hyprland<Fake>, lines: &str) -> Vec<PlatformEvent> {
        let mut events = Vec::new();
        let result = hyprland.watch(Cursor::new(lines.to_owned()), |event| events.push(event));
        assert_eq!(result, Ok(()));
        events
    }

    #[test]
    fn turns_the_event_lines_into_events_until_the_stream_ends() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        let lines = "openwindow>>55b07c8d9880,special:dtprobe,dofus-sim-probe,probe-C\n\
                     workspacev2>>6,6\n\
                     windowtitlev2>>55b07abb67b0,new title\n\
                     changefloatingmode>>55b07abb67b0,1\n\
                     closewindow>>55b07abb67b0\n\
                     configreloaded>>\n";
        assert_eq!(
            watched(&hyprland, lines),
            [
                PlatformEvent::WindowsChanged,
                PlatformEvent::WindowsChanged,
                PlatformEvent::WindowsChanged,
                PlatformEvent::EnvironmentReset,
            ]
        );
    }

    #[test]
    fn ignores_the_titles_of_windows_that_are_not_the_game() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        let lines = "windowtitlev2>>55b07c8d9880,one\n\
                     windowtitlev2>>55b07c8d9880,two\n\
                     windowtitlev2>>55b07abb67b0,Ana - Feca - Dofus\n";
        assert_eq!(watched(&hyprland, lines), [PlatformEvent::WindowsChanged]);
        assert_eq!(sent(&hyprland), ["j/clients", "j/clients"]);
    }

    #[test]
    fn looks_again_at_an_address_that_another_window_reuses() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        assert_eq!(watched(&hyprland, "windowtitlev2>>55b07c8d9880,one\n"), []);
        show(&hyprland, &[window(APP, 7, "3", false)]);
        let lines = "closewindow>>55b07c8d9880\n\
                     openwindow>>55b07c8d9880,3,,\n\
                     windowtitlev2>>55b07c8d9880,Dofus\n";
        assert_eq!(watched(&hyprland, lines).len(), 3);
    }

    #[test]
    fn reports_only_the_main_window_when_it_changes_workspace() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        let lines = "movewindowv2>>55b07abb67b0,special:dtprobe,special:dtprobe\n\
                     movewindowv2>>55b07c8d9880,4,4\n";
        assert_eq!(watched(&hyprland, lines), [PlatformEvent::MainWindowMoved]);
    }

    #[test]
    fn forgets_a_window_when_it_closes() {
        let hyprland = adapter(&[app(), window(GAME, 7, "3", false)]);
        hyprland.hide(GAME).expect("hide");
        watched(&hyprland, "closewindow>>55b07abb67b0\n");
        show(&hyprland, &[app(), window(GAME, 7, "1", false)]);
        sent(&hyprland);
        assert_eq!(hyprland.release_all(), Ok(()));
        assert_eq!(sent(&hyprland), ["j/clients"]);
    }
}
