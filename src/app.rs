use crate::{
    config::{zoom, Config, Store},
    pet::{style::Stance, Activity, Pet},
    tray::Tray,
    voice::{Effect, Voice},
    window::{self, Instance, Point},
    PetWindow, SettingsWindow,
};
use slint::winit_030::winit::platform::windows::WindowExtWindows;
use slint::{
    winit_030::{winit::window::Window, WinitWindowAccessor},
    ComponentHandle,
};
use std::time::Instant;

pub enum Event {
    Press(Option<Point>),
    Release(Option<Point>),
    Popup,
    Finish(bool),
    Select(String, usize),
    Dress(bool),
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

enum Interaction {
    Follow(f64),
    Drop { start: f64, origin: i32 },
    Perch(window::Ledge),
}
pub struct App {
    interaction: Option<Interaction>,
    last_tick: f64,
    voice: Option<Voice>,
    audio: crate::audio::Player,
    store: Store,
    config: Config,
    pet: Pet,
    tray: Tray,
    instance: Instance,
    start: Instant,
    press: Option<Press>,
    settings: SettingsWindow,
    wardrobe: crate::wardrobe::Wardrobe,
    resume_wardrobe: bool,
    resume_settings: bool,
    visible: bool,
    interactive: bool,
    line_end: f64,
    walk: crate::motion::Walk,
    next_idle: f64,
    quiet_since: f64,
    last_cursor: Option<Point>,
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
        settings: SettingsWindow,
        wardrobe: crate::WardrobeWindow,
        instance: Instance,
        dpi: f64,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let store = Store::open(dpi)?;
        let config = store.get();
        settings.set_text_limit(crate::config::MAX_TEXT_CHARS as i32);
        ui.set_zoom(config.scale as f32);
        ui.set_pinned(config.always_on_top);
        Self::apply_style(ui, &config);
        let mut pet = Pet::load()?;
        pet.dress(config.look);
        Ok(Self {
            interaction: None,
            last_tick: 0.,
            voice: None,
            tray: Tray::new(&config)?,
            audio: Default::default(),
            store,
            config,
            pet,
            instance,
            start: Instant::now(),
            press: None,
            settings,
            wardrobe: crate::wardrobe::Wardrobe::new(wardrobe),
            resume_wardrobe: false,
            resume_settings: false,
            visible: true,
            interactive: true,
            line_end: 0.,
            walk: Default::default(),
            next_idle: 8.,
            quiet_since: 0.,
            last_cursor: None,
            next_check: 0.,
        })
    }
    fn save(&mut self, w: &Window) {
        if let Some(pos) = window::position(w) {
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
    fn open_settings(&self) {
        let panel = &self.settings;
        if !panel.window().is_visible() && !self.resume_settings {
            let c = &self.config;
            panel.set_draft(c.bubble_text.clone().into());
            panel.set_bubble_size(c.bubble_size as f32);
            panel.set_bubble_color(c.bubble_color);
            panel.set_font_color(c.font_color);
            panel.set_pet_size((c.scale * 100.).round() as f32);
            panel.set_music(c.music);
            panel.set_roam(c.roam);
            panel.set_pinned(c.always_on_top);
            panel.set_reset_position(false);
        }
        if !panel.window().is_visible() {
            if let Err(e) = panel.show() {
                window::error(&format!("打开设置失败：{e}"));
                return;
            }
        }
        panel.window().with_winit_window(|w| {
            w.set_skip_taskbar(false);
            w.set_minimized(false);
            w.focus_window();
        });
    }

    fn open_wardrobe(&mut self) {
        if !self.wardrobe.panel.window().is_visible() && !self.resume_wardrobe {
            self.wardrobe.begin(&self.config);
        }
        let panel = &self.wardrobe.panel;
        if let Err(e) = panel.show() {
            window::error(&format!("打开衣柜失败：{e}"));
            return;
        }
        panel.window().with_winit_window(|w| {
            w.set_skip_taskbar(false);
            w.set_minimized(false);
            w.focus_window();
        });
    }
    fn editing(&self) -> bool {
        self.wardrobe.panel.window().is_visible() || self.settings.window().is_visible()
    }
    fn save_settings(&mut self, w: &Window, ui: &PetWindow) -> Result<(), String> {
        let panel = &self.settings;
        let draft = panel.get_draft();
        if draft.chars().count() > crate::config::MAX_TEXT_CHARS {
            return Err("台词最多 4000 字，请缩短后再保存。".into());
        }
        let scale = zoom(panel.get_pet_size() as f64 / 100.);
        let anchor = if panel.get_reset_position() {
            None
        } else {
            let origin = window::position(w).ok_or("无法获取桌宠位置")?;
            Some(crate::motion::resized_origin(
                origin,
                w.scale_factor(),
                self.config.scale,
                scale,
            ))
        };
        let pos = window::placement(w, anchor, scale).ok_or("无法获取屏幕工作区")?;
        let updated = Config {
            bubble_text: draft.trim().into(),
            bubble_size: panel.get_bubble_size().round() as i32,
            bubble_color: panel.get_bubble_color(),
            font_color: panel.get_font_color(),
            music: panel.get_music(),
            roam: panel.get_roam(),
            always_on_top: panel.get_pinned(),
            position: Some(pos),
            scale,
            ..self.config.clone()
        };
        self.store
            .save(updated.clone())
            .map_err(|e| format!("保存设置失败：{e}"))?;
        self.config = updated;
        Self::apply_style(ui, &self.config);
        ui.set_zoom(scale as f32);
        ui.set_pinned(self.config.always_on_top);
        window::move_to(w, pos);
        Ok(())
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
        if !visible {
            if self.settings.window().is_visible() {
                self.resume_settings = self.settings.hide().is_ok();
            }
            if self.wardrobe.panel.window().is_visible() {
                self.resume_wardrobe = self.wardrobe.panel.hide().is_ok();
            }
        } else {
            if self.resume_settings {
                self.open_settings();
                self.resume_settings = false;
            }
            if self.resume_wardrobe {
                self.open_wardrobe();
                self.resume_wardrobe = false;
            }
        }
        ui.set_line("".into());
    }
    fn action(&mut self, w: &Window, ui: &PetWindow, id: &str, t: f64) {
        self.walk.defer(t);
        self.quiet_since = t;
        self.interaction = None;
        match id {
            "follow" | "fall" | "perch" => {
                let Some((_, origin)) = window::position(w) else {
                    return;
                };
                self.pet.cancel_idle();
                self.pet.activity = Activity::Idle;
                self.pet.click = f64::NEG_INFINITY;
                self.next_idle = t + 12.;
                ui.set_line("".into());
                self.interaction = match id {
                    "follow" => Some(Interaction::Follow(t + 10.)),
                    "fall" => Some(Interaction::Drop { start: t, origin }),
                    _ => {
                        if let Some(ledge) = window::Ledge::find(w) {
                            self.pet.activity = Activity::Rest(Stance::Sit);
                            Some(Interaction::Perch(ledge))
                        } else {
                            self.speak(ui, t, Some("把一个窗口往下挪，给我留个座吧！"));
                            None
                        }
                    }
                };
                return;
            }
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
            "wardrobe" | "settings" => {
                if !self.visible {
                    self.show(w, ui, true, t);
                }
                if id == "wardrobe" {
                    return self.open_wardrobe();
                }
                return self.open_settings();
            }
            "auto" | "stand" | "side" | "sit" | "lie" => {
                self.pet.cancel_idle();
                self.pet.click = f64::NEG_INFINITY;
                self.pet.activity = match id {
                    "stand" => Activity::Rest(Stance::Stand),
                    "side" => Activity::Rest(Stance::Side),
                    "sit" => Activity::Rest(Stance::Sit),
                    "lie" => Activity::Rest(Stance::Lie),
                    _ => Activity::Idle,
                };
                self.next_idle = t + 8.;
                ui.set_line("".into());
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
        let enabled = self.config.mimic && !self.editing() && self.pet.activity == Activity::Idle;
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
            self.pet.react(t, random());
            self.next_idle = t + 8.;
            self.speak(ui, t, None);
        }
        self.press = None;
        self.quiet_since = t;
        self.walk.defer(t);
    }

    pub fn tick_interval(&self) -> std::time::Duration {
        std::time::Duration::from_millis(if self.visible { 25 } else { 125 })
    }

    pub fn tick(&mut self, w: &Window, ui: &PetWindow, events: &std::sync::mpsc::Receiver<Event>) {
        let t = self.start.elapsed().as_secs_f64();
        let dt = (t - std::mem::replace(&mut self.last_tick, t)).min(0.1);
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
                Event::Press(cursor) => {
                    self.interaction = None;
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
                Event::Popup => {
                    self.finish_press(w);
                    self.tray.popup(w);
                }
                Event::Select(action, index) if self.wardrobe.panel.window().is_visible() => {
                    self.wardrobe.select(&action, index, random);
                }
                Event::Dress(save) if self.wardrobe.panel.window().is_visible() => {
                    if save {
                        let updated = Config {
                            look: self.wardrobe.look,
                            favorites: self.wardrobe.favorites.clone(),
                            ..self.config.clone()
                        };
                        if let Err(e) = self.store.save(updated.clone()) {
                            window::error(&format!("保存穿搭失败：{e}"));
                            continue;
                        }
                        self.config = updated;
                        self.pet.dress(self.config.look);
                    }
                    let _ = self.wardrobe.panel.hide();
                    self.next_idle = t + 8.;
                }
                Event::Finish(save) if self.settings.window().is_visible() => {
                    if save {
                        if let Err(e) = self.save_settings(w, ui) {
                            window::error(&e);
                            continue;
                        }
                    }
                    let _ = self.settings.hide();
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
            && !self.editing()
            && self.press.is_none()
            && self.pet.activity == Activity::Idle;
        let dpi = w.scale_factor() as f32;
        let size = w.inner_size();
        let Some(mut pos) = window::position(w) else {
            return;
        };
        if t >= self.next_check && self.press.is_none() {
            pos = window::place(w, Some(pos), self.config.scale).unwrap_or(pos);
            self.next_check = t + 5.;
        }
        let (mut x, mut y) = pos;
        let width = size.width as i32;
        let height = size.height as i32;
        let Some(area) = window::work_area((x + width / 2, y + height / 2)) else {
            return;
        };
        let mut chasing = 0;
        match &self.interaction {
            Some(Interaction::Perch(ledge)) => {
                if let Some(seat) = ledge.seat(w) {
                    (x, y) = seat;
                } else {
                    self.interaction = None;
                    self.pet.activity = Activity::Idle;
                    self.walk.defer(t);
                }
            }
            Some(Interaction::Drop { start, origin }) => {
                let floor = area.bottom - height;
                y = crate::motion::drop_y(*origin, floor, t - start, dpi as f64);
                if y == floor {
                    self.interaction = None;
                    self.pet.activity = Activity::Rest(Stance::Sit);
                }
            }
            Some(Interaction::Follow(end)) if t < *end && free => {
                let next = crate::motion::chase(x, cursor.0 - width / 2, width, dt, dpi as f64);
                let left = area.left - width / 4;
                let right = area.right - 3 * width / 4;
                if left < right {
                    let next = next.clamp(left.min(x), right.max(x));
                    chasing = (next - x).signum() as i8;
                    x = next;
                }
            }
            Some(Interaction::Follow(_)) => self.interaction = None,
            None => (),
        }
        if (x, y) != pos {
            window::move_to(w, (x, y));
        }
        let near = (cursor.0 - x - width / 2).abs() < width / 2
            && (cursor.1 - y - height * 4 / 5).abs() < height / 4;
        let moved = self.last_cursor.replace(cursor) != Some(cursor);
        if self.pet.activity != Activity::Idle || self.pet.voice.busy() || self.editing() {
            self.quiet_since = t;
        }
        if self.pet.dozing && moved && near && free {
            self.quiet_since = t;
            self.next_idle = t + 8.;
            self.walk.defer(t);
            self.speak(ui, t, Some("嗯？你回来啦！"));
        }
        let bottom = area.bottom - y - height;
        if self.press.is_none() {
            (self.pet.rest, self.pet.dozing) =
                crate::motion::rest(t - self.quiet_since, bottom as f32 <= 8. * dpi);
        }
        let awake = free && self.pet.rest.is_none();
        let walking = self.walk.active(t, awake && self.config.roam, random);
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
        if awake && !walking && !self.pet.clicking(t) && t >= self.next_idle {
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
        let hit = self.pet.render(
            ui,
            t,
            drag,
            if walking {
                self.walk.direction()
            } else {
                chasing
            },
            gaps,
            local,
        );
        let interactive = self.press.is_some() || hit;
        if interactive != self.interactive && w.set_cursor_hittest(interactive).is_ok() {
            self.interactive = interactive;
        }
    }
}
