use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use tauri::{State, ipc::Response};

use crate::composition::capture::CaptureOrchestratorInstance;

#[tauri::command]
pub(crate) async fn capture(
    orchestrator: State<'_, CaptureOrchestratorInstance>,
) -> Result<Response, String> {
    let result =
        orchestrator.execute().await.map_err(|error| format!("{error:?}"))?;

    let image = RgbaImage::from_raw(result.width, result.height, result.pixels)
        .ok_or_else(|| "Invalid RGBA pixel buffer".to_string())?;

    let mut cursor = Cursor::new(Vec::new());

    image::DynamicImage::ImageRgba8(image)
        .write_to(&mut cursor, ImageFormat::Png)
        .map_err(|error| error.to_string())?;

    Ok(Response::new(cursor.into_inner()))
}
