use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use tauri::{State, ipc::Response};

use crate::{
    adapters::driven::capture::windows_capture_adapter::{
        ScreenInfo, WindowInfo, WindowsCaptureAdapter,
    },
    composition::capture::CaptureOrchestratorInstance,
    domain::capture::target::CaptureTarget,
};

fn encode_capture(
    width: u32,
    height: u32,
    pixels: Vec<u8>,
) -> Result<Response, String> {
    let image = RgbaImage::from_raw(width, height, pixels)
        .ok_or_else(|| "Invalid RGBA pixel buffer".to_string())?;

    let mut cursor = Cursor::new(Vec::new());

    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|error| error.to_string())?;

    Ok(Response::new(cursor.into_inner()))
}

#[tauri::command]
pub(crate) async fn capture(
    orchestrator: State<'_, CaptureOrchestratorInstance>,
    target: Option<CaptureTarget>,
) -> Result<Response, String> {
    println!("[Capture] capture command invoked");

    let result = orchestrator
        .execute(target)
        .await
        .map_err(|error| format!("{error:?}"))?;

    encode_capture(result.width, result.height, result.pixels)
}

#[tauri::command]
pub(crate) fn get_available_screens() -> Result<Vec<ScreenInfo>, String> {
    WindowsCaptureAdapter::available_screens()
        .map_err(|error| format!("{error:?}"))
}

#[tauri::command]
pub(crate) fn get_available_windows() -> Result<Vec<WindowInfo>, String> {
    WindowsCaptureAdapter::available_windows()
        .map_err(|error| format!("{error:?}"))
}
