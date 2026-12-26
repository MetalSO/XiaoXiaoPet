use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub look: crate::pet::style::Look,
    pub favorites: Vec<crate::pet::style::Look>,
    pub scale: f64,
    pub bubble_text: String,
    pub bubble_size: i32,
    pub bubble_color: i32,
    pub font_color: i32,
    pub music: bool,
    pub mimic: bool,
    pub voice: crate::voice::Effect,
    pub roam: bool,
    pub always_on_top: bool,
    pub position: Option<(i32, i32)>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            look: Default::default(),
            favorites: Vec::new(),
            scale: crate::pet::default_scale(),
            bubble_text: String::new(),
            bubble_size: 100,
            bubble_color: 0,
            font_color: 0,
            music: false,
            mimic: false,
            voice: Default::default(),
            roam: true,
            always_on_top: true,
            position: None,
        }
    }
}

pub const MAX_TEXT_CHARS: usize = 4000;

pub fn zoom(value: f64) -> f64 {
    (value * 100.).round().clamp(70., 145.) / 100.
}

fn parse(data: &str, dpi: f64) -> serde_json::Result<Config> {
    #[derive(Deserialize)]
    struct Legacy {
        x: i32,
        y: i32,
    }
    #[derive(Deserialize)]
    struct File {
        bounds: Option<Legacy>,
        #[serde(flatten)]
        config: Config,
    }
    let File { bounds, mut config } = serde_json::from_str(data.trim_start_matches('\u{feff}'))?;
    if config.position.is_none() {
        config.position = bounds.map(|b| {
            (
                (b.x as f64 * dpi).round() as i32,
                (b.y as f64 * dpi).round() as i32,
            )
        });
    }
    config.scale = zoom(config.scale);
    config.look.validate();
    config.favorites.truncate(12);
    for look in &mut config.favorites {
        look.validate();
    }
    config.bubble_size = config.bubble_size.clamp(80, 120);
    for index in [&mut config.bubble_color, &mut config.font_color] {
        if !(0..6).contains(index) {
            *index = 0;
        }
    }
    config.bubble_text = config.bubble_text.chars().take(MAX_TEXT_CHARS).collect();
    Ok(config)
}

