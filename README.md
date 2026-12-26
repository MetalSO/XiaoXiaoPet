<div align="center">

<img src="assets/pet/idle.png" width="108" alt="笑笑">

# 笑笑桌宠

可以换装、散步、唱歌、跳舞，还会学你说话的 Windows 桌宠。

[**下载最新版**](https://github.com/MetalSO/XiaoXiaoPet/releases/latest) · [更新记录](https://github.com/MetalSO/XiaoXiaoPet/releases) · [反馈问题](https://github.com/MetalSO/XiaoXiaoPet/issues)

</div>

在发布页下载 `.exe`，双击即可运行。角色和音频已内嵌，无需安装。升级时先从托盘退出旧版，再打开新版，原有设置会保留。

## 和笑笑互动

| 操作 | 效果 |
| --- | --- |
| 单击笑笑 | 听一句台词、唤醒或结束固定姿势，连点还能看到生气的表情 |
| 按住拖动 | 移动笑笑，松手后记住位置 |
| 右键笑笑 | 打开衣柜、选择姿势或桌面互动，也能吃饭、洗澡、游泳、跳舞、唱歌、学说话或睡觉 |
| 单击托盘图标 | 隐藏或显示笑笑 |
| 右键托盘图标 | 打开衣柜或设置、重置位置或退出 |

**学说话**默认关闭。右键选择「学说话」并开启麦克风，可选原声、可爱、搞怪或低沉。说完稍停，笑笑就会复读。每次最多录 10 秒，声音仅在本机内存中处理。开启状态会保留到下次启动，可随时在同一菜单关闭。

## 换装与收藏

右键笑笑或托盘图标，打开「衣柜」。从 12 套服装里挑一套，搭配头饰、眼镜和颈饰。再次点击已选配饰即可取下。发色有 8 个预设，也能用滑块调色。

左侧可切换姿势和表情预览。试试「随机搭配」，喜欢就点「收藏穿搭」，最多收藏 12 套。点「穿上」保存穿搭和收藏，按 Esc 或取消放弃本次修改。预览姿势和表情不会固定到桌面上。

<p align="center"><img src="docs/wardrobe.png" width="660" alt="笑笑衣柜，左侧预览牛仔外套和黑框眼镜，右侧展示 12 套服装"></p>

## 姿势与桌面互动

- **右键 → 姿势**　选择正面站立、侧身、盘坐、侧躺或睡觉。单击笑笑或选择「自由活动」即可恢复。
- **右键 → 桌面互动**　让笑笑左右追鼠标 10 秒、落到工作区底部坐下，或坐到同屏窗口上沿。窗口上方要留够空间，移动窗口时笑笑会跟着走。
- **自由活动时**　笑笑会转身、盘坐、侧躺和打盹。鼠标靠近能唤醒打盹的笑笑，手动选择睡觉后需要单击唤醒。

## 设置

右键笑笑或托盘图标，选择「设置」。切换标签会保留草稿，点击「保存」统一应用，按 Esc 放弃修改。

- **气泡外观**　调整大小（80%～120%）、字体颜色和背景色，用自己的第一句台词预览效果。
- **气泡台词**　每行一句，共 4000 字。留空保存即可恢复默认台词。
- **桌宠与行为**　缩放笑笑（70%～145%），设置置顶、自由走动、背景音乐或重置位置。

<p align="center"><img src="docs/settings.png" width="420" alt="气泡外观设置，包含台词预览、缩放滑块和两组色板"></p>

<details>
<summary>本地配置与开发</summary>

配置文件位于 `%APPDATA%\com.xiaoxiao.desktop-pet\pet-config.json`。

使用 Windows、Rust MSVC、Visual C++ Build Tools 和 Windows SDK 构建。运行需要支持 OpenGL 的显卡驱动。

```powershell
cargo run --locked
cargo test --locked
cargo build --release --locked
```

输出文件为 `target/release/xiaoxiao-pet.exe`。修改[角色动作](assets/pet/manifest.json)或[界面](ui/pet.slint)后重新构建即可。需要清理旧产物时运行 [rebuild.ps1](scripts/rebuild.ps1)。

</details>
