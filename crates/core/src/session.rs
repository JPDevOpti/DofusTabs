//! Sesión de cuentas abiertas: orden, cuenta activa y operaciones sobre ellas.
use crate::account::Account;
use crate::game::Game;
use crate::game_class::GameClass;
use crate::game_window::GameWindow;
use crate::window_title::parse_title;

const PLACEHOLDER_PREFIX: &str = "Cuenta ";

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Change {
    pub changed: bool,
    pub active_changed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Session {
    accounts: Vec<Account>,
    active_id: Option<String>,
    created: u64,
    chosen_classes: Vec<(Game, String, GameClass)>,
}

impl Session {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn accounts(&self) -> &[Account] {
        &self.accounts
    }

    pub fn active_id(&self) -> Option<&str> {
        self.active_id.as_deref()
    }

    pub fn active(&self) -> Option<&Account> {
        self.active_position().map(|index| &self.accounts[index])
    }

    // Ajuste a las ventanas del juego abiertas
    pub fn sync(&mut self, windows: &[GameWindow]) -> Change {
        self.track(|session| {
            session.replace_closed_active(windows);
            session
                .accounts
                .retain(|account| windows.iter().any(|window| window.id == account.window_id));
            session.refresh_titles(windows);
            session.append_new(windows);
            session.ensure_active_and_primary();
        })
    }

    pub fn select(&mut self, id: &str) -> Change {
        self.track(|session| {
            if session.position(id).is_some() {
                session.active_id = Some(id.to_owned());
            }
        })
    }

    pub fn select_next(&mut self) -> Change {
        self.track(|session| session.step(true))
    }

    pub fn select_previous(&mut self) -> Change {
        self.track(|session| session.step(false))
    }

    pub fn select_primary(&mut self) -> Change {
        self.track(|session| {
            if let Some(primary) = session.accounts.iter().find(|account| account.primary) {
                session.active_id = Some(primary.id.clone());
            }
        })
    }

    pub fn move_account(&mut self, id: &str, to: usize) -> Change {
        self.track(|session| {
            let in_range = to < session.accounts.len();
            let from = session.position(id).filter(|from| in_range && *from != to);
            if let Some(from) = from {
                let account = session.accounts.remove(from);
                session.accounts.insert(to, account);
            }
        })
    }

    pub fn set_primary(&mut self, id: &str) -> Change {
        self.track(|session| {
            if session.position(id).is_some() {
                for account in &mut session.accounts {
                    account.primary = account.id == id;
                }
            }
        })
    }

    pub fn set_in_cycle(&mut self, id: &str, in_cycle: bool) -> Change {
        self.track(|session| {
            if let Some(index) = session.position(id) {
                session.accounts[index].in_cycle = in_cycle;
            }
        })
    }

    // Clase elegida a mano para el personaje de una cuenta
    pub fn set_class(&mut self, id: &str, class: Option<GameClass>) -> Change {
        self.track(|session| {
            let Some(index) = session.position(id) else {
                return;
            };
            let game = session.accounts[index].game;
            if class.is_some_and(|class| !game.classes().contains(&class)) {
                return;
            }
            session.accounts[index].class = class;
            let name = session.accounts[index].name.clone();
            if !name.starts_with(PLACEHOLDER_PREFIX) {
                session.remember_class(game, name, class);
            }
        })
    }

    // Aviso de lo que cambió una operación
    fn track(&mut self, operation: impl FnOnce(&mut Self)) -> Change {
        let accounts = self.accounts.clone();
        let active_id = self.active_id.clone();
        operation(self);
        let active_changed = self.active_id != active_id;
        Change {
            changed: active_changed || self.accounts != accounts,
            active_changed,
        }
    }

    fn position(&self, id: &str) -> Option<usize> {
        self.accounts.iter().position(|account| account.id == id)
    }

    fn active_position(&self) -> Option<usize> {
        self.active_id.as_deref().and_then(|id| self.position(id))
    }

    // Cuentas desde la activa, hacia adelante o hacia atrás
    fn others(&self, forward: bool) -> impl Iterator<Item = &Account> {
        let count = self.accounts.len();
        let start = self.active_position().unwrap_or(0);
        let offset = move |step| if forward { step } else { count - step };
        (1..count).map(move |step| &self.accounts[(start + offset(step)) % count])
    }

    // Paso a la cuenta siguiente o anterior del ciclo
    fn step(&mut self, forward: bool) {
        let target = self.others(forward).find(|account| account.in_cycle);
        if let Some(id) = target.map(|account| account.id.clone()) {
            self.active_id = Some(id);
        }
    }

    // Relevo de la cuenta activa si su ventana se cerró
    fn replace_closed_active(&mut self, windows: &[GameWindow]) {
        let is_open =
            |account: &&Account| windows.iter().any(|window| window.id == account.window_id);
        if self.active().is_some_and(|active| !is_open(&active)) {
            let open: Vec<&Account> = self.others(true).filter(is_open).collect();
            let next = open
                .iter()
                .find(|account| account.in_cycle)
                .or(open.first());
            let next_id = next.map(|account| account.id.clone());
            self.active_id = next_id;
        }
    }

    // Nombre y clase según el título actual
    fn refresh_titles(&mut self, windows: &[GameWindow]) {
        for index in 0..self.accounts.len() {
            let window_id = &self.accounts[index].window_id;
            let Some(window) = windows.iter().find(|window| &window.id == window_id) else {
                continue;
            };
            let title = parse_title(&window.title);
            let game = Game::of(window);
            let account = &self.accounts[index];
            let unnamed = account.name.starts_with(PLACEHOLDER_PREFIX);
            let name = match title.name {
                None if unnamed => account.name.clone(),
                name => name.unwrap_or_else(|| self.placeholder()),
            };
            let same_character = name == account.name && game == account.game;
            let kept = account.class.filter(|_| same_character);
            let class = title
                .class
                .or(kept)
                .or_else(|| self.chosen_class(game, &name));
            let account = &mut self.accounts[index];
            (account.name, account.game, account.class) = (name, game, class);
        }
    }

    // Cuentas de las ventanas nuevas, al final
    fn append_new(&mut self, windows: &[GameWindow]) {
        for window in windows {
            if self
                .accounts
                .iter()
                .any(|account| account.window_id == window.id)
            {
                continue;
            }
            let title = parse_title(&window.title);
            let game = Game::of(window);
            let name = title.name.unwrap_or_else(|| self.placeholder());
            let class = title.class.or_else(|| self.chosen_class(game, &name));
            self.created += 1;
            self.accounts.push(Account {
                id: format!("account-{}", self.created),
                name,
                game,
                class,
                primary: false,
                in_cycle: true,
                window_id: window.id.clone(),
            });
        }
    }

    // Cuenta activa y principal por defecto
    fn ensure_active_and_primary(&mut self) {
        if self.active().is_none() {
            self.active_id = self.accounts.first().map(|account| account.id.clone());
        }
        if !self.accounts.iter().any(|account| account.primary) {
            if let Some(first) = self.accounts.first_mut() {
                first.primary = true;
            }
        }
    }

    // Clase elegida a mano para un personaje
    fn chosen_class(&self, game: Game, name: &str) -> Option<GameClass> {
        let chosen = |entry: &&(Game, String, GameClass)| entry.0 == game && entry.1 == name;
        self.chosen_classes.iter().find(chosen).map(|entry| entry.2)
    }

    // Guarda o borra la clase elegida para un personaje
    fn remember_class(&mut self, game: Game, name: String, class: Option<GameClass>) {
        self.chosen_classes
            .retain(|entry| !(entry.0 == game && entry.1 == name));
        if let Some(class) = class {
            self.chosen_classes.push((game, name, class));
        }
    }

    // Primer nombre provisional libre
    fn placeholder(&self) -> String {
        (1..)
            .map(|number| format!("{PLACEHOLDER_PREFIX}{number}"))
            .find(|name| self.accounts.iter().all(|account| &account.name != name))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATE: Change = Change {
        changed: true,
        active_changed: false,
    };
    const ACTIVE: Change = Change {
        changed: true,
        active_changed: true,
    };
    const NONE: Change = Change {
        changed: false,
        active_changed: false,
    };

    fn window(id: &str, title: &str) -> GameWindow {
        GameWindow {
            id: id.to_owned(),
            pid: 1,
            class: "Dofus.x64".to_owned(),
            title: title.to_owned(),
        }
    }

    fn trio() -> [GameWindow; 3] {
        [
            window("w1", "Ana - Feca - Dofus"),
            window("w2", "Beto - Sram - Dofus"),
            window("w3", "Caro - Iop - Dofus"),
        ]
    }

    fn open_trio() -> Session {
        let mut session = Session::new();
        session.sync(&trio());
        session
    }

    fn names(session: &Session) -> Vec<&str> {
        session
            .accounts()
            .iter()
            .map(|account| account.name.as_str())
            .collect()
    }

    fn id(session: &Session, name: &str) -> String {
        let account = session.accounts().iter().find(|a| a.name == name);
        account.unwrap().id.clone()
    }

    fn active_name(session: &Session) -> Option<&str> {
        session.active().map(|account| account.name.as_str())
    }

    #[test]
    fn sync_appends_new_windows_in_the_given_order() {
        let [first, second, third] = trio();
        let mut session = Session::new();
        session.sync(std::slice::from_ref(&second));
        let change = session.sync(&[third.clone(), second, first]);
        assert_eq!(names(&session), ["Beto", "Caro", "Ana"]);
        assert_eq!(change, STATE);
        let added = &session.accounts()[1];
        assert_eq!(added.class, Some(GameClass::Yopuka));
        assert_eq!(added.window_id, "w3");
        assert!(added.in_cycle && !added.primary);
    }

    #[test]
    fn sync_removes_closed_windows() {
        let [first, _, third] = trio();
        let mut session = open_trio();
        let change = session.sync(&[first, third]);
        assert_eq!(names(&session), ["Ana", "Caro"]);
        assert_eq!(change, STATE);
    }

    #[test]
    fn sync_updates_name_and_class_when_the_title_changes() {
        let mut session = Session::new();
        session.sync(&[window("w1", "Ana - Feca - Dofus")]);
        let before = session.accounts()[0].id.clone();
        let change = session.sync(&[window("w1", "Zoe - Sram - Dofus")]);
        let account = &session.accounts()[0];
        assert_eq!(account.name, "Zoe");
        assert_eq!(account.class, Some(GameClass::Sram));
        assert_eq!(account.id, before);
        assert_eq!(change, STATE);
    }

    #[test]
    fn sync_keeps_position_flags_and_id_of_open_accounts() {
        let [first, second, third] = trio();
        let mut session = open_trio();
        session.move_account(&id(&session, "Caro"), 0);
        session.set_primary(&id(&session, "Beto"));
        session.set_in_cycle(&id(&session, "Ana"), false);
        session.select(&id(&session, "Beto"));
        let before = session.accounts().to_vec();
        let change = session.sync(&[second, first, third]);
        assert_eq!(names(&session), ["Caro", "Ana", "Beto"]);
        assert_eq!(session.accounts(), before);
        assert_eq!(active_name(&session), Some("Beto"));
        assert_eq!(change, NONE);
    }

    #[test]
    fn sync_activates_the_next_account_in_the_cycle_when_the_active_one_closes() {
        let [_, second, third] = trio();
        let mut session = open_trio();
        session.set_in_cycle(&id(&session, "Beto"), false);
        let change = session.sync(&[second, third]);
        assert_eq!(active_name(&session), Some("Caro"));
        assert_eq!(change, ACTIVE);
    }

    #[test]
    fn sync_activates_an_account_out_of_the_cycle_when_no_other_is_left() {
        let [_, second, _] = trio();
        let mut session = open_trio();
        session.set_in_cycle(&id(&session, "Beto"), false);
        session.sync(&[second]);
        assert_eq!(active_name(&session), Some("Beto"));
    }

    #[test]
    fn sync_leaves_no_active_account_when_every_window_closes() {
        let mut session = open_trio();
        let change = session.sync(&[]);
        assert!(session.accounts().is_empty());
        assert_eq!(session.active_id(), None);
        assert_eq!(change, ACTIVE);
    }

    #[test]
    fn sync_makes_the_first_account_active_and_primary() {
        let mut session = Session::new();
        let change = session.sync(&trio());
        let primary: Vec<bool> = session.accounts().iter().map(|a| a.primary).collect();
        assert_eq!(primary, [true, false, false]);
        assert_eq!(session.active_id(), Some(session.accounts()[0].id.as_str()));
        assert_eq!(active_name(&session), Some("Ana"));
        assert_eq!(change, ACTIVE);
    }

    #[test]
    fn sync_makes_the_first_account_primary_when_the_primary_one_closes() {
        let [_, second, third] = trio();
        let mut session = open_trio();
        session.select(&id(&session, "Caro"));
        let change = session.sync(&[second, third]);
        let primary: Vec<bool> = session.accounts().iter().map(|a| a.primary).collect();
        assert_eq!(primary, [true, false]);
        assert_eq!(change, STATE);
    }

    #[test]
    fn sync_names_accounts_without_a_readable_name() {
        let mut session = Session::new();
        session.sync(&[window("w1", "Dofus"), window("w2", "Dofus")]);
        assert_eq!(names(&session), ["Cuenta 1", "Cuenta 2"]);
        let closed = session.accounts()[0].id.clone();
        session.sync(&[window("w2", "Dofus"), window("w3", "Dofus")]);
        assert_eq!(names(&session), ["Cuenta 2", "Cuenta 1"]);
        assert!(session.accounts().iter().all(|a| a.id != closed));
        session.sync(&[window("w2", "Ana - Feca - Dofus"), window("w3", "Dofus")]);
        session.sync(&[window("w2", "Dofus"), window("w3", "Dofus")]);
        assert_eq!(names(&session), ["Cuenta 2", "Cuenta 1"]);
    }

    #[test]
    fn select_activates_an_account() {
        let mut session = open_trio();
        let target = id(&session, "Beto");
        assert_eq!(session.select(&target), ACTIVE);
        assert_eq!(session.active_id(), Some(target.as_str()));
        assert_eq!(session.select(&target), NONE);
        assert_eq!(session.select("missing"), NONE);
        assert_eq!(active_name(&session), Some("Beto"));
    }

    #[test]
    fn select_next_skips_accounts_out_of_the_cycle_and_wraps_around() {
        let mut session = open_trio();
        session.set_in_cycle(&id(&session, "Beto"), false);
        assert_eq!(session.select_next(), ACTIVE);
        assert_eq!(active_name(&session), Some("Caro"));
        assert_eq!(session.select_next(), ACTIVE);
        assert_eq!(active_name(&session), Some("Ana"));
    }

    #[test]
    fn select_previous_skips_accounts_out_of_the_cycle_and_wraps_around() {
        let mut session = open_trio();
        session.set_in_cycle(&id(&session, "Caro"), false);
        assert_eq!(session.select_previous(), ACTIVE);
        assert_eq!(active_name(&session), Some("Beto"));
        assert_eq!(session.select_previous(), ACTIVE);
        assert_eq!(active_name(&session), Some("Ana"));
    }

    #[test]
    fn select_next_and_previous_work_when_the_active_account_is_out_of_the_cycle() {
        let mut session = open_trio();
        let outside = id(&session, "Beto");
        session.set_in_cycle(&outside, false);
        session.select(&outside);
        assert_eq!(session.select_next(), ACTIVE);
        assert_eq!(active_name(&session), Some("Caro"));
        session.select(&outside);
        assert_eq!(session.select_previous(), ACTIVE);
        assert_eq!(active_name(&session), Some("Ana"));
    }

    #[test]
    fn select_next_and_previous_do_nothing_without_another_account_in_the_cycle() {
        let mut session = open_trio();
        session.set_in_cycle(&id(&session, "Beto"), false);
        session.set_in_cycle(&id(&session, "Caro"), false);
        assert_eq!(session.select_next(), NONE);
        assert_eq!(session.select_previous(), NONE);
        assert_eq!(active_name(&session), Some("Ana"));
        assert_eq!(Session::new().select_next(), NONE);
    }

    #[test]
    fn select_primary_activates_the_primary_account() {
        let mut session = open_trio();
        session.set_primary(&id(&session, "Caro"));
        assert_eq!(session.select_primary(), ACTIVE);
        assert_eq!(active_name(&session), Some("Caro"));
        assert_eq!(session.select_primary(), NONE);
    }

    #[test]
    fn move_account_changes_the_order_like_the_interface() {
        let mut session = open_trio();
        assert_eq!(session.move_account(&id(&session, "Ana"), 2), STATE);
        assert_eq!(names(&session), ["Beto", "Caro", "Ana"]);
        assert_eq!(session.move_account(&id(&session, "Ana"), 0), STATE);
        assert_eq!(names(&session), ["Ana", "Beto", "Caro"]);
        assert_eq!(session.move_account(&id(&session, "Beto"), 1), NONE);
        assert_eq!(session.move_account(&id(&session, "Beto"), 3), NONE);
        assert_eq!(session.move_account("missing", 0), NONE);
        assert_eq!(names(&session), ["Ana", "Beto", "Caro"]);
        assert_eq!(active_name(&session), Some("Ana"));
    }

    #[test]
    fn set_primary_leaves_exactly_one_primary_account() {
        let mut session = open_trio();
        let target = id(&session, "Beto");
        assert_eq!(session.set_primary(&target), STATE);
        let primary: Vec<bool> = session.accounts().iter().map(|a| a.primary).collect();
        assert_eq!(primary, [false, true, false]);
        assert_eq!(session.set_primary(&target), NONE);
        assert_eq!(session.set_primary("missing"), NONE);
        let primary: Vec<bool> = session.accounts().iter().map(|a| a.primary).collect();
        assert_eq!(primary, [false, true, false]);
    }

    #[test]
    fn set_in_cycle_takes_an_account_in_and_out_of_the_cycle() {
        let mut session = open_trio();
        let target = id(&session, "Beto");
        assert_eq!(session.set_in_cycle(&target, false), STATE);
        assert!(!session.accounts()[1].in_cycle);
        assert_eq!(session.set_in_cycle(&target, false), NONE);
        assert_eq!(session.set_in_cycle(&target, true), STATE);
        assert!(session.accounts()[1].in_cycle);
        assert_eq!(session.set_in_cycle("missing", false), NONE);
    }

    fn retro(id: &str, title: &str) -> GameWindow {
        GameWindow {
            id: id.to_owned(),
            pid: 1,
            class: "Dofus Retro.exe".to_owned(),
            title: title.to_owned(),
        }
    }

    fn class(session: &Session, index: usize) -> Option<GameClass> {
        session.accounts()[index].class
    }

    #[test]
    fn sync_tells_the_game_of_each_account() {
        let mut session = Session::new();
        session.sync(&[
            window("w1", "Ana - Feca - Dofus"),
            retro("w2", "Beto - Dofus Retro v1.48.21"),
        ]);
        let games: Vec<Game> = session.accounts().iter().map(|a| a.game).collect();
        assert_eq!(games, [Game::Dofus3, Game::Retro]);
    }

    #[test]
    fn set_class_keeps_a_chosen_class_while_the_title_has_none() {
        let windows = [retro("w1", "Ana - Dofus Retro v1.48.21")];
        let mut session = Session::new();
        session.sync(&windows);
        let target = id(&session, "Ana");
        assert_eq!(session.set_class(&target, Some(GameClass::Feca)), STATE);
        assert_eq!(session.sync(&windows), NONE);
        assert_eq!(class(&session, 0), Some(GameClass::Feca));
        assert_eq!(session.set_class(&target, Some(GameClass::Feca)), NONE);
        assert_eq!(session.set_class("missing", Some(GameClass::Sram)), NONE);
    }

    #[test]
    fn set_class_clears_a_chosen_class() {
        let windows = [retro("w1", "Ana - Dofus Retro v1.48.21")];
        let mut session = Session::new();
        session.sync(&windows);
        let target = id(&session, "Ana");
        session.set_class(&target, Some(GameClass::Feca));
        assert_eq!(session.set_class(&target, None), STATE);
        session.sync(&[retro("w1", "Dofus Retro v1.48.21")]);
        session.sync(&windows);
        assert_eq!(class(&session, 0), None);
    }

    #[test]
    fn set_class_is_remembered_for_each_character() {
        let mut session = Session::new();
        session.sync(&[retro("w1", "Ana - Dofus Retro v1.48.21")]);
        let target = id(&session, "Ana");
        session.set_class(&target, Some(GameClass::Feca));
        session.sync(&[retro("w1", "Dofus Retro v1.48.21")]);
        assert_eq!(class(&session, 0), None);
        session.sync(&[retro("w1", "Beto - Dofus Retro v1.48.21")]);
        assert_eq!(class(&session, 0), None);
        session.sync(&[retro("w1", "Ana - Dofus Retro v1.48.21")]);
        assert_eq!(class(&session, 0), Some(GameClass::Feca));
        session.sync(&[retro("w2", "Ana - Dofus Retro v1.48.21")]);
        assert_eq!(class(&session, 0), Some(GameClass::Feca));
        session.sync(&[window("w3", "Ana")]);
        assert_eq!(class(&session, 0), None);
    }

    #[test]
    fn set_class_keeps_the_choice_of_an_account_without_a_name() {
        let windows = [window("w1", "Dofus")];
        let mut session = Session::new();
        session.sync(&windows);
        let target = id(&session, "Cuenta 1");
        session.set_class(&target, Some(GameClass::Steamer));
        session.sync(&windows);
        assert_eq!(class(&session, 0), Some(GameClass::Steamer));
        session.sync(&[window("w2", "Dofus")]);
        assert_eq!(class(&session, 0), None);
    }

    #[test]
    fn set_class_rejects_a_class_the_game_does_not_have() {
        let mut session = Session::new();
        session.sync(&[retro("w1", "Ana - Dofus Retro v1.48.21")]);
        let target = id(&session, "Ana");
        assert_eq!(session.set_class(&target, Some(GameClass::Steamer)), NONE);
        assert_eq!(class(&session, 0), None);
    }

    #[test]
    fn sync_prefers_the_class_in_the_title_over_a_chosen_one() {
        let windows = [window("w1", "Ana - Feca - Dofus")];
        let mut session = Session::new();
        session.sync(&windows);
        let target = id(&session, "Ana");
        session.set_class(&target, Some(GameClass::Sram));
        session.sync(&windows);
        assert_eq!(class(&session, 0), Some(GameClass::Feca));
    }
}