pub struct Store {
    dirty: bool,
    file: PathBuf,
    config: Config,
}
impl Store {
    pub fn open(dpi: f64) -> io::Result<Self> {
        let dir = PathBuf::from(
            std::env::var_os("APPDATA").ok_or_else(|| io::Error::other("missing APPDATA"))?,
        );
        Self::load(
            dir.join("com.xiaoxiao.desktop-pet/pet-config.json"),
            &dir.join("笑笑桌宠/pet-config.json"),
            dpi,
        )
    }
    fn load(file: PathBuf, legacy: &Path, dpi: f64) -> io::Result<Self> {
        let source = if file.try_exists()? {
            file.as_path()
        } else {
            legacy
        };
        let mut dirty = source != file;
        let config = match fs::read(source) {
            Ok(data) => match std::str::from_utf8(&data)
                .ok()
                .and_then(|data| parse(data, dpi).ok())
            {
                Some(c) => c,
                None => {
                    dirty = true;
                    if source == file {
                        fs::copy(
                            source,
                            file.with_extension(format!(
                                "{}.bak",
                                std::time::SystemTime::now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap_or_default()
                                    .as_millis()
                            )),
                        )?;
                    }
                    Config::default()
                }
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(e),
        };
        Ok(Self {
            file,
            config,
            dirty,
        })
    }
    pub fn get(&self) -> Config {
        self.config.clone()
    }
    pub fn save(&mut self, config: Config) -> io::Result<()> {
        let current = &mut self.config;
        if !self.dirty && *current == config && self.file.exists() {
            return Ok(());
        }
        fs::create_dir_all(self.file.parent().unwrap())?;
        let tmp = self
            .file
            .with_extension(format!("{}.tmp", std::process::id()));
        let data = serde_json::to_vec_pretty(&config)?;
        let write = || -> io::Result<()> {
            use io::Write;
            let mut file = fs::File::create(&tmp)?;
            file.write_all(&data)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, &self.file)
        };
        if let Err(e) = write() {
            let _ = fs::remove_file(tmp);
            return Err(e);
        }
        self.dirty = false;
        *current = config;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn import_once() {
        let dir = std::env::temp_dir().join(format!("xiaoxiao-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let old = dir.join("old.json");
        let file = dir.join("new.json");
        let data = r#"{"scale":1.2,"bounds":{"x":-200,"y":40},"bubbleText":"你好","roam":false,"alwaysOnTop":false}"#;
        fs::write(&old, data).unwrap();
        let mut store = Store::load(file.clone(), &old, 1.5).unwrap();
        let mut c = store.get();
        assert_eq!(c.position, Some((-300, 60)));
        assert!(!c.roam && !c.always_on_top);
        assert_eq!(c.bubble_text, "你好");
        assert!(!c.music);
        c.music = true;
        c.bubble_size = 115;
        c.bubble_color = 3;
        c.font_color = 5;
        c.bubble_text.clear();
        store.save(c.clone()).unwrap();
        assert_eq!(Store::load(file.clone(), &old, 1.).unwrap().get(), c);
        assert_eq!(fs::read_to_string(&old).unwrap(), data);
        fs::write(&file, "{").unwrap();
        assert_eq!(
            Store::load(file.clone(), &dir, 1.).unwrap().get(),
            Config::default()
        );
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 3);
        fs::write(&file, [0xff, 0xfe]).unwrap();
        let mut recovered = Store::load(file.clone(), &old, 1.).unwrap();
        recovered.save(Config::default()).unwrap();
        assert_eq!(
            parse(&fs::read_to_string(file).unwrap(), 1.).unwrap(),
            Config::default()
        );
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn current_format_keeps_physical_coordinates() {
        let c=parse(r#"{"position":[-380,250],"scale":1.2,"bubbleText":"笑笑","alwaysOnTop":false,"roam":false}"#,1.75).unwrap();
        assert_eq!(c.position, Some((-380, 250)));
        assert_eq!(c.bubble_text, "笑笑");
        assert!(!c.always_on_top && !c.roam);
        assert_eq!(parse(&serde_json::to_string(&c).unwrap(), 1.).unwrap(), c);
    }
    #[test]
    fn windows_utf8_bom_and_unicode_length() {
        let data = format!(
            "\u{feff}{{\"bubbleText\":\"{}\",\"music\":true}}",
            "笑😀".repeat(2001)
        );
        let config = parse(&data, 1.).unwrap();
        assert!(config.music);
        assert_eq!(config.bubble_text, "笑😀".repeat(2000));
    }

    #[test]
    fn failed_replace_can_be_retried() {
        let dir = std::env::temp_dir().join(format!("xiaoxiao-retry-{}", std::process::id()));
        let file = dir.join("config.json");
        fs::create_dir_all(&file).unwrap();
        let mut store = Store {
            dirty: false,
            file: file.clone(),
            config: Config::default(),
        };
        let changed = Config {
            music: true,
            ..Config::default()
        };
        assert!(store.save(changed.clone()).is_err());
        assert!(!store.get().music);
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir(&file).unwrap();
        store.save(changed.clone()).unwrap();
        assert_eq!(store.get(), changed);
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn wardrobe_defaults_and_bounds() {
        let c=parse(r#"{"look":{"outfit":11,"glasses":10,"neck":2,"hat":4,"hair":123456},"favorites":[{"outfit":12,"hair":16777216}]}"#,1.).unwrap();
        assert_eq!(
            c.look,
            crate::pet::style::Look {
                outfit: 11,
                hat: 4,
                glasses: 0,
                neck: 2,
                hair: 123456
            }
        );
        assert_eq!(c.favorites, vec![crate::pet::style::Look::default()]);
        assert_eq!(parse(&serde_json::to_string(&c).unwrap(), 1.).unwrap(), c);
        assert_eq!(
            parse(r#"{"scale":1.1}"#, 1.).unwrap().look,
            Default::default()
        );
    }
    #[test]
    fn limits() {
        let c = parse(r#"{"bubbleSize":150,"bubbleColor":6,"fontColor":-1}"#, 1.).unwrap();
        assert_eq!((c.bubble_size, c.bubble_color, c.font_color), (120, 0, 0));
        assert_eq!(zoom(0.3), 0.7);
        assert_eq!(zoom(1.5), 1.45);
        assert_eq!(zoom(1.1 + 0.1), 1.2);
        assert_eq!(parse("{}", 1.).unwrap(), Config::default());
    }
}
