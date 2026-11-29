//! Comandos de las cuentas: estado actual, cambio de cuenta, orden y área de juego.

use dofustabs_core::Rect;
use tauri::{AppHandle, Manager};

use crate::controller::{Controller, Message};
use crate::view::AccountsState;

// Envío de un mensaje al control de las cuentas.
fn send(app: &AppHandle, message: Message) {
    if let Some(controller) = app.try_state::<Controller>() {
        controller.send(message);
    }
}

#[tauri::command]
pub fn get_accounts(app: AppHandle) -> AccountsState {
    app.try_state::<Controller>()
        .map(|controller| controller.accounts())
        .unwrap_or_default()
}

#[tauri::command]
pub fn select_account(app: AppHandle, id: String) {
    send(&app, Message::Select(id));
}

#[tauri::command]
pub fn move_account(app: AppHandle, id: String, to: usize) {
    send(&app, Message::Move(id, to));
}

#[tauri::command]
pub fn set_game_area(app: AppHandle, x: i32, y: i32, width: i32, height: i32) {
    let area = Rect {
        x,
        y,
        width,
        height,
    };
    send(&app, Message::Area(area));
}
