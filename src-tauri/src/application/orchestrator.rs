use crate::{
    application::ports::{capture::CapturePort, selection::SelectionPort},
    domain::{
        capture::{error::CaptureError, result::CaptureResult},
        selection::error::SelectionError,
    },
};

/// Represents the orchestrator responsible for managing the capture process.
/// This struct coordinates the selection of a capture target and the subsequent capture operation.
/// # Type Parameters
/// S: The type that implements the SelectionPort trait, responsible for selecting a capture target.
/// C: The type that implements the CapturePort trait, responsible for capturing the selected target.
///
pub(crate) struct CaptureOrchestrator<S, C>
where
    S: SelectionPort,
    C: CapturePort,
{
    selection: S,
    capture: C,
}

impl<S, C> CaptureOrchestrator<S, C>
where
    S: SelectionPort,
    C: CapturePort,
{
    pub(crate) fn new(s: S, c: C) -> Self {
        Self {
            selection: s,
            capture: c,
        }
    }

    /// Executes the capture process by selecting a target and capturing it.
    /// Returns the result of the capture or an error if the process fails.
    ///
    /// # Description
    /// This function first calls the selection port to get a capture target,
    /// and then uses the capture port to capture that target.
    ///
    /// # Arguments
    /// * `&self` - The orchestrator instance.
    ///
    /// # Returns
    /// Result<CaptureResult, CaptureError> - The result of the capture or an error.
    ///
    pub(crate) async fn execute(&self) -> Result<CaptureResult, CaptureError> {
        let target = self.selection.select().await?;
        self.capture.capture(&target)
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::{
        capture::target::CaptureTarget, selection::error::SelectionError,
    };
    use futures::executor::block_on;

    use super::*;

    struct MockSelection;

    impl SelectionPort for MockSelection {
        async fn select(&self) -> Result<CaptureTarget, SelectionError> {
            Ok(CaptureTarget::Screen(1))
        }
    }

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
    fn test_orchestrator_integration() {
        let orchestrator = CaptureOrchestrator::new(MockSelection, MockCapture);
        let result = block_on(orchestrator.execute());
        assert!(result.is_ok());

        let capture = result.unwrap();

        assert_eq!(capture.width, 1920);
        assert_eq!(capture.height, 1080)
    }

    struct FailingCapture;

    impl CapturePort for FailingCapture {
        fn capture(
            &self,
            _target: &CaptureTarget,
        ) -> Result<CaptureResult, CaptureError> {
            Err(CaptureError::CaptureFailed)
        }
    }

    #[test]
    fn test_orchestrator_failed_capture() {
        let orchestrator =
            CaptureOrchestrator::new(MockSelection, FailingCapture);

        let result = block_on(orchestrator.execute());

        assert!(result.is_err());

        assert!(matches!(result, Err(CaptureError::CaptureFailed)))
    }
}
