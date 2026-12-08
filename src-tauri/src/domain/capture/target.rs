use tauri::Window;

use crate::domain::capture::target::{self, CaptureTarget::Screen};

pub(crate) struct Rectangle {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

pub(crate) enum CaptureTarget {
    Region(Rectangle),
    Window(u64),
    Screen(u64),
}

pub(crate) fn describe_target(target: CaptureTarget) -> String {
    match target {
        CaptureTarget::Region(rectangle) => format!("Region: {}:{}", rectangle.x, rectangle.y),
        CaptureTarget::Window(id) => format!("Window: {}", id),
        CaptureTarget::Screen(id) => format!("Screen: {}", id),
    }
}
