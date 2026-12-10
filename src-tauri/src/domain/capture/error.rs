/// Represents errors that can occur during the capture process.
pub(crate) enum CaptureError {
    TargetNotFound,
    PermissionDenied,
    CaptureFailed,
    EmptyCapture,
}
