use crate::domain::capture::target::CaptureTarget;

pub(crate) trait SelectionPort {
    fn select(&self) -> CaptureTarget;
}

#[cfg(test)]
mod tests {
    use crate::domain::capture::target::Rectangle;

    use super::*;

    struct MockSelection;

    impl SelectionPort for MockSelection {
        fn select(&self) -> CaptureTarget {
            CaptureTarget::Screen(1)
        }
    }

    struct MockSelection2;

    impl SelectionPort for MockSelection2 {
        fn select(&self) -> CaptureTarget {
            CaptureTarget::Region(Rectangle::new(10.0, 50.0, 100.0, 123.0))
        }
    }

    #[test]
    fn test_mock_selection_returns_screen() {
        let selection = MockSelection;

        let target = selection.select();

        assert!(matches!(target, CaptureTarget::Screen(1)))
    }

    fn execute_selection<T: SelectionPort>(selection: T) -> CaptureTarget {
        selection.select()
    }

    #[test]
    fn test_execute_selection() {
        let selection = MockSelection;
        let target = execute_selection(selection);
        assert!(matches!(target, CaptureTarget::Screen(1)));

        let selection2 = MockSelection2;
        let target2 = execute_selection(selection2);
        assert!(matches!(
            target2,
            CaptureTarget::Region(Rectangle {
                x: 10.0,
                y: 50.0,
                width: 100.0,
                height: 123.0
            })
        ))
    }
}
