pub mod dance;
mod manifest;
pub mod style;

use crate::PetWindow;
use manifest::{Clip, Manifest};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::{collections::HashMap, sync::LazyLock};
use style::{Face, Frame, Look, Stance};

const FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/frames.rs"));
static MANIFEST: LazyLock<Manifest> = LazyLock::new(|| {
    Manifest::parse(include_bytes!("../../assets/pet/manifest.json"))
        .expect("manifest validated at build time")
});

pub fn default_scale() -> f64 {
    MANIFEST.default_scale.unwrap_or(1.).clamp(0.7, 1.45)
}

fn idle_png() -> &'static [u8] {
    FILES
        .iter()
        .find(|(name, _)| *name == MANIFEST.image)
        .expect("idle image embedded at build time")
        .1
}
impl Clip {
    fn frame(&self, age: f32, drag: bool) -> Option<&str> {
        let index = (age * self.fps) as usize;
        let count = self.frames.len();
        let index = if !drag {
            index
        } else if self.looping {
            index % count
        } else {
            index.min(count - 1)
        };
        self.frames.get(index).map(String::as_str)
    }
}

pub struct Pet {
    look: Look,
    styled: HashMap<Frame, (Image, image::GrayImage)>,
    shown: Option<Frame>,
    reaction: Face,
    pub rest: Option<Stance>,
    pub dozing: bool,
    dance: Option<dance::Dance>,
    pub voice: crate::voice::Status,
    manifest: &'static Manifest,
    images: HashMap<String, (Image, image::GrayImage)>,
    current: String,
    edge: [f32; 3],
    last_frame: f64,
    pub activity: Activity,
    pub click: f64,
    pub idle_start: f64,
    pub idle: String,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Activity {
    Idle,
    Rest(Stance),
    Sleep,
    Eat(f64),
    Bath(f64),
    Swim(f64),
    Sing(f64),
    Dance(f64),
}

#[derive(Default)]
struct Pose {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    angle: f32,
}
impl Pose {
    // Undo the same bottom-center rotation that Slint applies before sampling alpha.
    fn hit(&self, mask: &image::GrayImage, x: f32, y: f32) -> bool {
        let dx = x - self.x - self.w / 2.;
        let dy = y - self.y - self.h;
        let (sin, cos) = self.angle.sin_cos();
        let u = (dx * cos + dy * sin) / self.w + 0.5;
        let v = (dy * cos - dx * sin) / self.h + 1.;
        (0.0..1.).contains(&u)
            && (0.0..1.).contains(&v)
            && mask.get_pixel(
                (u * mask.width() as f32) as u32,
                (v * mask.height() as f32) as u32,
            )[0] >= 24
    }
}

fn pulse(age: f32, duration: f32) -> f32 {
    if (0.0..duration).contains(&age) {
        (std::f32::consts::PI * age / duration).sin()
    } else {
        0.
    }
}

impl Pet {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let mut images = HashMap::new();

