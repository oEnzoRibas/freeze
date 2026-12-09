use crate::{
    application::ports::{capture::CapturePort, selection::SelectionPort},
    domain::capture::{error::CaptureError, result::CaptureResult},
};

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

    pub(crate) fn execute(&self) -> Result<CaptureResult, CaptureError> {
        let target = self.selection.select();
        self.capture.capture(&target)
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::capture::target::CaptureTarget;

    use super::*;

    struct MockSelection;

    impl SelectionPort for MockSelection {
        fn select(&self) -> CaptureTarget {
            CaptureTarget::Screen(1)
        }
    }

    struct MockCapture;

    impl CapturePort for MockCapture {
        fn capture(&self, target: &CaptureTarget) -> Result<CaptureResult, CaptureError> {
            match target {
                CaptureTarget::Screen(_) => Ok(CaptureResult {
                    width: 1920.0,
                    height: 1080.0,
                }),
                _ => Err(CaptureError::CaptureFailed),
            }
        }
    }

    #[test]
    fn test_orchestrator_integration() {
        let capture = MockCapture;
        let selection = MockSelection;
        let orchestrator = CaptureOrchestrator::new(selection, capture);
        let result = orchestrator.execute();
        assert!(result.is_ok())
    }

    struct FailingCapture;

    impl CapturePort for FailingCapture {
        fn capture(&self, _target: &CaptureTarget) -> Result<CaptureResult, CaptureError> {
            Err(CaptureError::CaptureFailed)
        }
    }

    #[test]
    fn test_orchestrator_integration_failing_capture() {
        let capture = FailingCapture;
        let selection = MockSelection;
        let orchestrator = CaptureOrchestrator::new(selection, capture);
        let result = orchestrator.execute();
        assert!(result.is_err())
    }
}
