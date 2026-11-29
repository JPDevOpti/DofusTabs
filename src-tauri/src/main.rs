//! Punto de entrada del ejecutable.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    dofustabs_lib::run()
}
