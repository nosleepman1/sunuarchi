//! Point d'entrée exécutable de l'application Desktop SunuArchi (Tauri v2).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    sunuarchi_desktop_lib::run();
}
