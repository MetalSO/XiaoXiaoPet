# 笑笑桌宠

一个轻巧、透明、会在桌面上晃来晃去的笑笑桌宠。

**谁不想急头白脸地在自己桌面养一只笑笑呢？**

这个项目使用 `Rust + Slint` 实现，把笑笑放进一个透明无边框窗口里。她会待在桌面上陪你写代码、发呆、摸鱼，也会在你点击她的时候蹦一下、冒出一句小台词。

## 有什么好玩

- 透明无边框窗口，看起来就像笑笑真的站在桌面上。
- 可以用鼠标拖来拖去，把笑笑摆到你喜欢的位置。
- 点击笑笑会触发弹跳和气泡台词。
- 待机时会呼吸、漂浮、轻轻摇晃，偶尔点头、伸懒腰或自己说句话。
- 右键菜单可以隐藏、重置位置、放大、缩小、切换置顶。
- 托盘菜单可以快速显示、隐藏或退出。
- 位置、缩放和置顶状态会保存在本地，下次打开还能接着养。

右键笑笑可以喂饭、哄睡、开关自由走动，也可以编辑气泡台词。每行一句，留空保存即可恢复默认台词。点击睡着的笑笑可以唤醒她。单击托盘图标可以显示或隐藏笑笑，重复启动会唤回已有窗口。

## Windows 开发和打包

需要 Windows、Rust MSVC 工具链（版本见 `rust-toolchain.toml`）、Visual C++ Build Tools 和 Windows SDK。界面使用 Slint 的 Winit 后端和 FemtoVG 渲染器，需要可用的 OpenGL 驱动。

```powershell
cargo run
cargo test
cargo build --release
```

发布文件是 `target/release/xiaoxiao-pet.exe`。图标、界面和角色图片已嵌入程序，可单独复制这个文件，无需 Node.js 或 WebView2。

## 配置和源码

配置保存在 `%APPDATA%\com.xiaoxiao.desktop-pet\pet-config.json`。新配置不存在时，会尝试从 `%APPDATA%\笑笑桌宠\pet-config.json` 导入台词、缩放、置顶、走动和位置。旧配置保留。多屏缩放条件下若位置有偏差，可在托盘菜单中重置位置。

| 文件 | 职责 |
| --- | --- |
| `src/main.rs` | 启动 Slint，绑定界面事件和定时器 |
| `src/app.rs` | 协调点击、拖动、走动、待机、吃饭和睡觉 |
| `src/pet.rs` | 加载角色、选择动作帧、计算姿态和像素命中 |
| `src/window.rs` | 对接 Windows 工作区、鼠标和单实例唤回 |
| `src/tray.rs` | 创建托盘和右键菜单 |
| `src/config.rs` | 读取、迁移和保存用户设置 |
| `ui/pet.slint` | 绘制角色、气泡和台词编辑器 |
| `build.rs` | 校验动作绑定和帧路径，嵌入素材并编译界面 |

## 添加角色动作

在 `assets/pets/xiaoxiao/actions/` 下为动作建立目录，放入画布大小一致、角色位置对齐的透明 PNG。编辑同一角色的 `manifest.json`，例如把点击绑定到三帧挥手动画：

```json
{
  "actions": {
    "wave": {
      "frames": ["actions/wave/1.png", "actions/wave/2.png", "actions/wave/3.png"],
      "fps": 9,
      "loop": false
    }
  },
  "on": { "click": "wave" }
}
```

将示例字段合并到已有配置中即可。帧按列表顺序播放，可以重复使用；拖动期间循环播放的动作绑定到 `drag`，设置 `loop: true`。拖动结束或取消后回到待机。未绑定动作时沿用原有互动。构建时会检查待机图、动作绑定和帧文件，缺失时会报告对应路径或动作名。使用 `cargo run` 预览，修改素材后重新运行 `cargo build --release` 生成便携版。

**喜欢的话可以给我点点star**  
: P
