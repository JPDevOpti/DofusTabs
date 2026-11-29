//! Datos de las cuentas que recibe la interfaz.
use dofustabs_core::{Account, Session};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AccountView {
    id: String,
    name: String,
    class_name: &'static str,
    game: &'static str,
    primary: bool,
    in_cycle: bool,
}

impl AccountView {
    fn of(account: &Account) -> Self {
        Self {
            id: account.id.clone(),
            name: account.name.clone(),
            class_name: account.class_name(),
            game: account.game.key(),
            primary: account.primary,
            in_cycle: account.in_cycle,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AccountsState {
    accounts: Vec<AccountView>,
    active_id: Option<String>,
}

impl AccountsState {
    pub(crate) fn of(session: &Session) -> Self {
        Self {
            accounts: session.accounts().iter().map(AccountView::of).collect(),
            active_id: session.active_id().map(str::to_owned),
        }
    }
}
