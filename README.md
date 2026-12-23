<div align="center">

<img src="assets/pet/idle.png" width="108" alt="笑笑">

# 笑笑桌宠

会散步、唱歌、跳舞，还会学你说话的 Windows 桌宠。

[**下载最新版**](https://github.com/MetalSO/XiaoXiaoPet/releases/latest) · [更新记录](https://github.com/MetalSO/XiaoXiaoPet/releases) · [反馈问题](https://github.com/MetalSO/XiaoXiaoPet/issues)

</div>

在发布页下载 `.exe`，双击即可运行。角色和音频已内嵌，无需安装。升级时先从托盘退出旧版，再打开新版，原有设置会保留。

## 和笑笑互动

| 操作 | 效果 |
| --- | --- |
| 单击笑笑 | 听她说一句话，或叫醒她 |
| 按住拖动 | 移动笑笑，松手后记住位置 |
| 右键笑笑 | 吃饭、洗澡、游泳、跳舞、唱歌、学说话或睡觉 |
| 单击托盘图标 | 隐藏或显示笑笑 |
| 右键托盘图标 | 打开设置、重置位置或退出 |

**学说话**默认关闭。右键选择「学说话」并开启麦克风，可选原声、可爱、搞怪或低沉。说完稍停，笑笑就会复读。每次最多录 10 秒，声音仅在本机内存中处理。开启状态会保留到下次启动，可随时在同一菜单关闭。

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
