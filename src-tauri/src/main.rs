#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{
    menu::{CheckMenuItem, MenuBuilder, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewWindow,
};

#[tauri::command]
fn cursor_local(window: WebviewWindow) -> Result<(f64, f64), String> {
    let cursor = window.cursor_position().map_err(|e| e.to_string())?;
    let origin = window.inner_position().map_err(|e| e.to_string())?;
    let scale = window.scale_factor().map_err(|e| e.to_string())?;
    Ok((
        (cursor.x - f64::from(origin.x)) / scale,
        (cursor.y - f64::from(origin.y)) / scale,
    ))
}

#[tauri::command]
fn pass_through(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(enabled)
        .map_err(|e| e.to_string())
}

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(key: i32) -> i16;
    fn ReleaseCapture() -> i32;
    fn SendMessageW(hwnd: isize, msg: u32, wparam: usize, lparam: isize) -> isize;
}

#[tauri::command]
fn drag(window: WebviewWindow) -> Result<(), String> {
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    // Run the system move loop on the window thread until the mouse is released.
    unsafe {
        if GetAsyncKeyState(1) < 0 {
            ReleaseCapture();
            SendMessageW(hwnd.0 as isize, 0x0112, 0xf012, 0);
        }
    }
    recover(&window).map_err(|e| e.to_string())
}

mod config;
use config::{zoom, Config, Store};
use std::sync::atomic::{AtomicI32, Ordering};

#[tauri::command]
fn get_config(window: WebviewWindow) -> Config {
    window.state::<Store>().get()
}

fn commit(w: &WebviewWindow, c: Config) -> tauri::Result<()> {
    w.state::<Store>().save(c.clone())?;
    w.emit("config-changed", c)
}
#[tauri::command]
fn save_lines(window: WebviewWindow, text: String) -> tauri::Result<()> {
    let mut c = get_config(window.clone());
    c.bubble_text = text.chars().take(4000).collect();
    commit(&window, c)
}

fn clamp(origin: i32, length: u32, offset: i32, pad: i32, value: i32) -> i32 {
    let min = origin + pad - offset;
    value.clamp(min, (origin + length as i32 - pad - offset).max(min))
}

fn place(w: &WebviewWindow, c: &mut Config, anchor: Option<(i32, i32)>) -> tauri::Result<()> {
    let monitor = match anchor {
        Some((x, y)) => w.monitor_from_point(x.into(), y.into())?,
        None => None,
    }
    .or(w.primary_monitor()?)
    .ok_or_else(|| std::io::Error::other("No monitor"))?;
    let dpi = monitor.scale_factor();
    let px = |n: f64| (dpi * n).round() as i32;
    let area = monitor.work_area();
    let width = px(360. * c.scale);
    let height = px(560. * c.scale);
    let (x, y) = anchor.unwrap_or((
        area.position.x + area.size.width as i32 - width - px(36.),
        area.position.y + area.size.height as i32 - height - px(24.),
    ));
    w.set_position(PhysicalPosition::new(x, y))?;
    w.set_size(PhysicalSize::new(width as u32, height as u32))?;
    let pos = reachable(w)?;
    c.position = Some((pos.x, pos.y));
    Ok(())
}
fn reachable(w: &WebviewWindow) -> tauri::Result<PhysicalPosition<i32>> {
    let p = w.outer_position()?;
    let size = w.outer_size()?;
    let Some(m) = w.current_monitor()?.or(w.primary_monitor()?) else {
        return Ok(p);
    };
    let area = m.work_area();
    let pad = (24. * m.scale_factor()).round() as i32;
    let next = PhysicalPosition::new(
        clamp(
            area.position.x,
            area.size.width,
            size.width as i32 / 2,
            pad,
            p.x,
        ),
        clamp(
            area.position.y,
            area.size.height,
            (size.height as f64 * 0.6).round() as i32,
            pad,
            p.y,
        ),
    );
    if next != p {
        w.set_position(next)?;
    }
    Ok(next)
}
fn recover(w: &WebviewWindow) -> tauri::Result<()> {
    w.state::<Store>().remember(reachable(w)?)?;
    Ok(())
}

