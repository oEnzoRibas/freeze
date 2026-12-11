use crate::domain::{capture::target::CaptureTarget, selection::error::SelectionError};

pub(crate) trait SelectionPort {
    async fn select(&self) -> Result<CaptureTarget, SelectionError>;
}

#[cfg(test)]
mod tests {
    use crate::domain::capture::target::Rectangle;
    use futures::executor::block_on;

    use super::*;

    struct MockSelection;

    impl SelectionPort for MockSelection {
        async fn select(&self) -> Result<CaptureTarget, SelectionError> {
            Ok(CaptureTarget::Screen(1))
        }
    }

    struct MockSelection2;

    impl SelectionPort for MockSelection2 {
        async fn select(&self) -> Result<CaptureTarget, SelectionError> {
            Ok(CaptureTarget::Region(Rectangle::new(
                10.0, 50.0, 100.0, 123.0,
            )))
        }
    }

    async fn execute_selection<T: SelectionPort>(
        selection: T,
    ) -> Result<CaptureTarget, SelectionError> {
        selection.select().await
    }

    #[test]
    fn test_mock_selection_returns_screen() {
        let selection: MockSelection = MockSelection;

        let result: Result<CaptureTarget, _> = block_on(selection.select());

        assert!(matches!(result, Ok(CaptureTarget::Screen(1))));
    }

    #[test]
    fn test_execute_selection() {
        let selection: MockSelection = MockSelection;
        let result: Result<CaptureTarget, SelectionError> = block_on(execute_selection(selection));
        assert!(matches!(result, Ok(CaptureTarget::Screen(1))));

        let selection2: MockSelection2 = MockSelection2;
        let result2: Result<CaptureTarget, SelectionError> =
            block_on(execute_selection(selection2));
        match result2 {
            Ok(CaptureTarget::Region(rectangle)) => {
                assert_eq!(rectangle.x, 10.0);
                assert_eq!(rectangle.y, 50.0);
                assert_eq!(rectangle.width, 100.0);
                assert_eq!(rectangle.height, 123.0);
            }
            _ => panic!("Expected a Region capture target"),
        }
    }
}
