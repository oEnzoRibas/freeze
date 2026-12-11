/// Represents the result of a capture operation, including the width and height of the captured area.
/// This struct is used to convey the dimensions of the captured content, which can be useful for further processing or display purposes.
///
/// width (f64): The width of the captured area in pixels.
/// height (f64): The height of the captured area in pixels.
///
/// # Examples
/// ```text
/// use freeze_lib::domain::capture::result::CaptureResult;
///
/// let result = CaptureResult::new(100.0, 200.0);
/// assert_eq!(result.width, 100.0);
/// assert_eq!(result.height, 200.0);
/// ```
pub(crate) struct CaptureResult {
    pub(crate) width: f64,
    pub(crate) height: f64,
}
