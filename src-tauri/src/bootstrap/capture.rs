use std::sync::Arc;

use crate::{
    application::orchestrator::CaptureOrchestrator,
    infrastructure::selection::tauri_selection::{
        SelectionState, TauriSelection,
    },
};

#[cfg(target_os = "windows")]
use crate::infrastructure::capture::windows_capture::WindowsCapture;

#[cfg(target_os = "windows")]
pub(crate) type CaptureService =
    CaptureOrchestrator<TauriSelection, WindowsCapture>;

#[cfg(target_os = "windows")]
pub(crate) fn create_capture_service(
    app_handle: tauri::AppHandle,
    selection_state: Arc<SelectionState>,
) -> CaptureService {
    let selection = TauriSelection::new(selection_state, app_handle);
    let capture = WindowsCapture::new();

    CaptureOrchestrator::new(selection, capture)
}

// TODO: Implementar o adaptador de captura para macOS.
// #[cfg(target_os = "macos")]
// pub(crate) type CaptureService = CaptureOrchestrator<TauriSelection, MacOSCapture>;

// TODO: Implementar o adaptador de captura para Linux.
// #[cfg(target_os = "linux")]
// pub(crate) type CaptureService = CaptureOrchestrator<TauriSelection, LinuxCapture>;

// TODO: Implementar tratamento para plataformas não suportadas.
