use image::{GrayImage, RgbaImage};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};
use std::f32::consts::PI;

pub const DURATION: f64 = 6.5;
const WIDTH: u32 = 580;
const HEIGHT: u32 = 870;
const ELBOW: i32 = 328;

pub struct Dance {
    body: RgbaImage,
    arms: [RgbaImage; 2],
    mask: GrayImage,
}

// Inner edges of the forearms on the 290 x 870 idle sprite.
fn seams(y: i32) -> (i32, i32) {
    let left = if y < 414 {
        57 - (y - 328) / 14
    } else {
        51 + ((y - 414) / 3).min(11)
    };
    let right = if y < 422 {
        217 + (y - 328) / 7
    } else {
        230 - ((y - 422) / 3).min(5)
    };
    (left, right)
}

impl Dance {
    // The original arm seams only match the striped shirt. For a dressed
    // figure keep sleeves intact while performing the same sway and steps.
    pub fn dressed(pic: RgbaImage) -> Self {
        let mut body = RgbaImage::new(290, HEIGHT);
        let fit = image::DynamicImage::ImageRgba8(pic).resize(
            290,
            HEIGHT,
            image::imageops::FilterType::Triangle,
        );
        image::imageops::overlay(
            &mut body,
            &fit,
            (290 - fit.width()) as i64 / 2,
            (HEIGHT - fit.height()) as i64,
        );
        Self {
            body,
            arms: [RgbaImage::default(), RgbaImage::default()],
            mask: GrayImage::new(WIDTH, HEIGHT),
        }
    }
    pub fn new() -> Self {
        let mut body = image::load_from_memory(super::idle_png())
            .unwrap()
            .resize_exact(290, HEIGHT, image::imageops::FilterType::Triangle)
            .into_rgba8();
        let mut arms = [RgbaImage::new(64, 216), RgbaImage::new(64, 216)];
        for (side, arm) in arms.iter_mut().enumerate() {
            let pivot = [39, 236][side];
            for (u, v, pixel) in arm.enumerate_pixels_mut() {
                let x = pivot + u as i32 - 32;
                let y = ELBOW + v as i32 - 24;
                let (l, r) = seams(y);
                let inside = if side == 0 {
                    x < l + 4 && y < 500
                } else {
                    x >= r - 5 && y < 517
                };
                if !inside || (y < ELBOW && (x - pivot).pow(2) + (y - ELBOW).pow(2) > 18 * 18) {
                    continue;
                }
                // Keep dark trousers and the blue shirt on the torso layer.
                let src = *body.get_pixel(x as u32, y as u32);
                if src[0] <= src[2].saturating_add(8) {
                    continue;
                }
                *pixel = src;
                if y > ELBOW && (x - pivot).pow(2) + (y - ELBOW).pow(2) > 18 * 18 {
                    let dst = body.get_pixel_mut(x as u32, y as u32);
                    *dst = if y >= 451 && (55..226).contains(&x) {
                        image::Rgba([15, 14, 20, 255])
                    } else {
                        image::Rgba([0; 4])
                    };
                }
            }
        }
        Self {
            body,
            arms,
            mask: GrayImage::new(WIDTH, HEIGHT),
        }
    }

    fn frame(&self, time: f32) -> RgbaImage {
        let beat = time * 12. / DURATION as f32;
        let fade = (beat.min(12. - beat) * 2.).clamp(0., 1.);
        let phase = PI * beat;
        let sway = phase.sin() * fade;
        let bounce = phase.cos().powi(2) * fade;
        let shift = |y: f32| {
            let hip = 41. * sway;
            let shoulders = 62. * (phase - 0.34).sin() * fade;
            let upper = hip + (shoulders - hip) * ((450. - y) / 285.).clamp(0., 1.1);
            upper * ((800. - y) / 350.).clamp(0., 1.)
        };
        let down = 19. * bounce;
        let mut out = RgbaImage::new(WIDTH, HEIGHT);
        // Move the shoulders slightly behind the hips. Plant the supporting
        // foot while the other heel lifts and taps out on the offbeat.
        for y in 0..HEIGHT {
            let fy = y as f32;
            let leg = ((fy - 500.) / 270.).clamp(0., 1.);
            let offset = 145. + shift(fy - down);
            for (side, range) in [0..144, 144..290].into_iter().enumerate() {
                let sign = if side == 0 { -1. } else { 1. };
                let lift = (-sign * sway).max(0.) * leg;
                let dx = (offset + sign * lift * 29.).round() as u32;
                let sy = (fy - down * (1. - leg) + lift * 24.).round();
                if !(0.0..HEIGHT as f32).contains(&sy) {
                    continue;
                }
                let src = (sy as usize * 290 + range.start) * 4;
                let dst = (y as usize * WIDTH as usize + range.start + dx as usize) * 4;
                let len = range.len() * 4;
                out.as_mut()[dst..dst + len].copy_from_slice(&self.body.as_raw()[src..src + len]);
            }
        }
        for (i, arm) in self.arms.iter().enumerate() {
            if arm.width() == 0 {
                continue;
            }
            let sign = if i == 0 { 1. } else { -1. };
            let accent = if (4.0..8.0).contains(&beat) {
                0.42 * phase.sin().abs()
            } else {
                0.
            };
            let angle = sign * fade * (1.53 + sign * 1.03 * (phase - 0.22).sin() + accent);
            let (sin, cos) = angle.sin_cos();
            let cx = 145. + [39., 236.][i] + shift(ELBOW as f32);
            let cy = ELBOW as f32 + down;
            // Inverse rotation around each elbow avoids holes between pixels.
            for y in (cy as i32 - 200)..=(cy as i32 + 200) {
                let dy = y as f32 - cy;
                for x in (cx as i32 - 200).max(0)..(cx as i32 + 200).min(WIDTH as i32) {
                    let dx = x as f32 - cx;
                    let u = (32.5 + dx * cos - dy * sin).floor() as i32;
                    let v = (24.5 + dx * sin + dy * cos).floor() as i32;
                    if (0..64).contains(&u) && (0..216).contains(&v) {
                        let pixel = arm.get_pixel(u as u32, v as u32);
                        if pixel[3] > 0 {
                            out.put_pixel(x as u32, y as u32, *pixel);
                        }
                    }
                }
            }
        }
        out
    }

    pub fn render(&mut self, time: f32) -> (Image, &GrayImage) {
        let frame = self.frame(time);
        for (alpha, rgba) in self.mask.as_mut().iter_mut().zip(frame.pixels()) {
            *alpha = rgba[3];
        }
        let buffer =
            SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(frame.as_raw(), WIDTH, HEIGHT);
        (Image::from_rgba8(buffer), &self.mask)
    }
}

#[test]
fn dance_returns_to_start() {
    let dance = Dance::new();
    let first = dance.frame(0.);
    assert!(first == dance.frame(DURATION as f32));
    let left = dance.frame(0.81);
    let right = dance.frame(0.27);
    assert!(left != right && first != left);
    for frame in [left, right] {
        assert!(frame
            .rows()
            .all(|mut row| row.next().unwrap()[3] == 0 && row.next_back().unwrap()[3] == 0));
    }
}
