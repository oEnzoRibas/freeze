use std::sync::Arc;

use crate::{
    adapters::driven::selection::tauri_selection_adapter::{
        SelectionState, TauriSelectionAdapter,
    },
    application::use_cases::capture_orchestrator::CaptureOrchestrator,
};

#[cfg(target_os = "windows")]
use crate::adapters::driven::capture::windows_capture_adapter::WindowsCaptureAdapter;

#[cfg(target_os = "windows")]
pub(crate) type CaptureOrchestratorInstance =
    CaptureOrchestrator<TauriSelectionAdapter, WindowsCaptureAdapter>;

#[cfg(target_os = "windows")]
pub(crate) fn create_capture_orchestrator(
    app_handle: tauri::AppHandle,
    selection_state: Arc<SelectionState>,
) -> CaptureOrchestratorInstance {
    let selection = TauriSelectionAdapter::new(selection_state, app_handle);
    let capture = WindowsCaptureAdapter::new();

    CaptureOrchestrator::new(selection, capture)
}

// TODO: Implementar o adaptador de captura para macOS.
// #[cfg(target_os = "macos")]
// pub(crate) type CaptureOrchestratorInstance  = CaptureOrchestrator<TauriSelectionAdapter, MacOSCaptureAdapter>;

// TODO: Implementar o adaptador de captura para Linux.
// #[cfg(target_os = "linux")]
// pub(crate) type CaptureOrchestratorInstance  = CaptureOrchestrator<TauriSelectionAdapter, LinuxCaptureAdapter>;

// TODO: Implementar tratamento para plataformas não suportadas.
