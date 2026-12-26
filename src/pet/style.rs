//! Each outfit has its own pose sprites. All other layers use
//! local head coordinates (origin between eyes, unit = width of the head).
use image::{imageops, Pixel, Rgba, RgbaImage};
use serde::{Deserialize, Serialize};
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

macro_rules! sheet {
    ($name:literal, $($id:literal),+) => {
        [$(include_bytes!(concat!("../../assets/pet/wardrobe/", $name, $id, ".png")) as &[u8]),+]
    };
}
macro_rules! outfits {
    ($name:literal) => {
        sheet!($name, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11)
    };
}
const BODIES: [[&[u8]; 12]; 4] = [
    outfits!("stand"),
    outfits!("side"),
    outfits!("sit"),
    outfits!("lie"),
];
pub const THUMBS: [&[u8]; 12] = outfits!("thumb");
pub const GEAR: [&[u8]; 9] = sheet!("gear", 0, 1, 2, 3, 4, 5, 6, 7, 8);
const FACES: [&[u8]; 6] = sheet!("face", 0, 1, 2, 3, 4, 5);
pub const COLORS: [u32; 8] = [
    0, 0x82462e, 0xc0c3ce, 0xf3be56, 0xf981ac, 0x447ced, 0x269970, 0x9957ca,
];

