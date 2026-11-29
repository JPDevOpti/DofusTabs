//! Comandos de ventana: abrir, cerrar y ajustar la configuración.

use tauri::{AppHandle, LogicalSize, Manager, WebviewWindow};

use crate::SETTINGS_WINDOW;

// Medidas de la ventana de configuración.
const SETTINGS_WIDTH: f64 = 640.0;
const SETTINGS_MIN_HEIGHT: f64 = 240.0;
const SETTINGS_MAX_HEIGHT: f64 = 900.0;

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

#[tauri::command]
pub fn fit_settings(app: AppHandle, height: f64) -> Result<(), String> {
    let window = settings_window(&app)?;
    let height = height.clamp(SETTINGS_MIN_HEIGHT, SETTINGS_MAX_HEIGHT);
    let size = LogicalSize::new(SETTINGS_WIDTH, height);
    window
        .set_min_size(Some(size))
        .map_err(|error| error.to_string())?;
    window
        .set_max_size(Some(size))
        .map_err(|error| error.to_string())?;
    window.set_size(size).map_err(|error| error.to_string())
}
