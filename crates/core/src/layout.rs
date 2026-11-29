//! Disposición de las ventanas del juego: cuál va sobre el área y cuáles se ocultan.
use crate::ports::Rect;
use crate::session::Session;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layout {
    pub area: Rect,
    pub docked: Option<String>,
    pub hidden: Vec<String>,
}

impl Layout {
    // Disposición de una sesión dentro de la ventana principal
    pub fn of(session: &Session, main: Option<Rect>, area: Option<Rect>) -> Option<Layout> {
        let (main, area) = (main?, area?);
        if main.is_empty() || area.is_empty() {
            return None;
        }
        let docked = session.active().map(|account| account.window_id.clone());
        let mut hidden: Vec<String> = session
            .accounts()
            .iter()
            .map(|account| account.window_id.clone())
            .filter(|window_id| Some(window_id) != docked.as_ref())
            .collect();
        hidden.sort();
        Some(Layout {
            area: area.placed_in(main),
            docked,
            hidden,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_window::GameWindow;

    const MAIN: Rect = Rect {
        x: 100,
        y: 50,
        width: 1280,
        height: 800,
    };
    const AREA: Rect = Rect {
        x: 84,
        y: 36,
        width: 1196,
        height: 764,
    };
    const PLACED: Rect = Rect {
        x: 184,
        y: 86,
        width: 1196,
        height: 764,
    };

    fn session(window_ids: &[&str]) -> Session {
        let windows: Vec<GameWindow> = window_ids
            .iter()
            .map(|id| GameWindow {
                id: (*id).to_owned(),
                pid: 1,
                class: "Dofus.x64".to_owned(),
                title: "Dofus".to_owned(),
            })
            .collect();
        let mut session = Session::new();
        session.sync(&windows);
        session
    }

    fn layout(docked: Option<&str>, hidden: &[&str]) -> Option<Layout> {
        Some(Layout {
            area: PLACED,
            docked: docked.map(str::to_owned),
            hidden: hidden.iter().map(|id| (*id).to_owned()).collect(),
        })
    }

    #[test]
    fn docks_the_active_window_over_the_area_and_hides_the_others() {
        let session = session(&["w3", "w1", "w2"]);
        assert_eq!(
            Layout::of(&session, Some(MAIN), Some(AREA)),
            layout(Some("w3"), &["w1", "w2"])
        );
    }

    #[test]
    fn follows_the_active_account() {
        let mut session = session(&["w3", "w1", "w2"]);
        session.select_next();
        assert_eq!(
            Layout::of(&session, Some(MAIN), Some(AREA)),
            layout(Some("w1"), &["w2", "w3"])
        );
    }

    #[test]
    fn does_not_depend_on_the_order_of_the_accounts() {
        let mut session = session(&["w3", "w1", "w2"]);
        let before = Layout::of(&session, Some(MAIN), Some(AREA));
        let last = session.accounts()[2].id.clone();
        session.move_account(&last, 1);
        assert_eq!(Layout::of(&session, Some(MAIN), Some(AREA)), before);
    }

    #[test]
    fn docks_nothing_without_accounts() {
        assert_eq!(
            Layout::of(&Session::new(), Some(MAIN), Some(AREA)),
            layout(None, &[])
        );
    }

    #[test]
    fn is_unknown_until_the_main_window_and_the_area_are_known() {
        let session = session(&["w1", "w2"]);
        let empty = Rect { width: 0, ..AREA };
        assert_eq!(Layout::of(&session, None, Some(AREA)), None);
        assert_eq!(Layout::of(&session, Some(MAIN), None), None);
        assert_eq!(Layout::of(&session, Some(MAIN), Some(empty)), None);
        assert_eq!(
            Layout::of(&session, Some(Rect { height: 0, ..MAIN }), Some(AREA)),
            None
        );
    }
}
