use crate::{
    config::{zoom, Config, Store},
    pet::{Activity, Pet},
    tray::Tray,
    voice::{Effect, Voice},
    window::{self, Instance, Point},
    PetWindow,
};
use slint::winit_030::winit::window::Window;
use std::time::Instant;

pub enum Event {
    Press(Option<Point>),
    Release(Option<Point>),
    Popup,
    Finish(bool),
}
struct Press {
    cursor: Point,
    origin: Point,
    drag: Option<f64>,
    released_at: Option<f64>,
}

impl Press {
    fn update(&mut self, cursor: Point, dpi: f64, t: f64) -> Option<Point> {
        let dx = cursor.0.saturating_sub(self.cursor.0);
        let dy = cursor.1.saturating_sub(self.cursor.1);
        if self.drag.is_none() && (dx as f64).hypot(dy as f64) <= 6. * dpi {
            return None;
        }
        self.drag.get_or_insert(t);
        Some((
            self.origin.0.saturating_add(dx),
            self.origin.1.saturating_add(dy),
        ))
    }
}
#[test]
fn drag_threshold_scales_and_stays_latched() {
    let mut p = Press {
        cursor: (0, 0),
        origin: (-200, 20),
        drag: None,
        released_at: None,
    };
    assert_eq!(p.update((12, 0), 2., 1.), None);
    assert_eq!(p.update((13, 0), 2., 2.), Some((-187, 20)));
    assert_eq!(p.update((0, 0), 2., 3.), Some((-200, 20)));
    assert_eq!(p.drag, Some(2.));
}

pub struct App {
    voice: Option<Voice>,
    audio: crate::audio::Player,
    store: Store,
    config: Config,
    pet: Pet,
    tray: Tray,
    instance: Instance,
    start: Instant,
    press: Option<Press>,
    resume_draft: bool,
    visible: bool,
    interactive: bool,
    line_end: f64,
    walk: crate::motion::Walk,
    editor_origin: Option<Point>,
    next_idle: f64,
    next_check: f64,
}

fn random() -> usize {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(0) as usize
}

impl App {
    fn apply_style(ui: &PetWindow, config: &Config) {
        ui.set_bubble_size(config.bubble_size as f32);
        ui.set_bubble_color(config.bubble_color);
        ui.set_font_color(config.font_color);
    }