#[tauri::command]
fn walk(window: WebviewWindow) -> tauri::Result<()> {
    if !window.is_visible()? || !window.state::<Store>().get().roam {
        return Ok(());
    }
    let Some(m) = window.current_monitor()? else {
        return Ok(());
    };
    let area = m.work_area();
    let mut pos = window.outer_position()?;
    let width = window.outer_size()?.width as i32;
    let dir = window.state::<AtomicI32>();
    if pos.x <= area.position.x - width / 4 {
        dir.store(1, Ordering::Relaxed);
    } else if pos.x >= area.position.x + area.size.width as i32 - width * 3 / 4 {
        dir.store(-1, Ordering::Relaxed);
    }
    pos.x += dir.load(Ordering::Relaxed) * (3. * m.scale_factor()).round() as i32;
    window.set_position(pos)
}

#[tauri::command]
fn popup(window: WebviewWindow) -> tauri::Result<()> {
    let c = get_config(window.clone());
    let roam = CheckMenuItem::with_id(
        &window,
        "roam",
        "空闲时自由走动",
        true,
        c.roam,
        None::<&str>,
    )?;
    let top = CheckMenuItem::with_id(
        &window,
        "top",
        "始终置顶",
        true,
        c.always_on_top,
        None::<&str>,
    )?;
    let menu = MenuBuilder::new(&window)
        .text("toggle", "隐藏")
        .text("reset", "重置位置")
        .separator()
        .text("edit", "自定义气泡文字…")
        .text("eat", "吃饭")
        .text("sleep", "睡觉（点击唤醒）")
        .item(&roam)
        .separator()
        .text("larger", "放大")
        .text("smaller", "缩小")
        .item(&top)
        .separator()
        .text("quit", "退出")
        .build()?;
    window.popup_menu(&menu)
}

fn show_pet(w: &WebviewWindow, visible: bool) -> tauri::Result<()> {
    if visible {
        w.show()?;
        w.set_focus()?;
    } else {
        w.hide()?;
    }
    w.state::<MenuItem<tauri::Wry>>().set_text(if visible {
        "隐藏笑笑"
    } else {
        "显示笑笑"
    })
}

fn action(w: &WebviewWindow, id: &str) -> tauri::Result<()> {
    let mut c = get_config(w.clone());
    match id {
        "toggle" => return show_pet(w, !w.is_visible()?),
        "edit" => {
            w.set_focus()?;
            return w.emit("edit-lines", ());
        }
        "eat" | "sleep" => return w.emit("activity", id),
        "top" => {
            c.always_on_top = !c.always_on_top;
            w.set_always_on_top(c.always_on_top)?;
        }
        "roam" => c.roam = !c.roam,
        "reset" => place(w, &mut c, None)?,
        "larger" | "smaller" => {
            let pos = w.outer_position()?;
            let size = w.outer_size()?;
            let dpi = w.scale_factor()?;
            c.scale = zoom(c.scale + if id == "larger" { 0.1 } else { -0.1 });
            let x = pos.x + size.width as i32 - (360. * c.scale * dpi).round() as i32;
            let y = pos.y + size.height as i32 - (560. * c.scale * dpi).round() as i32;
            place(w, &mut c, Some((x, y)))?;
        }
        "quit" => {
            w.app_handle().exit(0);
            return Ok(());
        }
        _ => return Ok(()),
    }
    commit(w, c)
}

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};
struct Health(Mutex<Instant>);
#[tauri::command]
fn heartbeat(window: WebviewWindow) {
    *window.state::<Health>().0.lock().unwrap() = Instant::now();
}

