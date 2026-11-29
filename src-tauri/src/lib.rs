//! Arranque de la aplicación: registra los comandos y maneja el cierre de las ventanas.

mod commands;

use tauri::{Manager, WindowEvent};

// Etiquetas de las ventanas.
pub(crate) const MAIN_WINDOW: &str = "main";
pub(crate) const SETTINGS_WINDOW: &str = "settings";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::window::open_settings,
            commands::window::close_settings,
            commands::window::fit_settings
        ])
        .on_window_event(|window, event| {
            // Cierre de ventanas.
            if let WindowEvent::CloseRequested { api, .. } = event {
                match window.label() {
                    SETTINGS_WINDOW => {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                    MAIN_WINDOW => window.app_handle().exit(0),
                    _ => {}
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar DofusTabs");
}