        for &(name, bytes) in FILES {
            let rgba = image::load_from_memory(bytes)?.into_rgba8();
            let (w, h) = rgba.dimensions();
            let mask =
                image::GrayImage::from_fn(w, h, |x, y| image::Luma([rgba.get_pixel(x, y)[3]]));
            let buf = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(rgba.as_raw(), w, h);
            images.insert(name.to_owned(), (Image::from_rgba8(buf), mask));
        }
        Ok(Self {
            look: Look::default(),
            styled: HashMap::new(),
            shown: None,
            reaction: Face::Normal,
            rest: None,
            dozing: false,
            dance: None,
            voice: Default::default(),
            manifest: &MANIFEST,
            images,
            current: String::new(),
            edge: [0.; 3],
            last_frame: 0.,
            activity: Activity::Idle,
            click: f64::NEG_INFINITY,
            idle_start: 0.,
            idle: String::new(),
        })
    }
    pub fn line(&self, custom: &str, index: usize) -> String {
        let lines: Vec<_> = custom
            .lines()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();
        if lines.is_empty() {
            let defaults = &self.manifest.bubble_lines;
            defaults
                .get(index % defaults.len().max(1))
                .cloned()
                .unwrap_or_default()
        } else {
            lines[index % lines.len()].into()
        }
    }
    pub fn cancel_idle(&mut self) {
        self.idle.clear();
        self.idle_start = 0.;
    }
    pub fn dress(&mut self, look: Look) {
        if self.look != look {
            self.look = look;
            self.styled.clear();
            self.shown = None;
            self.current.clear();
            self.dance = None;
        }
    }
    pub fn react(&mut self, t: f64, index: usize) {
        self.reaction = if t - self.click < 0.65 {
            Face::Angry
        } else if matches!(self.activity, Activity::Sleep) || self.dozing {
            Face::Surprise
        } else {
            [Face::Wink, Face::Laugh, Face::Surprise][index % 3]
        };
        self.click = t;
        self.activity = Activity::Idle;
        self.cancel_idle();
    }
    fn appearance(&self, t: f64, drag: Option<f32>, walk: i8, cursor_left: bool) -> Frame {
        if drag.is_some() {
            return Frame {
                face: Face::Sad,
                ..Frame::default()
            };
        }
        let age = t - self.idle_start;
        let stance = match self.activity {
            Activity::Sleep => Stance::Lie,
            Activity::Rest(pose) => pose,
            Activity::Idle if walk != 0 => Stance::Side,
            Activity::Idle if self.rest.is_some() => self.rest.unwrap(),
            Activity::Idle if self.idle == "turn" && age < 4. => Stance::Side,
            _ => Stance::Stand,
        };
        let face = match self.activity {
            Activity::Sleep => Face::Sleep,
            Activity::Idle if self.dozing => Face::Sleep,
            Activity::Idle if t - self.click < 1.65 => self.reaction,
            Activity::Idle if self.idle == "talk" && age < 2. => Face::Wink,
            Activity::Eat(_) => Face::Laugh,
            _ => Face::Normal,
        };
        Frame {
            stance,
            face,
            flip: stance == Stance::Side && (walk < 0 || (walk == 0 && cursor_left)),
        }
    }
    pub fn idle(&mut self, now: f64, index: usize) {
        let actions = &self.manifest.idle_actions;
        self.idle = actions
            .get(index % actions.len().max(1))
            .cloned()
            .unwrap_or_default();
        self.idle_start = now;
    }
    fn frame(&self, event: &str, age: f32) -> Option<&'static str> {
        self.manifest
            .actions
            .get(self.manifest.on.get(event)?)?
            .frame(age, event == "drag")
    }
    pub fn clicking(&self, now: f64) -> bool {
        let age = (now - self.click) as f32;
        if self.manifest.on.contains_key("click") {
            self.frame("click", age).is_some()
        } else {
            (0.0..0.48).contains(&age)
        }
    }
    pub fn render(
        &mut self,
        ui: &PetWindow,
        t: f64,
        drag: Option<f32>,
        walk: i8,
        gaps: [f32; 4],
        cursor: (f32, f32),
    ) -> bool {
        let walking = walk != 0;
        let z = ui.get_zoom();
        let style = self.appearance(t, drag, walk, cursor.0 < 180. * z);
        let original = self.look == Look::default();
        let frame = match drag {
            Some(age) => self.frame("drag", age),
            None if matches!(
                self.activity,
                Activity::Swim(_) | Activity::Bath(_) | Activity::Sing(_)
            ) =>
            {
                let age = match self.activity {
                    Activity::Swim(start) => t - start,
                    Activity::Bath(start) | Activity::Sing(start) => (t - start) * 0.5,
                    _ => unreachable!(),
                };
                self.manifest
                    .actions
                    .get("stroke")
                    .and_then(|clip| clip.frame(age as f32, true))
            }
            None => self.frame("click", (t - self.click) as f32),
        }
        .unwrap_or(&self.manifest.image);
        let mask = if let (Activity::Dance(start), None) = (self.activity, drag) {
            self.current.clear();
            self.shown = None;
            let dance = self.dance.get_or_insert_with(|| {
                if original {
                    dance::Dance::new()
                } else {
                    dance::Dance::dressed(style::compose(self.look, Frame::default()))
                }
            });
            let (image, mask) = dance.render((t - start) as f32);
            ui.set_sprite(image);
            mask
        } else if !original || (style != Frame::default() && drag.is_none()) {
            self.current.clear();
            let (image, mask) = self.styled.entry(style).or_insert_with(|| {
                let pic = style::compose(self.look, style);
                let mask = image::GrayImage::from_fn(pic.width(), pic.height(), |x, y| {
                    image::Luma([pic[(x, y)][3]])
                });
                (style::sprite(&pic), mask)
            });
            if self.shown != Some(style) {
                ui.set_sprite(image.clone());
                self.shown = Some(style);
            }
            &*mask
        } else {
            self.shown = None;
            if self.current != frame {
                ui.set_sprite(self.images[frame].0.clone());
                self.current = frame.to_owned();
            }
            &self.images[&self.current].1
        };
        let ratio = mask.width() as f32 / mask.height() as f32;
        let mut h = match style.stance {
            Stance::Stand | Stance::Side => 420. * mask.height() as f32 / 760.,
            Stance::Sit => 222. * mask.height() as f32 / 500.,
            Stance::Lie => 342. / ratio,
        } * z;
        if self.shown.is_none() {
            h = 420. * z;
        }
        let mut w = h * ratio;
        let mut x = 180. * z;
        let mut y = 560. * z - 18.;
        let mut angle = 0.;
        let blend = 1. - (-(t - self.last_frame) / 0.085).exp() as f32;
        self.last_frame = t;
        let scene = match self.activity {
            Activity::Bath(start) => ("bath", start),
            Activity::Swim(start) => ("swim", start),
            Activity::Sing(start) => ("sing", start),
            Activity::Dance(start) => ("dance", start),
            _ => ("", t),
        };
        let age = (t - scene.1) as f32;
        ui.set_scene(if drag.is_none() { scene.0 } else { "" }.into());
        ui.set_phase(age);
        if drag.is_none() {
            let center = x;
            let feet = y;
            let (side, &gap) = gaps
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.total_cmp(b.1))
                .unwrap();
            let resting = matches!(style.stance, Stance::Sit | Stance::Lie);
            if resting {
                let left = (-gaps[0]).max(0.);
                let right = 360. * z - (-gaps[1]).max(0.);
                let fit = ((right - left) / w).clamp(0.4, 1.);
                w *= fit;
                h *= fit;
                x = (left + right) / 2.;
                y = if gaps[3] <= 8. {
                    560. * z + gaps[3]
                } else {
                    feet.max(-gaps[2] + h)
                };
            } else if gap <= 8. && scene.0.is_empty() {
                let waist = h * 0.43;
                match side {
                    0 | 1 => {
                        angle = if side == 0 { 1.15 } else { -1.15 };
                        x = if side == 0 {
                            (-gap).max(0.)
                        } else {
                            360. * z + gap.min(0.)
                        };
                        y = (y - waist)
                            .min(560. * z + gaps[3] - w / 2.)
                            .max(-gaps[2] + w / 2.);
                    }
                    2 => {
                        angle = std::f32::consts::PI;
                        y = (-gap).max(0.);
                    }
                    _ => y = 560. * z + gap.min(0.),
                }
                x -= angle.sin() * waist;
                y += angle.cos() * waist;
            }
            // Ease into and out of an edge pose around the feet.
            for (value, target) in self.edge.iter_mut().zip([x - center, y - feet, angle]) {
                *value += (target - *value) * if resting { 1. } else { blend };
            }
            x = center + self.edge[0];
            y = feet + self.edge[1];
            angle = self.edge[2];
            match self.activity {
                Activity::Dance(_) => (),
                Activity::Bath(_) => {
                    y += (92. + 10. * (age * 5.).sin()) * z;
                    angle += 0.055 * (age * 4.).sin();
                }
                Activity::Swim(_) => {
                    h = 268. * z;
                    w *= 268. / 420.;
                    x = (298. + 19. * (age * 2.).sin()) * z;
                    y = (480. + 8. * (age * 7.).sin()) * z;
                    angle = -1.29 + 0.044 * (age * 7.).cos();
                }
                Activity::Sing(_) => {
                    angle += 0.045 * (age * std::f32::consts::TAU).sin();
                    y -= 8. * (age * std::f32::consts::TAU).sin().abs() * z;
                }
                Activity::Sleep | Activity::Rest(_) => h *= 1. + 0.009 * (t / 0.85).sin() as f32,
                Activity::Idle if resting => h *= 1. + 0.01 * (t / 0.85).sin() as f32,
                Activity::Eat(_) => h *= 0.96 + 0.035 * ((t / 0.14).sin() as f32),
                Activity::Idle => {
                    let bounce = if self.manifest.on.contains_key("click") {
                        0.
                    } else {
                        pulse((t - self.click) as f32, 0.48)
                    };
                    let breath = (t * 2.1).sin() as f32;
                    let age = (t - self.idle_start) as f32;
                    let p = pulse(age, 1.1);
                    y += if walking {
                        -5. * ((t / 0.15).sin() as f32).abs()
                    } else {
                        5. * ((t * 1.45).sin() as f32) - 18. * bounce
                    };
                    angle += 0.018 * ((t * 1.1).sin() as f32);
                    match self.voice {
                        crate::voice::Status::Recording => angle += 0.085,
                        crate::voice::Status::Playing(level) => {
                            y -= 12. * level;
                            angle += 0.05 * level * (t * 8.).sin() as f32;
                        }
                        _ => (),
                    }
                    w *= 1. + 0.012 * breath + 0.055 * bounce;
                    h *= 1. - 0.008 * breath + 0.055 * bounce;
                    match self.idle.as_str() {
                        "nod" => {
                            y += 8. * p;
                            h *= 1. - 0.018 * p;
                        }
                        "stretch" => {
                            y -= 12. * p;
                            h *= 1. + 0.045 * p;
                            w *= 1. - 0.02 * p;
                        }
                        "shake" if p > 0. => angle += 0.045 * p * (age * 17.).sin(),
                        "talk" => {
                            y -= 6. * p;
                            angle += 0.02 * p;
                        }
                        _ => (),
                    }
                }
            }
        } else if let Some(age) = drag {
            self.edge = [0.; 3];
            angle = 0.055 * (age * 13.).sin();
            x -= angle.sin() * h * 0.75;
        }
        let pose = Pose {
            x: x - w / 2.,
            y: y - h,
            w,
            h,
            angle,
        };
        ui.set_sx(pose.x);
        ui.set_sy(pose.y);
        ui.set_sw(w);
        ui.set_sh(h);
        ui.set_tilt(angle.to_degrees());
        let (cx, cy) = (cursor.0 / z, cursor.1 / z);
        let body = pose.hit(mask, cursor.0, cursor.1);
        match scene.0 {
            "bath" => {
                (body && cy < 414.) || ((41.0..319.).contains(&cx) && (371.0..490.).contains(&cy))
            }
            "swim" => {
                (body && cy < 470.) || ((12.0..348.).contains(&cx) && (451.0..492.).contains(&cy))
            }
            _ => body,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_character() {
        let pet = Pet::load().unwrap();
        assert!(pet.images[&pet.manifest.image].1.width() > 0);
        assert!(pet.images.contains_key(&pet.manifest.image));
        for clip in pet.manifest.actions.values() {
            assert!(clip.frames.iter().all(|path| pet.images.contains_key(path)));
        }
        assert_eq!(pet.line("   one  \r\n\n two  ", 1), "two");
        assert_eq!(pet.line(" ", 0), pet.manifest.bubble_lines[0]);
    }
    #[test]
    fn interrupt_shake_and_bounce() {
        let mut pet = Pet::load().unwrap();
        pet.idle = "shake".into();
        pet.cancel_idle();
        assert!(pet.idle.is_empty() && pet.idle_start.is_finite());
        if !pet.manifest.on.contains_key("click") {
            pet.click = 1_000_000.;
            assert!(pet.clicking(pet.click + 0.47));
            assert!(!pet.clicking(pet.click + 0.49));
        }
    }
    #[test]
    fn attention_and_posture() {
        let mut pet = Pet::load().unwrap();
        assert!(pet.appearance(1., None, -1, false).flip);
        assert!(!pet.appearance(1., None, 1, true).flip);
        pet.activity = Activity::Sleep;
        let f = pet.appearance(1., None, 0, false);
        assert!(f.stance == Stance::Lie && f.face == Face::Sleep);
        assert!(pet.appearance(1., Some(0.1), 0, false).face == Face::Sad);
        pet.react(2., 0);
        assert!(pet.activity == Activity::Idle);
        assert!(pet.appearance(2.1, None, 0, false).face == Face::Surprise);
        pet.react(2.3, 0);
        assert!(pet.appearance(2.4, None, 0, false).face == Face::Angry);
        assert!(pet.appearance(4., None, 0, false).face == Face::Normal);
    }
    #[test]
    fn clip_boundaries() {
        let mut c = Clip {
            frames: vec!["a".into(), "b".into(), "c".into()],
            fps: 10.,
            looping: true,
        };
        assert_eq!(c.frame(0.1, false), Some("b"));
        assert_eq!(c.frame(0.3, false), None);
        assert_eq!(c.frame(0.7, true), Some("b"));
        c.looping = false;
        assert_eq!(c.frame(0.7, true), Some("c"));
    }
    #[test]
    fn bounce_returns_to_idle() {
        assert_eq!(pulse(0.24, 0.48), 1.);
        assert_eq!(pulse(0.48, 0.48), 0.);
    }
    #[test]
    fn rotated_hit() {
        let mask = image::GrayImage::from_raw(2, 1, vec![0, 255]).unwrap();
        let pose = Pose {
            x: 0.,
            y: 0.,
            w: 20.,
            h: 10.,
            angle: std::f32::consts::PI,
        };
        assert!(pose.hit(&mask, 5., 15.));
        assert!(!pose.hit(&mask, 15., 15.));
        assert!(!pose.hit(&mask, 5., 5.));
    }
}
