#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod audio;
mod config;
mod motion;
mod pet;
mod tray;
mod voice;
mod wardrobe;
mod window;
slint::include_modules!();

use app::Event;
use slint::winit_030::WinitWindowAccessor;
use slint::{winit_030::winit::platform::windows::WindowAttributesExtWindows, ComponentHandle};

fn main() {
    if let Err(e) = run() {
        window::error(&e.to_string());
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let Some(instance) = window::Instance::acquire()? else {
        return Ok(());
    };
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .with_winit_window_attributes_hook(|a| a.with_skip_taskbar(true))
        .select()?;
    let ui = PetWindow::new()?;
    let dpi = unsafe { windows_sys::Win32::UI::HiDpi::GetDpiForSystem() } as f64 / 96.;
    let settings = SettingsWindow::new()?;
    settings.on_preview(|draft| preview_line(&draft).into());
    let (tx, rx) = std::sync::mpsc::channel();
    let press = tx.clone();
    ui.on_press(move || {
        let _ = press.send(Event::Press(window::cursor()));
    });
    let release = tx.clone();
    ui.on_release_pointer(move || {
        let _ = release.send(Event::Release(window::cursor()));
    });
    let cancel = tx.clone();
    ui.on_cancel_pointer(move || {
        let _ = cancel.send(Event::Release(None));
    });
    let menu = tx.clone();
    ui.on_menu(move || {
        let _ = menu.send(Event::Popup);
    });
    let close = tx.clone();
    let wardrobe = WardrobeWindow::new()?;
    let choose = tx.clone();
    wardrobe.on_select(move |action, index| {
        let _ = choose.send(Event::Select(action.to_string(), index as usize));
    });
    let apply = tx.clone();
    wardrobe.on_finish(move |save| {
        let _ = apply.send(Event::Dress(save));
    });
    let dismiss = tx.clone();
    wardrobe.window().on_close_requested(move || {
        let _ = dismiss.send(Event::Dress(false));
        slint::CloseRequestResponse::KeepWindowShown
    });
    settings.window().on_close_requested(move || {
        let _ = close.send(Event::Finish(false));
        slint::CloseRequestResponse::KeepWindowShown
    });
    settings.on_finish(move |save| {
        let _ = tx.send(Event::Finish(save));
    });
    let mut state = app::App::new(&ui, settings, wardrobe, instance, dpi)?;
    ui.show()?;
    let timer = std::rc::Rc::new(slint::Timer::default());
    let interval_timer = std::rc::Rc::downgrade(&timer);
    let weak = ui.as_weak();
    timer.start(
        slint::TimerMode::Repeated,
        state.tick_interval(),
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.window().with_winit_window(|w| state.tick(w, &ui, &rx));
                if let Some(timer) = interval_timer.upgrade() {
                    let interval = state.tick_interval();
                    if timer.interval() != interval {
                        timer.set_interval(interval);
                    }
                }
            }
        },
    );
    slint::run_event_loop()?;
    Ok(())
}

fn preview_line(draft: &str) -> &str {
    draft
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("你好呀，我是笑笑！")
}

#[test]
fn preview_uses_first_nonempty_line() {
    assert_eq!(preview_line("  \r\n 早呀！ \n晚安"), "早呀！");
    assert_eq!(preview_line(" \n "), "你好呀，我是笑笑！");
}
