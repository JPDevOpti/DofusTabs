//! Arranque de la aplicación: registra los comandos, inicia el control de las cuentas y maneja el cierre.

mod commands;
mod controller;
mod platform;
mod view;

use tauri::{App, Emitter, Manager, RunEvent, Window, WindowEvent};

use controller::{Controller, Message};

// Etiquetas de las ventanas.
pub(crate) const MAIN_WINDOW: &str = "main";
pub(crate) const SETTINGS_WINDOW: &str = "settings";
pub(crate) const CHANGELOG_WINDOW: &str = "changelog";

// Evento con las cuentas para la ventana principal.
const ACCOUNTS_EVENT: &str = "accounts-changed";

// Control de las cuentas unido al sistema de ventanas y a la interfaz.
fn start_controller(app: &App) {
    let windows = &app.config().app.windows;
    let main = windows.iter().find(|window| window.label == MAIN_WINDOW);
    let title = main.map(|window| window.title.clone()).unwrap_or_default();
    let (notifier, quitter) = (app.handle().clone(), app.handle().clone());
    let controller = Controller::start(
        platform::connect(&title),
        move |state| {
            let _ = notifier.emit_to(MAIN_WINDOW, ACCOUNTS_EVENT, state);
        },
        move || quitter.exit(0),
    );
    let shown = app.get_webview_window(MAIN_WINDOW);
    if let Some(scale) = shown.and_then(|window| window.scale_factor().ok()) {
        controller.send(Message::Scale(scale));
    }
    app.manage(controller);
}

// Cambios de la ventana principal que sigue la ventana del juego.
fn follow_main(window: &Window, event: &WindowEvent) {
    let message = match event {
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => Message::Follow,
        WindowEvent::ScaleFactorChanged { scale_factor, .. } => Message::Scale(*scale_factor),
        WindowEvent::Focused(true) => Message::Raise,
        _ => return,
    };
    if let Some(controller) = window.app_handle().try_state::<Controller>() {
        controller.send(message);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Atajo reenviado a la aplicación en marcha.
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if let Some(outcome) = platform::forward_action(&arguments) {
        if let Err(message) = outcome {
            eprintln!("dofustabs: {message}");
            std::process::exit(1);
        }
        return;
    }

    tauri::Builder::default()
        .setup(|app| {
            start_controller(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::accounts::get_accounts,
            commands::accounts::select_account,
            commands::accounts::move_account,
            commands::accounts::set_game_area,
            commands::window::open_settings,
            commands::window::close_settings,
            commands::window::fit_settings,
            commands::window::open_changelog,
            commands::window::close_changelog
        ])
        .on_window_event(|window, event| match event {
            // Cierre de ventanas.
            WindowEvent::CloseRequested { api, .. } => match window.label() {
                SETTINGS_WINDOW | CHANGELOG_WINDOW => {
                    api.prevent_close();
                    let _ = window.hide();
                }
                MAIN_WINDOW => window.app_handle().exit(0),
                _ => {}
            },
            _ if window.label() == MAIN_WINDOW => follow_main(window, event),
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("no se pudo iniciar DofusTabs")
        .run(|app, event| {
            // Salida con las ventanas del juego devueltas.
            if let RunEvent::Exit = event {
                if let Some(controller) = app.try_state::<Controller>() {
                    controller.shutdown();
                }
            }
        });
}
