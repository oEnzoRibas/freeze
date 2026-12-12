use std::io::Cursor;

use image::{ImageFormat, RgbaImage};
use tauri::{State, ipc::Response};

use crate::{
    composition::capture::CaptureOrchestratorInstance,
    domain::capture::{result::CaptureResult, target::CaptureTarget},
};

fn encode_capture(result: CaptureResult) -> Result<Response, String> {
    let image = RgbaImage::from_raw(result.width, result.height, result.pixels)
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

    encode_capture(result)
}
