use std::sync::Arc;

use tauri::State;

use crate::{
    adapters::driven::selection::tauri_selection_adapter::SelectionState,
    domain::{
        capture::target::CaptureTarget, selection::error::SelectionError,
    },
};

#[tauri::command]
pub(crate) fn complete_selection(
    state: State<'_, Arc<SelectionState>>,
    target: CaptureTarget,
) -> Result<(), String> {
    match &target {
        CaptureTarget::Region(rectangle) => {
            if !rectangle.is_valid() {
                return Err("Invalid Rectangle".to_string());
            }
        }
        CaptureTarget::Window(_) | CaptureTarget::Screen(_) => {}
    }

    state.complete(target).map_err(|error| format!("{error:?}"))
}

#[tauri::command]
pub(crate) fn cancel_selection(
    state: State<'_, Arc<SelectionState>>,
) -> Result<(), String> {
    println!("[Selection] cancel_selection command received");

    state.cancel().map_err(|error| {
        eprintln!("[Selection] Cancellation error: {error:?}");
        format!("{error:?}")
    })?;

    println!("[Selection] Cancellation command completed");

    Ok(())
}

#[tauri::command]
pub(crate) fn selection_ready(
    state: State<'_, Arc<SelectionState>>,
) -> Result<(), String> {
    state.mark_ready().map_err(|error| format!("{error:?}"))
}
