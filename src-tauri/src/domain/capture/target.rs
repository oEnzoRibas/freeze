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

/// Describes a Capture Target.
///
/// # Arguments
///
/// * `target` The targeted geometry to be described.
///
/// # Example
/// ```
///     let target: CaptureTarget = CaptureTarget::Window(41);
///
///     let result: String = describe_target(&target);
///
///     assert_eq!(result, "Window: 41");
/// ```
pub(crate) fn describe_target(target: &CaptureTarget) -> String {
    match target {
        CaptureTarget::Region(rectangle) => {
            format!("Region: {}x{}", rectangle.width, rectangle.height)
        }
        CaptureTarget::Window(id) => format!("Window: {}", id),
        CaptureTarget::Screen(id) => format!("Screen: {}", id),
    }
}

/// Moves a rectangle by the specified horizontal and vertical offsets.
///
/// # Arguments
///
/// * `rectangle` - Mutable reference to the rectangle being moved.
/// * `dx` - Horizontal displacement in pixels.
/// * `dy` - Vertical displacement in pixels.
///
/// # Example
/// ```
/// let mut rectangle = Rectangle {
///     x: 100.0,
///     y: 200.0,
///     width: 500.0,
///     height: 300.0,
/// };
///
/// move_rectangle(&mut rectangle, 10.0, 5.0);
/// assert_eq!(rectangle.x, 110.0);
/// ```
pub(crate) fn move_rectangle(rectangle: &mut Rectangle, dx: f64, dy: f64) {
    rectangle.x += dx;
    rectangle.y += dy;
}

#[cfg(test)]
mod tests {

    use super::*;

    // Definition Tests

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

    // Access and modification tests

    #[test]
    fn test_move_rectangle() {
        let mut rectangle = Rectangle {
            x: 10.0,
            y: 20.0,
            width: 300.0,
            height: 400.0,
        };

        move_rectangle(&mut rectangle, 10.0, 5.0);

        assert_eq!(rectangle.x, 20.0);
        assert_eq!(rectangle.y, 25.0);
        assert_eq!(rectangle.width, 300.0);
        assert_eq!(rectangle.height, 400.0);
    }
}
