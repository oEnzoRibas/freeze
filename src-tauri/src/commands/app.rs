#[tauri::command]
pub(crate) fn get_app_version() -> String {
    format!("v{}", env!("CARGO_PKG_VERSION"))
}
