use crate::{
    config::{zoom, Config, Store},
    pet::{Activity, Pet},
    tray::Tray,
    window::{self, Instance, Point},
    PetWindow,
};
use slint::winit_030::winit::window::Window;
use std::time::Instant;

pub enum Event {
    Press(Point),
    Popup,
    Finish(bool),
}
struct Press {
    cursor: Point,
    origin: Point,
    drag: Option<f32>,
}

pub struct App {
    store: Store,
    config: Config,
    pet: Pet,
    tray: Tray,
    instance: Instance,
    start: Instant,
    press: Option<Press>,
    visible: bool,
    interactive: bool,
    line_end: f32,
    next_walk: f32,
    next_idle: f32,
    last_step: f32,
    direction: i32,
    next_check: f32,
}

fn random() -> usize {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(0) as usize
}

impl App {
    pub fn new(
        ui: &PetWindow,
        instance: Instance,
        dpi: f64,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let store = Store::open(dpi)?;
        let config = store.get();
        ui.set_zoom(config.scale as f32);
        ui.set_pinned(config.always_on_top);
        Ok(Self {
            store,
            config,
            pet: Pet::load()?,
            tray: Tray::new()?,
            instance,
            start: Instant::now(),
            press: None,
            visible: true,
            interactive: true,
            line_end: 0.,
            next_walk: 30.,
            next_idle: 8.,
            last_step: 0.,
            direction: -1,
            next_check: 0.,
        })
    }
    fn save(&mut self, w: &Window) {
        self.config.position = Some(window::position(w));
        if let Err(e) = self.store.save(self.config.clone()) {
            window::error(&format!("保存设置失败：{e}"))
        }
    }
    fn speak(&mut self, ui: &PetWindow, t: f32, line: Option<&str>) {
        let line = line
            .map(str::to_owned)
            .unwrap_or_else(|| self.pet.line(&self.config.bubble_text, random()));
        ui.set_line(line.into());
        self.line_end = t + 3.2;
    }
    fn show(&mut self, w: &Window, ui: &PetWindow, visible: bool, t: f32) {
        self.visible = visible;
        self.tray.show(w, visible);
        self.next_walk = t + 30.;
        self.press = None;
        ui.set_line("".into());
    }
    fn action(&mut self, w: &Window, ui: &PetWindow, id: &str, t: f32) {
        self.next_walk = t + 30.;
        match id {
            "toggle" => return self.show(w, ui, !self.visible, t),
            "quit" => {
                self.save(w);
                let _ = slint::quit_event_loop();
                return;
            }
            "reset" => {
                window::place(w, None, self.config.scale);
                self.show(w, ui, true, t);
            }
            "edit" => {
                ui.set_draft(self.config.bubble_text.clone().into());
                ui.set_editing(true);
                w.focus_window();
                return;
            }
            "eat" | "sleep" => {
                self.pet.click = f32::NEG_INFINITY;
                self.pet.activity = if id == "eat" {
                    Activity::Eat(t + 4.2)
                } else {
                    Activity::Sleep
                };
                self.speak(
                    ui,
                    t,
                    Some(if id == "eat" {
                        "🍚 开饭啦！"
                    } else {
                        "💤 晚安……"
                    }),
                );
                return;
            }
            "roam" => self.config.roam = !self.config.roam,
            "top" => {
                self.config.always_on_top = !self.config.always_on_top;
                ui.set_pinned(self.config.always_on_top);
            }
            "larger" | "smaller" => {
                let old = self.config.scale;
                self.config.scale = zoom(old + if id == "larger" { 0.1 } else { -0.1 });
                let delta = (old - self.config.scale) * w.scale_factor();
                let (x, y) = window::position(w);
                ui.set_zoom(self.config.scale as f32);
                window::place(
                    w,
                    Some((
                        x + (360. * delta).round() as i32,
                        y + (560. * delta).round() as i32,
                    )),
                    self.config.scale,
                );
            }
            _ => return,
        }
        self.save(w);
    }
    fn pointer(&mut self, w: &Window, ui: &PetWindow, t: f32, cursor: Point) {
        let Some(p) = &mut self.press else { return };
        let dx = cursor.0 - p.cursor.0;
        let dy = cursor.1 - p.cursor.1;
        if p.drag.is_none() && (dx as f64).hypot(dy as f64) > 6. * w.scale_factor() {
            p.drag = Some(t);
            self.pet.idle_start = f32::NEG_INFINITY;
            self.pet.click = f32::NEG_INFINITY;
        }
        if p.drag.is_some() {
            window::move_to(w, (p.origin.0 + dx, p.origin.1 + dy));
        }
        if window::pressed() {
            return;
        }
        if p.drag.is_some() {
            window::place(w, Some(window::position(w)), self.config.scale);
            self.save(w);
        } else {
            self.pet.click = t;
            self.pet.idle_start = f32::NEG_INFINITY;
            self.speak(ui, t, None);
        }
        self.press = None;
        self.next_walk = t + 30.;
    }

