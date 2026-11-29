//! Cuenta abierta: el personaje de una ventana del juego y sus marcas.
use crate::game::Game;
use crate::game_class::GameClass;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub game: Game,
    pub class: Option<GameClass>,
    pub primary: bool,
    pub in_cycle: bool,
    pub window_id: String,
}

impl Account {
    // Nombre del icono de la clase, vacío si no se conoce
    pub fn class_name(&self) -> &'static str {
        self.class.map_or("", GameClass::name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(class: Option<GameClass>) -> Account {
        Account {
            id: "account-1".to_owned(),
            name: "Ana".to_owned(),
            game: Game::Dofus3,
            class,
            primary: true,
            in_cycle: true,
            window_id: "w1".to_owned(),
        }
    }

    #[test]
    fn gives_the_icon_name_of_its_class() {
        assert_eq!(account(Some(GameClass::Yopuka)).class_name(), "Yopuka");
        assert_eq!(account(Some(GameClass::Feca)).class_name(), "Feca");
    }

    #[test]
    fn gives_an_empty_name_without_a_class() {
        assert_eq!(account(None).class_name(), "");
    }
}
