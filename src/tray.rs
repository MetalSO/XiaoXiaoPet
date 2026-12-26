use crate::voice::Effect;
use crate::{config::Config, window};
use slint::winit_030::winit::window::Window;
use tray_icon::menu::Submenu;
use tray_icon::{
    menu::{CheckMenuItem, ContextMenu, Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

pub struct Tray {
    _icon: TrayIcon,
    toggle: MenuItem,
    popup: Menu,
    mimic: CheckMenuItem,
    effects: [CheckMenuItem; 4],
}

fn item(id: &str, label: &str) -> MenuItem {
    MenuItem::with_id(id, label, true, None)
}

impl Tray {
    pub fn new(c: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        let png = image::load_from_memory(include_bytes!("../assets/icons/tray.png"))?.into_rgba8();
        let (w, h) = png.dimensions();
        let toggle = item("toggle", "隐藏笑笑");
        let mimic =
            CheckMenuItem::with_id("mimic", "开启学说话（使用麦克风）", true, c.mimic, None);
        let effects = Effect::MENU.map(|(effect, id, name)| {
            CheckMenuItem::with_id(id, name, true, c.voice == effect, None)
        });
        let voice = Submenu::with_items(
            "学说话",
            true,
            &[
                &mimic,
                &PredefinedMenuItem::separator(),
                &effects[0],
                &effects[1],
                &effects[2],
                &effects[3],
            ],
        )?;
        let menu = Menu::with_items(&[
            &toggle,
            &item("wardrobe", "衣柜…"),
            &voice,
            &item("settings", "设置…"),
            &item("reset", "重置位置"),
            &PredefinedMenuItem::separator(),
            &item("quit", "退出"),
        ])?;
        let icon = TrayIconBuilder::new()
            .with_icon(Icon::from_rgba(png.into_raw(), w, h)?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("笑笑桌宠")
            .build()?;
        let popup = Menu::with_items(&[
            &item("wardrobe", "衣柜…"),
            &Submenu::with_items(
                "姿势",
                true,
                &[
                    &item("auto", "自由活动"),
                    &item("stand", "正面站立"),
                    &item("side", "侧身"),
                    &item("sit", "盘腿坐下"),
                    &item("lie", "侧躺撑头"),
                    &item("sleep", "躺下睡觉"),
                ],
            )?,
            &Submenu::with_items(
                "桌面互动",
                true,
                &[
                    &item("follow", "追鼠标（10 秒）"),
                    &item("fall", "落到任务栏"),
                    &item("perch", "坐到窗口上沿"),
                ],
            )?,
            &PredefinedMenuItem::separator(),
            &item("eat", "吃饭"),
            &item("bath", "洗澡"),
            &item("swim", "游泳"),
            &item("dance", "跳舞"),
            &item("sing", "唱《国际歌》"),
            &voice,
            &item("sleep", "睡觉（点击唤醒）"),
            &PredefinedMenuItem::separator(),
            &item("settings", "设置…"),
            &PredefinedMenuItem::separator(),
            &item("toggle", "隐藏"),
            &item("quit", "退出"),
        ])?;
        Ok(Self {
            _icon: icon,
            toggle,
            popup,
            mimic,
            effects,
        })
    }
    pub fn sync_voice(&self, c: &Config) {
        self.mimic.set_checked(c.mimic);
        for (item, (effect, _, _)) in self.effects.iter().zip(Effect::MENU) {
            item.set_checked(c.voice == effect);
        }
    }
    pub fn show(&self, w: &Window, visible: bool) {
        w.set_visible(visible);
        if visible {
            w.set_minimized(false);
            w.focus_window();
        }
        self.toggle.set_text(if visible {
            "隐藏笑笑"
        } else {
            "显示笑笑"
        });
    }
    pub fn popup(&self, w: &Window) {
        // The menu and HWND both belong to this event-loop thread.
        unsafe {
            self.popup
                .show_context_menu_for_hwnd(window::hwnd(w) as isize, None);
        }
    }
    pub fn event(&self) -> Option<String> {
        if let Ok(event) = MenuEvent::receiver().try_recv() {
            return Some(event.id.0);
        }
        while let Ok(e) = TrayIconEvent::receiver().try_recv() {
            if matches!(
                e,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                return Some("toggle".into());
            }
        }
        None
    }
}
