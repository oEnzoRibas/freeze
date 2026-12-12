use crate::domain::capture::{
    error::CaptureError, result::CaptureResult, target::CaptureTarget,
};

pub(crate) trait CapturePort {
    fn capture(
        &self,
        target: &CaptureTarget,
    ) -> Result<CaptureResult, CaptureError>;
}

#[cfg(test)]
mod tests {
    use crate::infrastructure::capture::windows_capture::WindowsCapture;

    use super::*;

    struct MockCapture;

    impl CapturePort for MockCapture {
        fn capture(
            &self,
            target: &CaptureTarget,
        ) -> Result<CaptureResult, CaptureError> {
            match target {
                CaptureTarget::Screen(_) => Ok(CaptureResult {
                    width: 1920,
                    height: 1080,
                    pixels: Vec::new(),
                }),
                _ => Err(CaptureError::CaptureFailed),
            }
        }
    }

    #[test]
    fn test_mock_capture_screen() {
        let capture = MockCapture;
        let target = CaptureTarget::Screen(1);

        let result = capture.capture(&target);

        assert!(matches!(
            result,
            Ok(CaptureResult {
                width: 1920,
                height: 1080,
                ..
            })
        ));
    }
}
