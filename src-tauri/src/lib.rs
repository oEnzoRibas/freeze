use std::sync::Arc;
use tauri::Manager;

use crate::{
    adapters::driven::selection::tauri_selection_adapter::SelectionState,
    adapters::driving::tauri::commands,
    composition::capture::create_capture_orchestrator,
};

mod adapters;
mod application;
mod composition;
mod domain;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let selection_state = Arc::new(SelectionState::new());

    let setup_selection_state = Arc::clone(&selection_state);

    tauri::Builder::default()
        .setup(move |app| {
            let capture_service = create_capture_orchestrator(
                app.handle().clone(),
                setup_selection_state,
            );

            app.manage(capture_service);

            Ok(())
        })
        .manage(selection_state)
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::app::get_app_version,
            commands::greetings::greet,
            commands::selection::complete_selection,
            commands::selection::cancel_selection,
            commands::selection::selection_ready,
            commands::capture::capture,
            commands::capture::get_available_screens,
            commands::capture::get_available_windows,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
