use crate::{
    application::ports::{capture::CapturePort, selection::SelectionPort},
    domain::capture::{
        error::CaptureError, result::CaptureResult, target::CaptureTarget,
    },
};

/// Coordinates target selection and capture execution.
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
    pub(crate) fn new(selection: S, capture: C) -> Self {
        Self {
            selection,
            capture,
        }
    }

    /// Executes a capture.
    ///
    /// When a target is provided, it is captured directly.
    /// Otherwise, the selection port is used to obtain a target.
    pub(crate) async fn execute(
        &self,
        target: Option<CaptureTarget>,
    ) -> Result<CaptureResult, CaptureError> {
        let target = match target {
            Some(target) => target,
            None => self.selection.select().await?,
        };

        self.capture.capture(&target)
    }
}

#[cfg(test)]
mod tests {
    use futures::executor::block_on;

    use crate::{
        application::ports::{capture::CapturePort, selection::SelectionPort},
        domain::{
            capture::{
                error::CaptureError, result::CaptureResult,
                target::CaptureTarget,
            },
            selection::error::SelectionError,
        },
    };

    use super::CaptureOrchestrator;

    struct MockSelection;

    impl SelectionPort for MockSelection {
        async fn select(&self) -> Result<CaptureTarget, SelectionError> {
            Ok(CaptureTarget::Screen(1))
        }
    }

    struct FailingSelection;

    impl SelectionPort for FailingSelection {
        async fn select(&self) -> Result<CaptureTarget, SelectionError> {
            Err(SelectionError::Cancelled)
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
    fn should_capture_target_returned_by_selection() {
        let orchestrator = CaptureOrchestrator::new(MockSelection, MockCapture);

        let result = block_on(orchestrator.execute(None));

        assert!(result.is_ok());

        let capture = result.unwrap();

        assert_eq!(capture.width, 1920);
        assert_eq!(capture.height, 1080);
    }

    #[test]
    fn should_capture_provided_target_without_selection() {
        let orchestrator =
            CaptureOrchestrator::new(FailingSelection, MockCapture);

        let result =
            block_on(orchestrator.execute(Some(CaptureTarget::Screen(0))));

        assert!(result.is_ok());

        let capture = result.unwrap();

        assert_eq!(capture.width, 1920);
        assert_eq!(capture.height, 1080);
    }

    #[test]
    fn should_propagate_selection_errors() {
        let orchestrator =
            CaptureOrchestrator::new(FailingSelection, MockCapture);

        let result = block_on(orchestrator.execute(None));

        // Não pressupõe uma variante específica de CaptureError.
        assert!(result.is_err());
    }

    #[test]
    fn should_propagate_capture_errors() {
        let orchestrator =
            CaptureOrchestrator::new(MockSelection, FailingCapture);

        let result = block_on(orchestrator.execute(None));

        assert!(matches!(result, Err(CaptureError::CaptureFailed)));
    }
}
