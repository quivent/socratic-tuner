// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    #[cfg(feature = "tauri-app")]
    gemma_studio_lib::run();

    #[cfg(not(feature = "tauri-app"))]
    eprintln!("The Tauri desktop app requires the 'tauri-app' feature. Use the default features or run: cargo run --features tauri-app");
}
