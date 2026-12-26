use crate::{
    config::Config,
    pet::style::{self, Face, Frame, Look, Stance, COLORS},
    Choice, WardrobeWindow,
};
use slint::{Color, Image};
const OUTFITS: [&str; 12] = [
    "经典条纹",
    "纯白短袖",
    "连帽卫衣",
    "蓝白校服",
    "商务西装",
    "篮球队服",
    "牛仔外套",
    "格子衬衫",
    "锦缎唐装",
    "粉色睡衣",
    "东北花袄",
    "小黄鸭",
];
const ITEMS: [&str; 9] = [
    "棒球帽",
    "皇冠",
    "圣诞帽",
    "耳机",
    "黑框眼镜",
    "飞行墨镜",
    "细圆框",
    "金链子",
    "酒红领结",
];
const HAIR: [&str; 8] = [
    "原生黑",
    "栗棕",
    "银灰",
    "蜜金",
    "樱粉",
    "海蓝",
    "松绿",
    "紫罗兰",
];
const FACES: [(Face, &str); 7] = [
    (Face::Normal, "微笑"),
    (Face::Laugh, "大笑"),
    (Face::Surprise, "惊讶"),
    (Face::Angry, "生气"),
    (Face::Sad, "委屈"),
    (Face::Sleep, "闭眼"),
    (Face::Wink, "眨眼"),
];
const POSES: [Stance; 4] = [Stance::Stand, Stance::Side, Stance::Sit, Stance::Lie];

pub struct Wardrobe {
    pub panel: WardrobeWindow,
    pub look: Look,
    pub favorites: Vec<Look>,
    face: usize,
    thumbs: Vec<Image>,
    gear: Vec<Image>,
    saved: Vec<Image>,
}

fn color(rgb: u32) -> Color {
    Color::from_argb_encoded(0xff000000 | if rgb == 0 { 0x21202a } else { rgb })
}

fn accessory(look: &mut Look, i: usize) -> (&mut usize, usize) {
    match i {
        0..=3 => (&mut look.hat, i + 1),
        4..=6 => (&mut look.glasses, i - 3),
        _ => (&mut look.neck, i - 6),
    }
}

impl Wardrobe {
    pub fn new(panel: WardrobeWindow) -> Self {
        Self {
            panel,
            look: Look::default(),
            favorites: vec![],
            face: 0,
            thumbs: vec![],
            gear: vec![],
            saved: vec![],
        }
    }
    pub fn begin(&mut self, config: &Config) {
        self.look = config.look;
        self.favorites = config.favorites.clone();
        self.saved.clear();
        self.face = 0;
        self.panel.set_tab(0);
        self.panel.set_pose(0);
        self.refresh();
    }
    pub fn select(&mut self, action: &str, i: usize, random: impl Fn() -> usize) {
        match action {
            "face" => self.face = (self.face + 1) % FACES.len(),
            "pose" => self.panel.set_pose(i as i32),
            "tab" => self.panel.set_tab(i as i32),
            "item" => match self.panel.get_tab() {
                0 if i < OUTFITS.len() => self.look.outfit = i,
                1 if i < ITEMS.len() => {
                    let (slot, value) = accessory(&mut self.look, i);
                    *slot = if *slot == value { 0 } else { value };
                }
                2 if i < COLORS.len() => self.look.hair = COLORS[i],
                3 => {
                    if let Some(look) = self.favorites.get(i) {
                        self.look = *look;
                    }
                }
                _ => return,
            },
            "rgb" => {
                let mut rgb = color(self.look.hair).as_argb_encoded().to_be_bytes();
                rgb[0] = 0;
                rgb[1 + i / 256] = i as u8;
                self.look.hair = u32::from_be_bytes(rgb);
            }
            "reset" => self.look = Look::default(),
            "random" => {
                self.look = Look {
                    outfit: (self.look.outfit + 1 + random() % 11) % 12,
                    hat: random() % 5,
                    glasses: random() % 4,
                    neck: random() % 3,
                    hair: COLORS[random() % COLORS.len()],
                }
            }
            "favorite" => {
                if let Some(n) = self.favorites.iter().position(|l| *l == self.look) {
                    self.favorites.remove(n);
                    if n < self.saved.len() {
                        self.saved.remove(n);
                    }
                } else if self.favorites.len() < 12 {
                    self.favorites.push(self.look);
                }
            }
            _ => return,
        }
        self.refresh();
    }
    fn refresh(&mut self) {
        let ui = &self.panel;
        let mut look = self.look;
        let (face, label) = FACES[self.face];
        ui.set_expression(label.into());
        ui.set_outfit(OUTFITS[look.outfit].into());
        ui.set_count(self.favorites.len() as i32);
        ui.set_saved(self.favorites.contains(&look));
        ui.set_dye(color(look.hair));
        let frame = Frame {
            stance: POSES[ui.get_pose() as usize],
            face,
            flip: false,
        };
        let preview = style::compose(look, frame);
        ui.set_photo(style::sprite(&preview));
        let mut choices = vec![];
        let mut add = |name: &str, photo: Image, active, swatch| {
            choices.push(Choice {
                caption: name.into(),
                photo,
                active,
                swatch,
            })
        };
        match ui.get_tab() {
            0 => {
                if self.thumbs.is_empty() {
                    self.thumbs = style::THUMBS
                        .map(|bytes| style::sprite(&style::decode(bytes)))
                        .into();
                }
                for (i, photo) in self.thumbs.iter().enumerate() {
                    add(
                        OUTFITS[i],
                        photo.clone(),
                        look.outfit == i,
                        Color::default(),
                    );
                }
            }
            1 => {
                if self.gear.is_empty() {
                    self.gear = [0, 1, 2, 6, 3, 4, 5, 7, 8]
                        .map(|i| style::sprite(&style::decode(style::GEAR[i])))
                        .into();
                }
                for (i, photo) in self.gear.iter().enumerate() {
                    let (slot, value) = accessory(&mut look, i);
                    add(ITEMS[i], photo.clone(), *slot == value, Color::default());
                }
            }
            2 => {
                for (name, rgb) in HAIR.into_iter().zip(COLORS) {
                    add(name, Image::default(), rgb == look.hair, color(rgb));
                }
            }
            _ => {
                for (i, &saved) in self.favorites.iter().enumerate() {
                    if i >= self.saved.len() {
                        let mut head = style::compose(saved, Frame::default());
                        let w = head.width();
                        let bust = image::imageops::crop(&mut head, 0, 0, w, w + 50).to_image();
                        self.saved.push(style::sprite(&bust));
                    }
                    add(
                        OUTFITS[saved.outfit],
                        self.saved[i].clone(),
                        look == saved,
                        Color::default(),
                    );
                }
            }
        }
        ui.set_choices(choices.as_slice().into());
    }
}
