# 笑笑桌宠

笑笑是一只用 Rust 和 Slint 编写的 Windows 桌宠。她会在桌面上散步、打盹、唱歌，也会在你点她时蹦一下，说句俏皮话。

[下载发布版](https://github.com/MetalSO/XiaoXiao-Desktop-Pet/releases) · [开发与打包](#windows-开发和打包) · [添加角色动作](#添加角色动作)

下载发布页中的 EXE，双击即可运行。角色、音乐和界面都已内嵌，无需安装 WebView2。

## 常用操作

| 操作 | 效果 |
| --- | --- |
| 单击笑笑 | 弹跳并说话，或唤醒睡着的笑笑 |
| 按住拖动 | 调整位置，松手后记住新位置 |
| 右键笑笑 | 直接选择吃饭、洗澡、游泳、跳舞、唱歌或睡觉 |
| 右键 → 设置 | 调整气泡、台词、学说话、背景音乐、自由走动和置顶，或重置位置 |
| 右键 → 设置 → 桌宠大小 | 在 70% 到 145% 之间缩放，或恢复到 100% |
| 单击托盘图标 | 隐藏或显示笑笑，重复启动也能唤回窗口 |
| 右键托盘图标 | 打开菜单或退出程序 |

在右键菜单里选择洗澡、游泳、唱歌或跳舞，单击或拖动可提前结束。唱《国际歌》时有 16 秒同步歌词，跳舞时会跟着《Never Gonna Give You Up》的 6.5 秒合成器旋律踏步、摆臂。

背景音乐默认关闭，开启后会循环播放并记住设置。隐藏笑笑时音乐停止，唱歌和跳舞期间会暂停，动作结束后按当前设置恢复。

在「设置 → 气泡外观」中，可将气泡和文字一起缩放到 80%～120%，并分别选择字体颜色和气泡颜色。面板会实时预览效果，点击「保存」后生效。「恢复默认」只重置气泡外观。

选择「设置 → 自定义气泡文字」可以编辑台词，每行一句，总计最多 4000 字。编辑器会实时显示字数，留空保存即可恢复默认台词。按 Esc 取消编辑。如果笑笑靠着屏幕边缘，编辑器会临时移入屏幕，关闭后笑笑回到原位。

## 学说话

右键笑笑进入「设置 → 学说话」，或右键托盘图标选择「学说话」，勾选「开启学说话（使用麦克风）」。看到「麦克风已开启」后说一句话，停顿约 0.6 秒，笑笑就会复读，单次最多录 10 秒。默认使用「可爱」，也可选「原声」「搞怪」或「低沉」。变声会同时改变音调和语速。

学说话默认关闭，开关和音色会随设置保存，开启后下次启动会自动监听。程序使用系统默认录音和播放设备，声音只在本机内存中处理，不保存录音。监听和复读期间暂停背景音乐。复读、隐藏、编辑台词、调整气泡外观或执行吃饭、睡觉、洗澡、游泳、唱歌或跳舞动作时暂停监听，回到待机后恢复。要停止监听，取消勾选即可。

声音检测依据音量，持续的环境噪声也可能触发复读。若无法开启，请检查 Windows 麦克风访问权限和默认音频设备。

## Windows 开发和打包

需要 Windows、Rust MSVC 工具链（版本见 `rust-toolchain.toml`）、Visual C++ Build Tools 和 Windows SDK。界面使用 Slint 的 Winit 后端和 FemtoVG 渲染器，需要可用的 OpenGL 驱动。

```powershell
cargo run
rustup component add rustfmt clippy
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
.\scripts\rebuild.ps1
```

更新项目后，用 `.\scripts\rebuild.ps1` 重建发布版，或用 `.\scripts\rebuild.ps1 -Profile dev` 重建调试版。脚本先让 Cargo 清理本地 `target/` 中笑笑桌宠对应模式的旧产物，再重新编译。第三方依赖、另一种构建模式和 `release/` 中的历史发布包会保留。清理只随脚本执行，直接运行 `cargo run` 或 `cargo build` 仍使用增量构建。

发布文件是 `target/release/xiaoxiao-pet.exe`。图标、界面、音频和角色图片已嵌入程序，可单独复制这个文件，无需 Node.js 或 WebView2。

## 配置

配置保存在 `%APPDATA%\com.xiaoxiao.desktop-pet\pet-config.json`。新配置不存在时，会尝试从 `%APPDATA%\笑笑桌宠\pet-config.json` 导入台词、缩放、置顶、走动和位置。旧配置保留。多屏缩放条件下若位置有偏差，可在托盘菜单中重置位置。

## 目录结构

| 路径 | 职责 |
| --- | --- |
| `src/main.rs` | 启动 Slint，绑定界面事件和定时器 |
| `src/app.rs` | 协调点击、拖动、走动、待机、吃饭和睡觉 |
| `src/motion.rs` | 计算缩放位置、走动时机和移动距离 |
| `src/audio.rs`、`src/voice.rs` | 管理音乐播放、声音检测和变声复读 |
| `src/pet/dance.rs` | 生成舞蹈动作帧和命中蒙版 |
| `src/pet/mod.rs` | 加载角色、选择动作帧、计算姿态和像素命中 |
| `src/window.rs` | 对接 Windows 工作区、鼠标和单实例唤回 |
| `src/tray.rs` | 创建托盘和右键菜单 |
| `src/config.rs` | 读取、迁移和保存用户设置 |
| `ui/pet.slint` | 绘制角色、气泡和台词编辑器 |
| src/pet/manifest.rs | 构建和运行时共用的角色清单解析与校验 |
| ssets/ | 角色素材（pet/）、音频（udio/）和图标（icons/） |
| uild.rs | 校验动作绑定和帧路径，嵌入素材并编译界面 |

## 添加角色动作

在 `assets/pet/actions/` 下为动作建立目录，放入画布大小一致、角色位置对齐的透明 PNG。编辑同一角色的 `manifest.json`，例如把点击绑定到三帧挥手动画：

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
