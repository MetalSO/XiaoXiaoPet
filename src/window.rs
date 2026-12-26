use slint::winit_030::winit::{
    dpi::PhysicalPosition,
    raw_window_handle::{HasWindowHandle, RawWindowHandle},
    window::Window,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::Threading::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub type Point = (i32, i32);

pub fn hwnd(w: &Window) -> HWND {
    let RawWindowHandle::Win32(handle) = w.window_handle().unwrap().as_raw() else {
        unreachable!()
    };
    handle.hwnd.get() as HWND
}

pub fn cursor() -> Option<Point> {
    let mut p = POINT::default();
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}
pub fn pressed() -> bool {
    unsafe {
        let primary = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
            VK_RBUTTON
        } else {
            VK_LBUTTON
        };
        GetAsyncKeyState(primary as i32) < 0
    }
}

pub fn position(w: &Window) -> Option<Point> {
    let pos = w.outer_position().ok()?;
    Some((pos.x, pos.y))
}
pub fn move_to(w: &Window, (x, y): Point) {
    w.set_outer_position(PhysicalPosition::new(x, y));
}

fn monitor_info(p: Point) -> Option<(RECT, HMONITOR)> {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: p.0, y: p.1 }, MONITOR_DEFAULTTONEAREST);
        if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
            return None;
        }
        Some((info.rcWork, monitor))
    }
}
pub fn work_area(p: Point) -> Option<RECT> {
    monitor_info(p).map(|(area, _)| area)
}

pub struct Ledge(HWND);
impl Ledge {
    // Only the geometry of a normal, visible top-level window is needed.
    pub fn find(w: &Window) -> Option<Self> {
        unsafe {
            let mut handle = GetTopWindow(std::ptr::null_mut());
            for _ in 0..256 {
                if handle.is_null() {
                    break;
                }
                let ledge = Self(handle);
                if handle != hwnd(w) && ledge.seat(w).is_some() {
                    return Some(ledge);
                }
                handle = GetWindow(handle, GW_HWNDNEXT);
            }
        }
        None
    }
    pub fn seat(&self, w: &Window) -> Option<Point> {
        let mut rect = RECT::default();
        let mut process = 0;
        unsafe {
            GetWindowThreadProcessId(self.0, &mut process);
            if process == std::process::id()
                || IsWindowVisible(self.0) == 0
                || IsIconic(self.0) != 0
                || GetWindowLongW(self.0, GWL_STYLE) as u32 & WS_CAPTION != WS_CAPTION
                || GetWindowRect(self.0, &mut rect) == 0
            {
                return None;
            }
        }
        let size = w.inner_size();
        let (width, height) = (size.width as i32, size.height as i32);
        let center = (rect.left + rect.right) / 2;
        let area = work_area(position(w).map(|(x, y)| (x + width / 2, y + height / 2))?)?;
        let top = rect.top - height + (18. * w.scale_factor()).round() as i32;
        if rect.right - rect.left < width / 2
            || center < area.left + width / 4
            || center > area.right - width / 4
            || top + height / 2 < area.top
            || rect.top >= area.bottom - 40
        {
            return None;
        }
        Some((center - width / 2, top))
    }
}
fn clamp(origin: i32, end: i32, offset: i32, pad: i32, value: i32) -> i32 {
    let min = origin + pad - offset;
    value.clamp(min, (end - pad - offset).max(min))
}

// Leave the torso reachable even if a monitor was disconnected since the last run.
pub fn place(w: &Window, anchor: Option<Point>, scale: f64) -> Option<Point> {
    let p = placement(w, anchor, scale)?;
    if position(w) != Some(p) {
        move_to(w, p);
    }
    Some(p)
}

pub fn placement(w: &Window, anchor: Option<Point>, scale: f64) -> Option<Point> {
    use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
    let initial = w.scale_factor() * scale;
    let probe = anchor
        .map(|(x, y)| {
            (
                x.saturating_add((180. * initial).round() as i32),
                y.saturating_add((336. * initial).round() as i32),
            )
        })
        .unwrap_or_default();
    let (area, monitor) = monitor_info(probe)?;
    let (mut horizontal, mut vertical) = (0, 0);
    let dpi =
        if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut horizontal, &mut vertical) }
            == 0
            && horizontal > 0
        {
            horizontal as f64 / 96.
        } else {
            w.scale_factor()
        };
    let px = |n: f64| (n * dpi).round() as i32;
    let (width, height) = (px(360. * scale), px(560. * scale));
    let (dx, dy) = (width / 2, height * 3 / 5);
    let (x, y) = anchor.unwrap_or((area.right - width - px(36.), area.bottom - height - px(24.)));
    let p = (
        clamp(area.left, area.right, dx, px(24.), x),
        clamp(area.top, area.bottom, dy, px(24.), y),
    );
    Some(p)
}

pub struct Instance(HANDLE);
impl Instance {
    pub fn acquire() -> std::io::Result<Option<Self>> {
        let name: Vec<_> = "Local\\com.xiaoxiao.desktop-pet\0".encode_utf16().collect();
        unsafe {
            let event = CreateEventW(std::ptr::null(), 0, 0, name.as_ptr());
            if event.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let exists = GetLastError() == ERROR_ALREADY_EXISTS;
            let instance = Self(event);
            if exists {
                if SetEvent(event) == 0 {
                    return Err(std::io::Error::last_os_error());
                }
                return Ok(None);
            }
            Ok(Some(instance))
        }
    }
    pub fn signalled(&self) -> bool {
        unsafe { WaitForSingleObject(self.0, 0) == WAIT_OBJECT_0 }
    }
}
impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub fn error(message: &str) {
    let text: Vec<_> = message.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            windows_sys::w!("笑笑桌宠"),
            MB_ICONERROR,
        );
    }
}

#[test]
fn keep_torso_on_monitor() {
    assert_eq!(clamp(-1920, 0, 180, 24, -3000), -2076);
    assert_eq!(clamp(-1920, 0, 180, 24, 100), -204);
    assert_eq!(clamp(0, 1080, 336, 24, 350), 350);
}
