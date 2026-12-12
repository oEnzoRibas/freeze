use windows::{
    Win32::{
        Foundation::{LPARAM, RECT},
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

#[derive(Debug, Clone, serde::Serialize)]
pub(crate) struct ScreenInfo {
    pub(crate) id: u64,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

struct MonitorEntry {
    handle: HMONITOR,
    info: ScreenInfo,
}

pub(crate) struct WindowsCaptureAdapter;

impl WindowsCaptureAdapter {
    pub(crate) fn new() -> Self {
        Self
    }

    fn enumerate_monitors() -> Result<Vec<MonitorEntry>, CaptureError> {
        unsafe extern "system" fn monitor_callback(
            monitor: HMONITOR,
            _hdc: HDC,
            rect: *mut RECT,
            data: LPARAM,
        ) -> BOOL {
            let monitors = unsafe { &mut *(data.0 as *mut Vec<MonitorEntry>) };

            let id = monitors.len() as u64;

            let (x, y, width, height) = match unsafe { rect.as_ref() } {
                Some(rect) => (
                    rect.left,
                    rect.top,
                    rect.right.saturating_sub(rect.left).max(0) as u32,
                    rect.bottom.saturating_sub(rect.top).max(0) as u32,
                ),
                None => (0, 0, 0, 0),
            };

            monitors.push(MonitorEntry {
                handle: monitor,
                info: ScreenInfo {
                    id,
                    x,
                    y,
                    width,
                    height,
                },
            });

            BOOL(1)
        }

        let mut monitors: Vec<MonitorEntry> = Vec::new();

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

        Ok(monitors)
    }

    pub(crate) fn available_screens() -> Result<Vec<ScreenInfo>, CaptureError> {
        let monitors = Self::enumerate_monitors()?;

        Ok(monitors.into_iter().map(|monitor| monitor.info).collect())
    }

    fn capture_region(
        &self,
        _rectangle: &Rectangle,
    ) -> Result<CaptureResult, CaptureError> {
        Err(CaptureError::CaptureFailed)
    }

    fn capture_window(
        &self,
        _window_id: &u64,
    ) -> Result<CaptureResult, CaptureError> {
        Err(CaptureError::CaptureFailed)
    }

    fn capture_screen(
        &self,
        screen_id: &u64,
    ) -> Result<CaptureResult, CaptureError> {
        let monitor = self.get_monitor(*screen_id)?;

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
            width: size.width,
            height: size.height,
            pixels,
        })
    }

    fn get_monitor(&self, screen_id: u64) -> Result<HMONITOR, CaptureError> {
        let index = usize::try_from(screen_id)
            .map_err(|_| CaptureError::TargetNotFound)?;

        Self::enumerate_monitors()?
            .get(index)
            .map(|monitor| monitor.handle)
            .ok_or(CaptureError::TargetNotFound)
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

        assert!(capture.width > 0);
        assert!(capture.height > 0);

        let expected_len = (capture.width as usize)
            .checked_mul(capture.height as usize)
            .and_then(|pixels| pixels.checked_mul(4))
            .expect("Expected buffer length overflow");

        assert_eq!(capture.pixels.len(), expected_len);

        assert!(
            capture.pixels.iter().any(|&pixel| pixel != 0),
            "Captured image contains only zero-valued bytes"
        );
    }

    #[test]
    #[ignore = "Requires an active Windows display"]
    fn should_enumerate_available_screens() {
        let screens = WindowsCaptureAdapter::available_screens().unwrap();

        assert!(!screens.is_empty());

        for (index, screen) in screens.iter().enumerate() {
            assert_eq!(screen.id, index as u64);
            assert!(screen.width > 0);
            assert!(screen.height > 0);
        }
    }
}
