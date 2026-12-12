#[tauri::command]
pub(crate) fn greet(name: &str) -> String {
    format!("Hello from the Rust backend, {name}")
}
