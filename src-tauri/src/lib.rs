// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use infrastructure::selection::tauri_selection::SelectionState;
use std::sync::Arc;

mod application;
mod commands;
mod domain;
mod infrastructure;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let selection_state = Arc::new(SelectionState::new());

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(Arc::clone(&selection_state))
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_version,
            commands::greetings::greet,
            commands::selection::complete_selection,
            commands::selection::cancel_selection,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
