use std::ffi::c_void;

use image::{RgbaImage, imageops::crop_imm};
use serde::Serialize;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        Graphics::Gdi::{EnumDisplayMonitors, HDC, HMONITOR},
        UI::WindowsAndMessaging::{
            EnumWindows, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
            GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
        },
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

#[derive(Debug, Clone, Serialize)]
pub(crate) struct ScreenInfo {
    pub(crate) id: u64,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct WindowInfo {
    pub(crate) id: u64,
    pub(crate) title: String,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) width: u32,
    pub(crate) height: u32,
}

struct MonitorEntry {
    handle: HMONITOR,
    info: ScreenInfo,
}

struct WindowEnumerationContext {
    windows: Vec<WindowInfo>,
    current_process_id: u32,
}

pub(crate) struct WindowsCaptureAdapter;

impl WindowsCaptureAdapter {
    pub(crate) fn new() -> Self {
        Self
    }

    // ------------------------------------------------------------------
    // MONITOR ENUMERATION
    // ------------------------------------------------------------------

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

        let mut monitors = Vec::new();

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

    // ------------------------------------------------------------------
    // WINDOW ENUMERATION
    // ------------------------------------------------------------------

    pub(crate) fn available_windows() -> Result<Vec<WindowInfo>, CaptureError> {
        unsafe extern "system" fn window_callback(
            hwnd: HWND,
            data: LPARAM,
        ) -> BOOL {
            let context =
                unsafe { &mut *(data.0 as *mut WindowEnumerationContext) };

            if !unsafe { IsWindowVisible(hwnd).as_bool() } {
                return BOOL(1);
            }

            if unsafe { IsIconic(hwnd).as_bool() } {
                return BOOL(1);
            }

            let mut process_id = 0u32;

            unsafe {
                GetWindowThreadProcessId(hwnd, Some(&mut process_id));
            }

            if process_id == context.current_process_id {
                return BOOL(1);
            }

            let title_length = unsafe { GetWindowTextLengthW(hwnd) };

            if title_length <= 0 {
                return BOOL(1);
            }

            let mut title_buffer = vec![0u16; title_length as usize + 1];

            let copied = unsafe { GetWindowTextW(hwnd, &mut title_buffer) };

            if copied <= 0 {
                return BOOL(1);
            }

            title_buffer.truncate(copied as usize);

            let title =
                String::from_utf16_lossy(&title_buffer).trim().to_string();

            if title.is_empty() {
                return BOOL(1);
            }

            let mut rect = RECT::default();

            if unsafe { GetWindowRect(hwnd, &mut rect) }.is_err() {
                return BOOL(1);
            }

            let width = rect.right.saturating_sub(rect.left);
            let height = rect.bottom.saturating_sub(rect.top);

            if width <= 0 || height <= 0 {
                return BOOL(1);
            }

            let id = hwnd.0 as usize as u64;

            context.windows.push(WindowInfo {
                id,
                title,
                x: rect.left,
                y: rect.top,
                width: width as u32,
                height: height as u32,
            });

            BOOL(1)
        }

        let mut context = WindowEnumerationContext {
            windows: Vec::new(),
            current_process_id: std::process::id(),
        };

        unsafe {
            EnumWindows(
                Some(window_callback),
                LPARAM(&mut context as *mut _ as isize),
            )
        }
        .map_err(|_| CaptureError::CaptureFailed)?;

        context.windows.sort_by(|a, b| {
            a.title.to_lowercase().cmp(&b.title.to_lowercase())
        });

        Ok(context.windows)
    }

    // ------------------------------------------------------------------
    // CAPTURE METHODS
    // ------------------------------------------------------------------