fn monitor_pet(w: WebviewWindow, signal: usize) {
    let layout = || {
        w.available_monitors().map(|screens| {
            screens
                .iter()
                .map(|m| (m.work_area().position, m.work_area().size, m.scale_factor()))
                .collect::<Vec<_>>()
        })
    };
    let mut displays = layout().ok();
    loop {
        if unsafe { WaitForSingleObject(signal, 5000) } == 0 {
            let _ = show_pet(&w, true);
        }
        if let Ok(now) = layout() {
            if displays.as_ref() != Some(&now) {
                let _ = recover(&w);
                displays = Some(now);
            }
        }
        let paused = !w.is_visible().unwrap_or(false) || w.is_minimized().unwrap_or(true);
        let health = w.state::<Health>();
        let mut last = health.0.lock().unwrap();
        if paused {
            *last = Instant::now();
        } else if last.elapsed() > Duration::from_secs(30) {
            *last = Instant::now();
            drop(last);
            let _ = w.set_ignore_cursor_events(false);
            let _ = w.reload();
        }
    }
}

// Auto-reset event scoped to the current Windows session.
#[link(name = "kernel32")]
extern "system" {
    fn CreateEventW(attributes: usize, manual: i32, initial: i32, name: *const u16) -> usize;
    fn GetLastError() -> u32;
    fn SetEvent(handle: usize) -> i32;
    fn WaitForSingleObject(handle: usize, ms: u32) -> u32;
}

fn main() {
    let name: Vec<u16> = "Local\\com.xiaoxiao.desktop-pet\0".encode_utf16().collect();
    let signal = unsafe { CreateEventW(0, 0, 0, name.as_ptr()) };
    if signal != 0 && unsafe { GetLastError() } == 183 {
        unsafe {
            SetEvent(signal);
        };
        return;
    }
    tauri::Builder::default()
        .setup(move |app| {
            let w = app.get_webview_window("main").unwrap();
            app.manage(Store::open(&w)?);
            app.manage(Health(Mutex::new(Instant::now())));
            app.manage(AtomicI32::new(-1));
            let mut c = get_config(w.clone());
            let pos = c.position;
            place(&w, &mut c, pos)?;
            w.set_always_on_top(c.always_on_top)?;
            w.state::<Store>().save(c)?;
            let toggle = MenuItem::with_id(app, "toggle", "隐藏笑笑", true, None::<&str>)?;
            let menu = MenuBuilder::new(app)
                .item(&toggle)
                .text("reset", "重置位置")
                .separator()
                .text("quit", "退出")
                .build()?;
            app.manage(toggle);
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("笑笑桌宠")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        if let Some(w) = tray.app_handle().get_webview_window("main") {
                            let _ = action(&w, "toggle");
                        }
                    }
                })
                .build(app)?;
            w.show()?;
            if signal != 0 {
                std::thread::spawn(move || monitor_pet(w, signal));
            }
            Ok(())
        })
        .on_menu_event(|app, event| {
            if let Some(w) = app.get_webview_window("main") {
                if let Err(e) = action(&w, event.id().as_ref()) {
                    eprintln!("{e}");
                    let _ = w.emit("settings-error", ());
                }
            }
        })
        .on_window_event(|w, e| {
            if matches!(e, tauri::WindowEvent::CloseRequested { .. }) {
                if let Ok(p) = w.outer_position() {
                    let _ = w.state::<Store>().remember(p);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            heartbeat,
            cursor_local,
            pass_through,
            drag,
            popup,
            get_config,
            save_lines,
            walk
        ])
        .build(tauri::generate_context!())
        .expect("could not start desktop pet")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { .. } = event {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = recover(&w);
                }
            }
        });
}

#[test]
fn keep_torso_on_monitor() {
    assert_eq!(clamp(-1920, 1920, 180, 24, -3000), -2076);
    assert_eq!(clamp(-1920, 1920, 180, 24, 100), -204);
    assert_eq!(clamp(0, 1080, 336, 24, 350), 350);
}
