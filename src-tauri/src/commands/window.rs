//! Comandos de ventana: abrir y cerrar las ventanas secundarias y ajustar la configuración.

use tauri::{AppHandle, LogicalSize, Manager, WebviewWindow};

use crate::{CHANGELOG_WINDOW, SETTINGS_WINDOW};

// Medidas de la ventana de configuración.
const SETTINGS_WIDTH: f64 = 640.0;
const SETTINGS_MIN_HEIGHT: f64 = 240.0;
const SETTINGS_MAX_HEIGHT: f64 = 900.0;

// Ventana por etiqueta.
fn find_window(app: &AppHandle, label: &str) -> Result<WebviewWindow, String> {
    app.get_webview_window(label)
        .ok_or_else(|| format!("la ventana {label} no existe"))
}

// Muestra una ventana y le da el foco.
fn show_window(app: &AppHandle, label: &str) -> Result<(), String> {
    let window = find_window(app, label)?;
    window.show().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
}

// Oculta una ventana.
fn hide_window(app: &AppHandle, label: &str) -> Result<(), String> {
    find_window(app, label)?
        .hide()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn open_settings(app: AppHandle) -> Result<(), String> {
    show_window(&app, SETTINGS_WINDOW)
}

#[tauri::command]
pub fn close_settings(app: AppHandle) -> Result<(), String> {
    hide_window(&app, SETTINGS_WINDOW)
}

#[tauri::command]
pub fn open_changelog(app: AppHandle) -> Result<(), String> {
    show_window(&app, CHANGELOG_WINDOW)
}

#[tauri::command]
pub fn close_changelog(app: AppHandle) -> Result<(), String> {
    hide_window(&app, CHANGELOG_WINDOW)
}

#[tauri::command]
pub fn fit_settings(app: AppHandle, height: f64) -> Result<(), String> {
    let window = find_window(&app, SETTINGS_WINDOW)?;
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