    pub fn new(
        ui: &PetWindow,
        instance: Instance,
        dpi: f64,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let store = Store::open(dpi)?;
        let config = store.get();
        ui.set_text_limit(crate::config::MAX_TEXT_CHARS as i32);
        ui.set_zoom(config.scale as f32);
        ui.set_pinned(config.always_on_top);
        Self::apply_style(ui, &config);
        Ok(Self {
            voice: None,
            tray: Tray::new(&config)?,
            audio: Default::default(),
            store,
            config,
            pet: Pet::load()?,
            instance,
            start: Instant::now(),
            press: None,
            resume_draft: false,
            visible: true,
            interactive: true,
            line_end: 0.,
            walk: Default::default(),
            editor_origin: None,
            next_idle: 8.,
            next_check: 0.,
        })
    }
    fn save(&mut self, w: &Window) {
        if let Some(pos) = self.editor_origin.or_else(|| window::position(w)) {
            self.config.position = Some(pos);
        }
        if let Err(e) = self.store.save(self.config.clone()) {
            window::error(&format!("保存设置失败：{e}"))
        }
    }
    fn speak(&mut self, ui: &PetWindow, t: f64, line: Option<&str>) {
        let line = line
            .map(str::to_owned)
            .unwrap_or_else(|| self.pet.line(&self.config.bubble_text, random()));
        ui.set_line(line.into());
        self.line_end = t + 3.2;
    }
    fn close_editor(&mut self, w: &Window, ui: &PetWindow) {
        Self::apply_style(ui, &self.config);
        ui.set_editing(false);
        if let Some(origin) = self.editor_origin.take() {
            window::place(w, Some(origin), self.config.scale);
        }
    }
    fn show(&mut self, w: &Window, ui: &PetWindow, visible: bool, t: f64) {
        self.finish_press(w);
        self.visible = visible;
        if !visible {
            self.voice = None;
            ui.set_voice_status("".into());
        }
        self.tray.show(w, visible);
        self.walk.defer(t);
        self.next_idle = t + 8.;
        if !visible && ui.get_editing() {
            if !ui.get_styling() {
                self.resume_draft = true;
            }
            self.close_editor(w, ui);
        }
        ui.set_line("".into());
    }
    fn action(&mut self, w: &Window, ui: &PetWindow, id: &str, t: f64) {
        self.walk.defer(t);
        match id {
            "toggle" => return self.show(w, ui, !self.visible, t),
            "quit" => {
                self.save(w);
                let _ = slint::quit_event_loop();
                return;
            }
            "reset" => {
                let reset = window::place(w, None, self.config.scale);
                if ui.get_editing() {
                    self.editor_origin = reset;
                    window::fit_editor(w);
                }
                self.show(w, ui, true, t);
            }
            "edit" | "style" => {
                ui.set_styling(id == "style");
                if id == "edit" {
                    if !self.resume_draft {
                        ui.set_draft(self.config.bubble_text.clone().into());
                    }
                    self.resume_draft = false;
                }
                self.editor_origin = window::position(w);
                window::fit_editor(w);
                ui.set_editing(true);
                w.focus_window();
                return;
            }
            "eat" | "sleep" => {
                self.pet.click = f64::NEG_INFINITY;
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
            "music" => self.config.music = !self.config.music,
            "mimic" => {
                self.config.mimic = !self.config.mimic;
                self.tray.sync_voice(&self.config);
            }
            "bath" | "swim" | "sing" | "dance" => {
                self.pet.cancel_idle();
                self.pet.click = f64::NEG_INFINITY;
                if id == "dance" {
                    self.audio.stop();
                    self.pet.activity = Activity::Dance(t);
                    ui.set_line("".into());
                    return;
                }
                let (activity, line) = match id {
                    "bath" => (Activity::Bath(t), "泡泡浴时间！"),
                    "swim" => (Activity::Swim(t), "扑通！看我游一圈～"),
                    _ => {
                        self.audio.stop();
                        (Activity::Sing(t), "♪ 起来，饥寒交迫的奴隶！")
                    }
                };
                self.pet.activity = activity;
                self.speak(ui, t, Some(line));
                return;
            }
            "roam" => self.config.roam = !self.config.roam,
            "top" => {
                self.config.always_on_top = !self.config.always_on_top;
                ui.set_pinned(self.config.always_on_top);
            }
            "larger" | "smaller" | "actual" => {
                let old = self.config.scale;
                self.config.scale = match id {
                    "actual" => 1.,
                    "larger" => zoom(old + 0.1),
                    _ => zoom(old - 0.1),
                };
                let Some((x, y)) = window::position(w) else {
                    self.config.scale = old;
                    return;
                };
                ui.set_zoom(self.config.scale as f32);
                window::place(
                    w,
                    Some(crate::motion::resized_origin(
                        (x, y),
                        w.scale_factor(),
                        old,
                        self.config.scale,
                    )),
                    self.config.scale,
                );
            }
            _ => {
                let Some((effect, _, _)) = Effect::MENU.into_iter().find(|(_, key, _)| *key == id)
                else {
                    return;
                };
                self.config.voice = effect;
                self.tray.sync_voice(&self.config);
            }
        }
        self.save(w);
    }
    fn update_voice(&mut self, w: &Window, ui: &PetWindow) {
        let enabled = self.config.mimic && !ui.get_editing() && self.pet.activity == Activity::Idle;
        if !enabled
            || self
                .voice
                .as_ref()
                .is_some_and(|v| v.effect != self.config.voice)
        {
            self.voice = None;
        }
        if enabled {
            self.audio.stop();
            let voice = self
                .voice
                .get_or_insert_with(|| Voice::start(self.config.voice));
            if !voice.poll() {
                self.voice = None;
                self.config.mimic = false;
                self.tray.sync_voice(&self.config);
                self.save(w);
                window::error("学说话已关闭，请检查默认麦克风、麦克风权限和播放设备。");
            }
        }
        self.pet.voice = self.voice.as_ref().map(|v| v.current).unwrap_or_default();
        let label = self.pet.voice.label();
        if ui.get_voice_status().as_str() != label {
            ui.set_voice_status(label.into());
            ui.set_voice_busy(self.pet.voice.busy());
        }
    }
    fn finish_press(&mut self, w: &Window) {
        if self.press.take().is_some_and(|p| p.drag.is_some()) {
            if let Some(pos) = window::position(w) {
                if window::place(w, Some(pos), self.config.scale).is_some() {
                    self.save(w);
                }
            }
        }
    }
    fn pointer(&mut self, w: &Window, ui: &PetWindow, t: f64, cursor: Point, released: bool) {
        let Some(p) = &mut self.press else { return };
        let was_dragging = p.drag.is_some();
        let target = p.update(cursor, w.scale_factor(), t);
        if !was_dragging && target.is_some() {
            self.pet.cancel_idle();
            self.pet.click = f64::NEG_INFINITY;
        }
        if target.is_some()
            && matches!(
                self.pet.activity,
                Activity::Sing(_) | Activity::Bath(_) | Activity::Swim(_) | Activity::Dance(_)
            )
        {
            self.pet.activity = Activity::Idle;
            ui.set_line("".into());
        }
        if let Some(target) = target {
            window::move_to(w, target);
        }
        if !released {
            return;
        }
        if p.drag.is_some() {
            self.finish_press(w);
        } else {
            self.pet.activity = Activity::Idle;
            self.pet.click = t;
            self.next_idle = t + 8.;
            self.pet.cancel_idle();
            self.speak(ui, t, None);
        }
        self.press = None;
        self.walk.defer(t);
    }

    pub fn tick_interval(&self) -> std::time::Duration {
        std::time::Duration::from_millis(if self.visible { 25 } else { 125 })
    }

    pub fn tick(&mut self, w: &Window, ui: &PetWindow, events: &std::sync::mpsc::Receiver<Event>) {
        let t = self.start.elapsed().as_secs_f64();
        if self.next_check == 0. {
            if window::place(w, self.config.position, self.config.scale).is_none() {
                return;
            }
            self.save(w);
            self.next_check = t + 5.;
        }
        if !self.visible {
            events.try_iter().for_each(drop);
        }
        if self.instance.signalled() {
            self.show(w, ui, true, t);
        }
        while let Some(id) = self.tray.event() {
            self.action(w, ui, &id, t);
            if !self.visible {
                events.try_iter().for_each(drop);
            }
        }
        if !self.visible {
            self.audio.stop();
            if matches!(self.pet.activity, Activity::Sing(_) | Activity::Dance(_)) {
                self.pet.activity = Activity::Idle;
            }
            return;
        }
        for event in events.try_iter() {
            self.walk.defer(t);
            match event {
                Event::Press(cursor) if !ui.get_editing() => {
                    self.press = cursor
                        .zip(window::position(w))
                        .map(|(cursor, origin)| Press {
                            cursor,
                            origin,
                            drag: None,
                            released_at: None,
                        });
                }
                Event::Release(Some(cursor)) => self.pointer(w, ui, t, cursor, true),
                Event::Release(None) => self.finish_press(w),
                Event::Popup if !ui.get_editing() => {
                    self.finish_press(w);
                    self.tray.popup(w, &self.config);
                }
                Event::Finish(save) if ui.get_editing() => {
                    if save {
                        let mut updated = self.config.clone();
                        updated.position = self.editor_origin.or(updated.position);
                        if ui.get_styling() {
                            updated.bubble_size = ui.get_bubble_size().round() as i32;
                            updated.bubble_color = ui.get_bubble_color();
                            updated.font_color = ui.get_font_color();
                        } else {
                            let draft = ui.get_draft();
                            if draft.chars().count() > crate::config::MAX_TEXT_CHARS {
                                window::error("台词最多 4000 字，请缩短后再保存。");
                                continue;
                            }
                            updated.bubble_text = draft.trim().into();
                        }
                        if let Err(e) = self.store.save(updated.clone()) {
                            window::error(&format!("保存设置失败：{e}"));
                            continue;
                        }
                        self.config = updated;
                    }
                    self.close_editor(w, ui);
                    self.next_idle = t + 8.;
                }
                _ => (),
            }
        }
        let cursor = window::cursor();
        if cursor.is_none() {
            self.finish_press(w);
        }
        if let (Some(press), Some(cursor)) = (&mut self.press, cursor) {
            // The OS may report button-up before Slint dispatches the release event.
            if window::pressed() && press.released_at.is_none() {
                self.pointer(w, ui, t, cursor, false);
            } else if t - *press.released_at.get_or_insert(t) > 0.15 {
                self.finish_press(w);
            }
        }
        if t >= self.line_end && !ui.get_line().is_empty() {
            ui.set_line("".into());
        }
        let done = match self.pet.activity {
            Activity::Eat(end) => t >= end,
            Activity::Dance(start) => t - start >= crate::pet::dance::DURATION,
            Activity::Bath(start) | Activity::Swim(start) => t - start >= 8.,
            Activity::Sing(start) => {
                let age = t - start;
                let line = if age < 4. {
                    "♪ 起来，饥寒交迫的奴隶！"
                } else if age < 8. {
                    "♪ 起来，全世界受苦的人！"
                } else if age < 12. {
                    "♪ 满腔的热血已经沸腾"
                } else {
                    "♪ 要为真理而斗争！"
                };
                ui.set_line(line.into());
                self.line_end = start + 16.;
                age >= 16.
            }
            _ => false,
        };
        if done {
            ui.set_line("".into());
            self.pet.activity = Activity::Idle;
            self.walk.defer(t);
        }
        self.update_voice(w, ui);
        self.audio
            .update(self.config.music && self.voice.is_none(), self.pet.activity);
        let Some(cursor) = cursor else { return };
        let free = !self.pet.voice.busy()
            && !ui.get_editing()
            && self.press.is_none()
            && self.pet.activity == Activity::Idle;
        let walking = self.walk.active(t, free && self.config.roam, random);
        let dpi = w.scale_factor() as f32;
        let size = w.inner_size();
        let Some(mut pos) = window::position(w) else {
            return;
        };
        if t >= self.next_check && self.press.is_none() {
            if ui.get_editing() {
                window::fit_editor(w);
                pos = window::position(w).unwrap_or(pos);
            } else {
                pos = window::place(w, Some(pos), self.config.scale).unwrap_or(pos);
            }
            self.next_check = t + 5.;
        }
        let (mut x, y) = pos;
        let width = size.width as i32;
        let height = size.height as i32;
        let Some(area) = window::work_area((x + width / 2, y + height / 2)) else {
            return;
        };
        if walking {
            let next = self.walk.step(
                t,
                dpi.into(),
                x,
                area.left - width / 4,
                area.right - width * 3 / 4,
            );
            if next != x {
                x = next;
                window::move_to(w, (x, y));
            }
        }
        if free && !walking && !self.pet.clicking(t) && t >= self.next_idle {
            self.pet.idle(t, random());
            self.next_idle = t + 9. + (random() % 7) as f64;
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
            .map(|start| (t - start) as f32);
        let hit = self.pet.render(ui, t, drag, walking, gaps, local);
        let interactive = ui.get_editing() || self.press.is_some() || hit;
        if interactive != self.interactive && w.set_cursor_hittest(interactive).is_ok() {
            self.interactive = interactive;
        }
    }
}
