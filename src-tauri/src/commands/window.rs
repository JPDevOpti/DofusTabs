//! Comandos de ventana: abrir y cerrar la configuración.

use tauri::{AppHandle, Manager, WebviewWindow};

use crate::SETTINGS_WINDOW;

// Ventana de configuración.
fn settings_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(SETTINGS_WINDOW)
        .ok_or_else(|| "la ventana de configuración no existe".to_string())
}

#[tauri::command]
pub fn open_settings(app: AppHandle) -> Result<(), String> {
    let window = settings_window(&app)?;
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

#[tauri::command]
pub fn close_settings(app: AppHandle) -> Result<(), String> {
    settings_window(&app)?
        .hide()
        .map_err(|error| error.to_string())
}
