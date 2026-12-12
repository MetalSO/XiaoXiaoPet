# 笑笑桌宠

一个轻巧、透明、会在桌面上晃来晃去的笑笑桌宠。

**谁不想急头白脸地在自己桌面养一只笑笑呢？**

这个项目使用 `Tauri 2 + Rust + TypeScript` 实现，把笑笑放进一个透明无边框窗口里。她会待在桌面上陪你写代码、发呆、摸鱼，也会在你点击她的时候蹦一下、冒出一句小台词。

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

需要 Node.js、Rust MSVC 工具链（版本见 rust-toolchain.toml）、Visual C++ Build Tools、Windows SDK 和 WebView2。

- 运行 `npm ci` 安装前端依赖。
- 运行 `npm run dev` 构建前端并启动桌宠，修改代码后需重新运行。
- 运行 `npm test` 检查 TypeScript、构建素材并执行 Rust 测试。
- 运行 `npm run dist` 生成 Windows 便携版，输出到 `release/`。目标电脑需要 WebView2 运行时。

## 配置和源码

配置保存在 `%APPDATA%\com.xiaoxiao.desktop-pet\pet-config.json`。新配置不存在时，会尝试从 `%APPDATA%\笑笑桌宠\pet-config.json` 导入台词、缩放、置顶、走动和位置。旧配置保留。多屏缩放条件下若位置有偏差，可在托盘菜单中重置位置。

- `src-tauri/src/` 包含窗口、系统托盘、菜单和配置读写。
- `src/renderer/` 包含页面、动画、鼠标命中检测和 Tauri 通信。
- `assets/pets/xiaoxiao/` 包含角色图片和动作配置。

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

将示例字段合并到已有配置中即可。帧按列表顺序播放，可以重复使用；拖动期间循环播放的动作绑定到 `drag`，设置 `loop: true`。拖动结束或取消后回到待机。未绑定动作时沿用原有互动。构建时会检查待机图、动作绑定和帧文件，缺失时会报告对应路径或动作名。使用 `npm run dev` 预览，使用 `npm run dist` 生成包含素材的 Windows 便携版。

**喜欢的话可以给我点点star**  
: P
