/// Represents errors that can occur during the capture process.
#[derive(Debug)]
pub(crate) enum CaptureError {
    TargetNotFound,
    PermissionDenied,
    CaptureFailed,
    EmptyCapture,
    SelectionFailed,
}

use crate::domain::selection::error::SelectionError;

impl From<SelectionError> for CaptureError {
    fn from(_: SelectionError) -> Self {
        Self::SelectionFailed
    }
}
