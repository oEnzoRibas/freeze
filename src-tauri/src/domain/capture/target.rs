use serde::Deserialize;

/// Represents a rectangle with coordinates and dimensions.
#[derive(Debug, Deserialize)]
pub(crate) struct Rectangle {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl Rectangle {
    /// Creates a new `Rectangle` instance with the specified coordinates and dimensions.
    ///
    pub(crate) fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Calculates the area of the rectangle.
    ///
    /// The area is calculated as `width * height`.
    ///
    /// # Examples
    ///
    /// ```text
    /// use freeze_lib::domain::capture::target::Rectangle;
    ///
    /// let rectangle = Rectangle::new(10.0, 20.0, 3.0, 4.0);
    /// assert_eq!(rectangle.area(), 12.0);
    /// ```
    pub(crate) fn area(&self) -> f64 {
        self.width * self.height
    }

    pub(crate) fn move_by(&mut self, dx: f64, dy: f64) {
        self.x += dx;
        self.y += dy;
    }

    pub(crate) fn is_valid(&self) -> bool {
        self.width > 0.0
            && self.height > 0.0
            && self.width.is_finite()
            && self.height.is_finite()
            && self.x.is_finite()
            && self.y.is_finite()
    }
}

/// Represents a capture target, which can be a region, window, or screen.
#[derive(Debug, Deserialize)]
pub(crate) enum CaptureTarget {
    Region(Rectangle),
    Window(u64),
    Screen(u64),
}

/// Describes a capture target.
/// The description varies based on the type of target:
/// - For a `Region`, it returns a string in the format "Region: {width}x{height}".
/// - For a `Window`, it returns a string in the format "Window: {id}".
/// - For a `Screen`, it returns a string in the format "Screen: {id}".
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

    use super::*;

    // Rectangle Tests

    #[test]
    fn test_move_rectangle() {
        let mut rectangle = Rectangle::new(10.0, 20.0, 300.0, 400.0);

        rectangle.move_by(10.0, 5.0);

        assert_eq!(rectangle.x, 20.0);
        assert_eq!(rectangle.y, 25.0);
        assert_eq!(rectangle.width, 300.0);
        assert_eq!(rectangle.height, 400.0);
    }

    #[test]
    fn test_rectangle_area() {
        let rectangle = Rectangle::new(10.0, 20.0, 3.0, 4.0);

        assert_eq!(rectangle.area(), 12.0);
    }

    #[test]
    fn test_valid_rectangle() {
        let rectangle = Rectangle::new(100.0, 200.0, 500.0, 300.0);
        assert!(rectangle.is_valid());
    }

    #[test]
    fn test_invalid_zero_width() {
        let rectangle = Rectangle::new(100.0, 200.0, 0.0, 300.0);
        assert!(!rectangle.is_valid());
    }

    #[test]
    fn test_invalid_negative_height() {
        let rectangle = Rectangle::new(100.0, 200.0, 500.0, -300.0);
        assert!(!rectangle.is_valid());
    }

    #[test]
    fn test_invalid_infinite_coordinate() {
        let rectangle = Rectangle::new(f64::INFINITY, 200.0, 500.0, 300.0);
        assert!(!rectangle.is_valid());
    }

    #[test]
    fn test_invalid_nan_width() {
        let rectangle = Rectangle::new(100.0, 200.0, f64::NAN, 300.0);
        assert!(!rectangle.is_valid());
    }

    // Describe Region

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