    fn capture_region(
        &self,
        rectangle: &Rectangle,
    ) -> Result<CaptureResult, CaptureError> {
        if !rectangle.is_valid() {
            return Err(CaptureError::CaptureFailed);
        }

        let right = rectangle.x + rectangle.width;
        let bottom = rectangle.y + rectangle.height;

        if !right.is_finite() || !bottom.is_finite() {
            return Err(CaptureError::CaptureFailed);
        }

        let left = rectangle.x.floor();
        let top = rectangle.y.floor();
        let right = right.ceil();
        let bottom = bottom.ceil();

        let monitors = Self::enumerate_monitors()?;

        // Find the monitor that contains the entire selection.
        let monitor = monitors.iter().find(|monitor| {
            let screen_left = monitor.info.x as f64;
            let screen_top = monitor.info.y as f64;
            let screen_right = screen_left + monitor.info.width as f64;
            let screen_bottom = screen_top + monitor.info.height as f64;

            left >= screen_left
                && top >= screen_top
                && right <= screen_right
                && bottom <= screen_bottom
        });

        let monitor = monitor.ok_or(CaptureError::TargetNotFound)?;

        // Convert desktop coordinates into monitor-local coordinates.
        let local_x = (left - monitor.info.x as f64) as u32;
        let local_y = (top - monitor.info.y as f64) as u32;

        let crop_width = (right - left) as u32;
        let crop_height = (bottom - top) as u32;

        if crop_width == 0 || crop_height == 0 {
            return Err(CaptureError::CaptureFailed);
        }

        println!(
            "[Capture] Region: x={}, y={}, width={}, height={}, monitor={}",
            local_x, local_y, crop_width, crop_height, monitor.info.id
        );

        // Capture the monitor containing the selection.
        let frame = Self::capture_monitor(monitor.handle)?;

        let image =
            RgbaImage::from_raw(frame.width, frame.height, frame.pixels)
                .ok_or(CaptureError::CaptureFailed)?;

        let crop_right = local_x
            .checked_add(crop_width)
            .ok_or(CaptureError::CaptureFailed)?;

        let crop_bottom = local_y
            .checked_add(crop_height)
            .ok_or(CaptureError::CaptureFailed)?;

        // Validate the crop against the actual captured frame.
        if crop_right > image.width() || crop_bottom > image.height() {
            return Err(CaptureError::TargetNotFound);
        }

        let cropped =
            crop_imm(&image, local_x, local_y, crop_width, crop_height)
                .to_image();

        Ok(CaptureResult {
            width: cropped.width(),
            height: cropped.height(),
            pixels: cropped.into_raw(),
        })
    }

    fn capture_window(
        &self,
        window_id: &u64,
    ) -> Result<CaptureResult, CaptureError> {
        let raw_handle = usize::try_from(*window_id)
            .map_err(|_| CaptureError::TargetNotFound)?;

        if raw_handle == 0 {
            return Err(CaptureError::TargetNotFound);
        }

        let hwnd = HWND(raw_handle as *mut c_void);

        if !unsafe { IsWindow(Some(hwnd)).as_bool() } {
            return Err(CaptureError::TargetNotFound);
        }

        if unsafe { IsIconic(hwnd).as_bool() } {
            return Err(CaptureError::TargetNotFound);
        }

        println!("[Capture] Capturing window HWND: {}", window_id);

        let mut capture = wgc::Wgc::new_from_hwnd(hwnd)
            .map_err(|error| {
                eprintln!("[Capture] Failed to create window capture: {error}");
                CaptureError::CaptureFailed
            })?
            .pixel_format(wgc::PixelFormat::RGBA8)
            .capture_cursor(false)
            .build()
            .map_err(|error| {
                eprintln!("[Capture] Failed to build window capture: {error}");
                CaptureError::CaptureFailed
            })?;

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

    fn capture_screen(
        &self,
        screen_id: &u64,
    ) -> Result<CaptureResult, CaptureError> {
        let monitor = self.get_monitor(*screen_id)?;

        Self::capture_monitor(monitor)
    }

    fn capture_monitor(
        monitor: HMONITOR,
    ) -> Result<CaptureResult, CaptureError> {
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
