use windows::{
    Win32::{
        Foundation::LPARAM,
        Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR},
    },
    core::BOOL,
};

use crate::{
    application::ports::capture::CapturePort,
    domain::capture::{
        error::CaptureError,
        result::CaptureResult,
        target::{CaptureTarget, Rectangle},
    },
};

pub(crate) struct WindowsCaptureAdapter;

impl WindowsCaptureAdapter {
    pub(crate) fn new() -> Self {
        Self
    }

    fn capture_region(
        &self,
        _rectangle: &Rectangle,
    ) -> Result<CaptureResult, CaptureError> {
        todo!("Implement")
    }

    fn capture_window(
        &self,
        _window_id: &u64,
    ) -> Result<CaptureResult, CaptureError> {
        todo!("Implement")
    }

    fn capture_screen(
        &self,
        _screen_id: &u64,
    ) -> Result<CaptureResult, CaptureError> {
        let monitor = self.get_monitor(*_screen_id)?;

        let mut capture = wgc::Wgc::new_from_monitor(monitor)
            .map_err(|_| CaptureError::CaptureFailed)?
            .pixel_format(wgc::PixelFormat::RGBA8)
            .capture_cursor(false)
            .build()
            .map_err(|_| CaptureError::CaptureFailed)?;

        let frame = capture
            .next()
            .ok_or(CaptureError::EmptyCapture)?
            .map_err(|_| CaptureError::CaptureFailed)?;

        let size = frame.size().map_err(|_| CaptureError::CaptureFailed)?;

        let pixels = frame.pixels().map_err(|_| CaptureError::CaptureFailed)?;

        Ok(CaptureResult {
            width: (size.width),
            height: (size.height),
            pixels,
        })
    }

    fn get_monitor(&self, screen_id: u64) -> Result<HMONITOR, CaptureError> {
        unsafe extern "system" fn monitor_callback(
            monitor: HMONITOR,
            _hdc: HDC,
            _rect: *mut windows::Win32::Foundation::RECT,
            data: LPARAM,
        ) -> BOOL {
            let monitors = unsafe { &mut *(data.0 as *mut Vec<HMONITOR>) };
            monitors.push(monitor);

            BOOL(1)
        }

        let mut monitors: Vec<HMONITOR> = Vec::new();

        let result = unsafe {
            EnumDisplayMonitors(
                None,
                None,
                Some(monitor_callback),
                LPARAM(&mut monitors as *mut _ as isize),
            )
        };

        if !result.as_bool() {
            return Err(CaptureError::CaptureFailed);
        }

        let index = usize::try_from(screen_id)
            .map_err(|_| CaptureError::TargetNotFound)?;

        monitors.get(index).copied().ok_or(CaptureError::TargetNotFound)
    }
}

impl CapturePort for WindowsCaptureAdapter {
    fn capture(
        &self,
        target: &CaptureTarget,
    ) -> Result<CaptureResult, CaptureError> {
        match target {
            CaptureTarget::Region(rectangle) => self.capture_region(rectangle),
            CaptureTarget::Window(window_id) => self.capture_window(window_id),
            CaptureTarget::Screen(screen_id) => self.capture_screen(screen_id),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires an active Windows display and WGC session"]
    fn should_return_structurally_valid_screen_capture() {
        let capture_service = WindowsCaptureAdapter::new();

        let result = capture_service.capture(&CaptureTarget::Screen(0));

        let capture = result.expect("Screen capture failed");

        // Dimensions must be positive.
        assert!(capture.width > 0);
        assert!(capture.height > 0);

        // Pixel buffer must contain exactly 4 bytes per pixel (RGBA8).
        let expected_len = (capture.width as usize)
            .checked_mul(capture.height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            .expect("Expected buffer length overflow");

        assert_eq!(
            capture.pixels.len(),
            expected_len,
            "Invalid pixel buffer size"
        );

        assert!(
            capture.pixels.iter().any(|&pixel| pixel != 0),
            "Captured image contains only zero-valued bytes"
        );
    }
}
