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

pub fn cursor() -> Point {
    let mut p = POINT::default();
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}
pub fn pressed() -> bool {
    unsafe { GetAsyncKeyState(VK_LBUTTON as i32) < 0 }
}

pub fn position(w: &Window) -> Point {
    let pos = w.outer_position().unwrap_or_default();
    (pos.x, pos.y)
}
pub fn move_to(w: &Window, (x, y): Point) {
    w.set_outer_position(PhysicalPosition::new(x, y));
}

pub fn work_area(p: Point) -> RECT {
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: p.0, y: p.1 }, MONITOR_DEFAULTTONEAREST);
        GetMonitorInfoW(monitor, &mut info);
    }
    info.rcWork
}

fn clamp(origin: i32, end: i32, offset: i32, pad: i32, value: i32) -> i32 {
    let min = origin + pad - offset;
    value.clamp(min, (end - pad - offset).max(min))
}

// Leave the torso reachable even if a monitor was disconnected since the last run.
pub fn place(w: &Window, anchor: Option<Point>, scale: f64) -> Point {
    let dpi = w.scale_factor();
    let px = |n: f64| (n * dpi).round() as i32;
    let (width, height) = (px(360. * scale), px(560. * scale));
    let (dx, dy) = (width / 2, height * 3 / 5);
    let area = work_area(
        anchor
            .map(|(x, y)| (x.saturating_add(dx), y.saturating_add(dy)))
            .unwrap_or_default(),
    );
    let (x, y) = anchor.unwrap_or((area.right - width - px(36.), area.bottom - height - px(24.)));
    let p = (
        clamp(area.left, area.right, dx, px(24.), x),
        clamp(area.top, area.bottom, dy, px(24.), y),
    );
    if anchor != Some(p) || position(w) != p {
        move_to(w, p);
    }
    p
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
                SetEvent(event);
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
