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

pub(crate) fn describe_target(target: &CaptureTarget) -> String {
    match target {
        CaptureTarget::Region(rectangle) => {
            format!("Region: {}x{}", rectangle.width, rectangle.height)
        }
        CaptureTarget::Window(id) => format!("Window: {}", id),
        CaptureTarget::Screen(id) => format!("Screen: {}", id),
    }
}

#[cfg(test)]
mod tests {
    use std::process::id;

    use super::*;

    #[test]
    fn test_describe_region() {
        let target = CaptureTarget::Region(Rectangle {
            x: (100.0),
            y: (300.0),
            width: (500.0),
            height: (300.0),
        });

        let result = describe_target(&target);

        assert_eq!(result, "Region: 500x300");
    }

    #[test]
    fn test_describe_window() {
        let target: CaptureTarget = CaptureTarget::Window(41);

        let result: String = describe_target(&target);

        assert_eq!(result, "Window: 41");
    }

    #[test]
    fn test_describe_screen() {
        let target: CaptureTarget = CaptureTarget::Screen(4);

        let result: String = describe_target(&target);

        assert_eq!(result, "Screen: 4");
    }
}