    pub fn tick(&mut self, w: &Window, ui: &PetWindow, events: &std::sync::mpsc::Receiver<Event>) {
        let t = self.start.elapsed().as_secs_f32();
        if self.next_check == 0. {
            window::place(w, self.config.position, self.config.scale);
            self.save(w);
            self.next_check = t + 5.;
        }
        if self.instance.signalled() {
            self.show(w, ui, true, t);
        }
        while let Some(id) = self.tray.event() {
            self.action(w, ui, &id, t);
        }
        if !self.visible {
            return;
        }
        for event in events.try_iter() {
            self.next_walk = t + 30.;
            match event {
                Event::Press(cursor) => {
                    self.pet.activity = Activity::Idle;
                    self.press = Some(Press {
                        cursor,
                        origin: window::position(w),
                        drag: None,
                    });
                }
                Event::Popup => self.tray.popup(w, &self.config),
                Event::Finish(save) => {
                    if save {
                        self.config.bubble_text =
                            ui.get_draft().trim().chars().take(4000).collect();
                        self.save(w);
                    }
                    ui.set_editing(false);
                }
            }
        }
        let cursor = window::cursor();
        self.pointer(w, ui, t, cursor);
        if t >= self.line_end && !ui.get_line().is_empty() {
            ui.set_line("".into());
        }
        if matches!(self.pet.activity, Activity::Eat(end) if t >= end) {
            self.pet.activity = Activity::Idle;
            self.next_walk = t + 30.;
        }
        let free = !ui.get_editing() && self.press.is_none() && self.pet.activity == Activity::Idle;
        let walking = free && self.config.roam && t >= self.next_walk;
        let dpi = w.scale_factor() as f32;
        let size = w.inner_size();
        let mut pos = window::position(w);
        if t >= self.next_check && self.press.is_none() {
            pos = window::place(w, Some(pos), self.config.scale);
            self.next_check = t + 5.;
        }
        let (mut x, y) = pos;
        let width = size.width as i32;
        let height = size.height as i32;
        let area = window::work_area((x + width / 2, y + height / 2));
        if walking && t - self.last_step >= 0.05 {
            if x <= area.left - width / 4 {
                self.direction = 1;
            }
            if x >= area.right - width * 3 / 4 {
                self.direction = -1;
            }
            x += self.direction * (3. * dpi).round() as i32;
            window::move_to(w, (x, y));
            self.last_step = t;
            if t - self.next_walk >= 3.5 {
                self.next_walk = t + 5. + (random() % 7) as f32;
            }
        }
        if free && !walking && !self.pet.clicking(t) && t >= self.next_idle {
            self.pet.idle(t, random());
            self.next_idle = t + 9. + (random() % 7) as f32;
            if self.pet.idle == "talk" {
                self.speak(ui, t, None);
            }
        }
        let gaps = [
            x - area.left,
            area.right - x - width,
            y - area.top,
            area.bottom - y - height,
        ]
        .map(|n| n as f32 / dpi);
        let local = ((cursor.0 - x) as f32 / dpi, (cursor.1 - y) as f32 / dpi);
        let drag = self
            .press
            .as_ref()
            .and_then(|p| p.drag)
            .map(|start| t - start);
        let hit = self.pet.render(ui, t, drag, walking, gaps, local);
        let interactive = ui.get_editing() || self.press.is_some() || hit;
        if interactive != self.interactive && w.set_cursor_hittest(interactive).is_ok() {
            self.interactive = interactive;
        }
    }
}