#[derive(Default, Copy, Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub outfit: usize,
    pub hat: usize,
    pub glasses: usize,
    pub neck: usize,
    pub hair: u32,
}
impl Look {
    pub fn validate(&mut self) {
        for (index, len) in [
            (&mut self.outfit, 12),
            (&mut self.hat, 5),
            (&mut self.glasses, 4),
            (&mut self.neck, 3),
        ] {
            if *index >= len {
                *index = 0;
            }
        }
        if self.hair > 0xffffff {
            self.hair = 0;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Stance {
    #[default]
    Stand,
    Side,
    Sit,
    Lie,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Face {
    #[default]
    Normal,
    Laugh,
    Surprise,
    Angry,
    Sad,
    Sleep,
    Wink,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Frame {
    pub stance: Stance,
    pub face: Face,
    pub flip: bool,
}

// Eye midpoint x/y, head width, clockwise roll in degrees, in source pixels.
const ANCHORS: [[(i32, i32, i32, i32); 12]; 4] = [
    [
        (135, 60, 76, 5),
        (106, 54, 76, 3),
        (101, 55, 76, 3),
        (99, 55, 76, 3),
        (95, 54, 76, 3),
        (93, 54, 76, 3),
        (101, 55, 76, 3),
        (120, 55, 83, 3),
        (124, 55, 83, 3),
        (120, 55, 83, 3),
        (130, 55, 83, 3),
        (128, 55, 83, 3),
    ],
    [
        (169, 58, 86, 3),
        (167, 58, 86, 3),
        (167, 58, 86, 3),
        (168, 58, 86, 3),
        (169, 58, 86, 3),
        (169, 58, 86, 3),
        (176, 58, 86, 3),
        (174, 58, 86, 3),
        (173, 58, 86, 3),
        (173, 58, 86, 3),
        (173, 58, 86, 3),
        (173, 58, 86, 3),
    ],
    [
        (181, 68, 98, 5),
        (173, 68, 98, 5),
        (182, 68, 98, 5),
        (179, 68, 98, 5),
        (185, 67, 95, 5),
        (191, 67, 95, 5),
        (179, 66, 95, 5),
        (189, 66, 95, 5),
        (196, 66, 95, 3),
        (190, 66, 95, 3),
        (192, 67, 95, 3),
        (189, 67, 95, 3),
    ],
    [
        (83, 54, 77, -12),
        (82, 54, 77, -12),
        (83, 54, 77, -12),
        (82, 54, 77, -12),
        (90, 51, 75, -10),
        (90, 50, 75, -10),
        (87, 51, 75, -10),
        (89, 50, 75, -10),
        (94, 51, 74, -9),
        (90, 51, 74, -9),
        (91, 51, 74, -9),
        (91, 51, 74, -9),
    ],
];

pub fn decode(bytes: &[u8]) -> RgbaImage {
    image::load_from_memory(bytes)
        .expect("embedded wardrobe PNG")
        .into_rgba8()
}
pub fn sprite(pic: &RgbaImage) -> Image {
    Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
        pic.as_raw(),
        pic.width(),
        pic.height(),
    ))
}

struct Head {
    x: f32,
    y: f32,
    unit: f32,
    angle: f32,
}
impl Head {
    fn paint(&self, pic: &mut RgbaImage, mut layer: impl FnMut(f32, f32, &mut Rgba<u8>)) {
        let (s, c) = self.angle.sin_cos();
        let radius = self.unit * 2.2;
        for y in (self.y - radius) as u32..pic.height().min((self.y + radius) as u32) {
            for x in (self.x - radius) as u32..pic.width().min((self.x + radius) as u32) {
                let u = (x as f32 - self.x) / self.unit;
                let v = (y as f32 - self.y) / self.unit;
                layer(c * u + s * v, c * v - s * u, pic.get_pixel_mut(x, y));
            }
        }
    }
    fn accessory(
        &self,
        pic: &mut RgbaImage,
        index: usize,
        dx: f32,
        dy: f32,
        width: f32,
        height: f32,
    ) {
        let mut src = decode(GEAR[index]);
        // Hide the folded temples behind the face and keep the clear lenses.
        if index == 3 || index == 5 {
            let (w, h) = src.dimensions();
            for (x, y, p) in src.enumerate_pixels_mut() {
                let x = x.min(w - 1 - x);
                let v = y as f32 / h as f32;
                if (0.2..0.79).contains(&v)
                    && (x as f32 - 14. - v * 32.).abs() < 7.
                    && x > if index == 3 { 18 } else { 15 }
                {
                    p[3] = 0;
                }
            }
        }
        let layer = imageops::resize(
            &src,
            (width * self.unit).round() as u32,
            (height * self.unit).round() as u32,
            imageops::FilterType::Triangle,
        );
        self.paint(pic, |u, v, pixel| {
            let x = ((u - dx) / width + 0.5) * layer.width() as f32;
            let y = ((v - dy) / height + 0.5) * layer.height() as f32;
            if x >= 0. && y >= 0. {
                if let Some(src) = layer.get_pixel_checked(x as u32, y as u32) {
                    pixel.blend(src);
                }
            }
        });
    }
    fn expression(&self, pic: &mut RgbaImage, face: Face) {
        let i = face as usize - 1;
        let src = decode(FACES[i]);
        let eye = [102., 100., 114., 110., 109., 113.][i];
        self.paint(pic, |u, v, p| {
            // Feather the inner face into the original hairline, jaw and ears.
            let distance = (u / 0.43).powi(2) + ((v - 0.17) / 0.55).powi(2);
            if distance < 1. && p[3] > 0 {
                let mut px = src[(
                    ((0.5 + u) * src.width() as f32) as u32,
                    (eye + v * 150.) as u32,
                )];
                px[3] = (255. * ((1. - distance) * 3.8).min(1.)) as u8;
                p.blend(&px);
            }
        });
    }
    fn dye(&self, pic: &mut RgbaImage, hair: u32) {
        let [_, r, g, b] = hair.to_be_bytes();
        self.paint(pic, |x, y, p| {
            if x.abs() > 0.54 || y > -0.17 + 0.29 * (x.abs() * 2.).powi(5) || p[3] == 0 {
                return;
            }
            // Mask dark neutral strands, keeping highlights and skin intact.
            let light = (p[0] as f32 + p[1] as f32 + p[2] as f32) / 3.;
            let weight = ((145. - light) / 55.).clamp(0., 1.)
                * ((46. - p[0].saturating_sub(p[2]) as f32) / 30.).clamp(0., 1.);
            for (channel, tint) in p.0.iter_mut().zip([r, g, b]) {
                let target = tint as f32 * (0.44 + light / 89.) + light * 0.36;
                *channel = (*channel as f32 * (1. - weight) + target * weight) as u8;
            }
        });
    }
}

pub fn compose(look: Look, frame: Frame) -> RgbaImage {
    let pose = frame.stance as usize;
    let body = decode(BODIES[pose][look.outfit]);
    let (x, y, width, roll) = ANCHORS[pose][look.outfit];
    let pad = match look.hat {
        1..=3 => width as u32 / 2,
        4 => width as u32 / 5,
        _ => 0,
    };
    let mut pic = if pad == 0 {
        body
    } else {
        let mut canvas = RgbaImage::new(body.width(), body.height() + pad);
        imageops::overlay(&mut canvas, &body, 0, pad.into());
        canvas
    };
    let head = Head {
        x: x as f32,
        y: y as f32 + pad as f32,
        unit: width as f32,
        angle: (roll as f32).to_radians(),
    };
    if look.hair != 0 {
        head.dye(&mut pic, look.hair);
    }
    if frame.face != Face::Normal {
        head.expression(&mut pic, frame.face);
    }
    match look.hat {
        1 => head.accessory(&mut pic, 0, 0., -0.59, 1.15, 0.84),
        2 => head.accessory(&mut pic, 1, 0., -0.72, 1.12, 0.79),
        3 => head.accessory(&mut pic, 2, 0.18, -0.64, 1.55, 0.96),
        4 => head.accessory(&mut pic, 6, 0., -0.20, 1.48, 1.10),
        _ => (),
    }
    if look.glasses != 0 {
        head.accessory(
            &mut pic,
            look.glasses + 2,
            0.,
            0.02,
            0.95,
            if look.glasses == 1 { 0.30 } else { 0.36 },
        );
    }
    if look.neck != 0 {
        let (dx, dy, angle) = match frame.stance {
            Stance::Lie => (0.64, 0.70, -0.98),
            Stance::Side => (0.11, 0.91, -0.12),
            _ => (-0.04, 0.94, 0.),
        };
        let neck = Head {
            x: head.x + dx * head.unit,
            y: head.y + dy * head.unit,
            angle,
            ..head
        };
        if look.neck == 1 {
            neck.accessory(&mut pic, 7, 0., 0.16, 0.94, 0.85);
        } else {
            neck.accessory(&mut pic, 8, 0., 0., 0.66, 0.36);
        }
    }
    if frame.flip {
        imageops::flip_horizontal_in_place(&mut pic);
    }
    pic
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poses_cover_every_outfit() {
        for (outfit, thumb) in THUMBS.iter().enumerate() {
            assert!(decode(thumb).width() > 0);
            for stance in [Stance::Stand, Stance::Side, Stance::Sit, Stance::Lie] {
                let body = decode(BODIES[stance as usize][outfit]);
                let (x, y, _, _) = ANCHORS[stance as usize][outfit];
                assert_eq!(body[(0, 0)][3], 0);
                assert!(body[(x as u32, y as u32)][3] > 220);
                match stance {
                    Stance::Stand | Stance::Side => assert_eq!(body.height(), 760),
                    Stance::Sit => assert_eq!(body.height(), 500),
                    Stance::Lie => assert_eq!(body.width(), 740),
                }
            }
        }
    }
    #[test]
    fn accessories_and_expression_follow_the_pose() {
        let look = Look {
            outfit: 8,
            hat: 2,
            glasses: 1,
            neck: 1,
            hair: COLORS[4],
        };
        let mut f = Frame {
            stance: Stance::Lie,
            ..Frame::default()
        };
        let awake = compose(look, f);
        f.face = Face::Sleep;
        let asleep = compose(look, f);
        assert!(asleep != awake && asleep.dimensions() == awake.dimensions());
        assert!(asleep.height() > decode(BODIES[3][8]).height());
        f.flip = true;
        assert!(compose(look, f) == imageops::flip_horizontal(&asleep));
    }
}
