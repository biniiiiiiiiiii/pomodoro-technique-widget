# 🍅 番茄伙伴 · Tomato Buddy

一款常驻 Windows 桌面的像素番茄钟。开始专注，伙伴戴上耳机。到了休息时间，它裹上小毯子，等你一起放松。

**[⬇ 下载 Windows x64 免安装版](https://github.com/biniiiiiiiiiii/pomodoro-technique-widget/releases/latest/download/Tomato-Buddy-Windows-x64.zip) · [最新版说明](https://github.com/biniiiiiiiiiii/pomodoro-technique-widget/releases/latest) · [SHA-256 校验文件](https://github.com/biniiiiiiiiiii/pomodoro-technique-widget/releases/latest/download/Tomato-Buddy-Windows-x64.zip.sha256)**

完整解压 ZIP，打开 `TomatoBuddy` 文件夹，双击 **`Buddy.exe`** 即可使用。请保留同目录的其他文件。

**[一句话安装](#让-agent-一句话安装) · [运行截图](#运行截图) · [从源码运行](#从源码运行) · [使用指南](docs/usage.md) · [参与开发](CONTRIBUTING.md) · [MIT](LICENSE)**

| 伙伴模式 · 番茄 | 胶囊模式 · 蓝莓 | 极简模式 · 西兰花 |
| :---: | :---: | :---: |
| ![番茄戴着耳机专注，底部展开快捷工具条](docs/screenshots/focus.jpg) | ![蓝莓头像和倒计时并排显示在胶囊内](docs/screenshots/capsule.jpg) | ![极简模式只显示剩余时间和暂停键](docs/screenshots/minimal.jpg) |

## 让 Agent 一句话安装

在 **Windows** 上，把下面这句话复制给能访问本机文件、联网并执行终端命令的编程 Agent（例如 Codex）。

```text
请从 https://github.com/biniiiiiiiiiii/pomodoro-technique-widget/releases/latest 下载番茄伙伴最新版 Tomato-Buddy-Windows-x64.zip 和同名 .sha256 文件，核对 SHA-256 一致后解压到当前用户的应用目录，为 Buddy.exe 创建桌面快捷方式并启动验证，不要下载源码或编译。
```

免安装版适用于 Windows x64，无需 Node.js、Rust 或其他编译工具。若设置窗口无法打开，请检查 [Microsoft Edge WebView2 运行时](https://developer.microsoft.com/microsoft-edge/webview2/)。

**更新已有版本**时，先从托盘退出旧版，再解压并替换程序文件。偏好设置保存在 `%LOCALAPPDATA%\TomatoBuddy`。

**想顺便选个角色？** 可以在提示词末尾加一句「启动后帮我选蓝莓，切到胶囊模式，设置为专注 25 分钟、短休 5 分钟并保存」。这一步需要 Agent 支持桌面操作。

## 运行截图

以下画面来自 Windows 发布版。小组件在白色背景上以 150% 显示，实际使用时窗口背景透明。点击图片可以查看原图。

| 待机 · 准备开始 | 暂停 · 捧杯歇一会儿 | 短休 · 盖上小毯子 |
| :---: | :---: | :---: |
| ![待机时默认专注时长为 25 分钟](docs/screenshots/ready.jpg) | ![暂停时保留当前进度](docs/screenshots/paused.jpg) | ![短休息时按钮变绿，工具条可切回专注](docs/screenshots/break.jpg) |

打开**设置**，可以修改计时安排、实时预览角色主题，也可以单独关闭提示音，保留系统通知。

| 时间设置 | 外观设置 | 提醒设置 |
| :---: | :---: | :---: |
| ![专注、短休、长休时长和长休间隔](docs/screenshots/time.jpg) | ![12 款角色、展示模式、缩放和工具条位置](docs/screenshots/appearance.jpg) | ![分别控制专注和休息结束时的系统通知与声音](docs/screenshots/reminders.jpg) |

## 选一位伙伴，开始第一轮

点击时间或播放键，开始 **25 分钟专注**。倒计时结束后，点击气泡进入 5 分钟短休息。每完成 4 轮专注，下一次休息延长到 15 分钟。你可以在设置里修改这些时间。

| 你想做什么 | 怎么操作 |
| --- | --- |
| 给桌面多留一点空间 | 右键切换伙伴、胶囊或极简模式。拖动时间或头像调整位置 |
| 换个角色和配色 | 打开「设置 → 外观设置」。点击角色，桌面、工具条和菜单一起换色。取消即可还原 |
| 微调大小 | 拖动悬停工具条上的百分比，或按住 Ctrl 滚动滚轮。支持 50% 到 300% |
| 隐藏窗口，保留提醒 | 单击托盘图标。后台继续计时，专注和休息可分别开关通知与声音 |

程序会记住角色、位置、大小和设置。**退出程序会结束本次计时**，临时收起请用托盘隐藏。

## 从源码运行

以下步骤供开发者使用。只想使用番茄钟，可以直接[下载免安装版](https://github.com/biniiiiiiiiiii/pomodoro-technique-widget/releases/latest/download/Tomato-Buddy-Windows-x64.zip)。

当前桌面版面向 **Windows x64**。macOS 和 Linux 的原生窗口与系统集成尚未实现。只想试试角色动画，可以下载源码后直接用浏览器打开 [design/produce.html](design/produce.html)，无需安装 Rust。

构建完整应用需要 Node.js、pnpm、Rust、Windows C++ 构建工具和 WebView2。可以先按 [Tauri 的 Windows 环境指南](https://v2.tauri.app/start/prerequisites/) 准备工具链。在 PowerShell 中执行以下命令。

```powershell
git clone https://github.com/biniiiiiiiiiii/pomodoro-technique-widget.git
cd pomodoro-technique-widget
pnpm install --frozen-lockfile
.\build-hybrid.ps1
.\hybrid\Buddy.exe
```

构建结果在 `hybrid/`。移动应用时，请把 `Buddy.exe`、`Settings.exe`、`WebView2Loader.dll` 和 `icon.ico` 放在一起。重新构建前请从托盘退出正在运行的版本。

> `pnpm tauri dev` 启动早期的 WebView 胶囊原型。要体验完整的桌面伙伴和实时设置，请使用上面的构建脚本。

## 为什么要分成两个进程？

番茄钟可能在桌面上待一整天，设置页通常只打开几分钟。

- **Buddy.exe** 用 Rust 和 Win32 绘制像素角色、计时器和工具条，同时负责托盘、提醒和快捷操作。计时依据单调时钟计算，界面刷新频率不会决定倒计时速度。
- **Settings.exe** 在打开设置时才启动。Tauri、React 和 TypeScript 负责外观预览与表单，窗口关闭后设置进程退出。

早期伙伴版的一次 Windows x64 测试中，约 60 秒专注计时的平均私有驻留内存为 **6.98 MB**。这个数字不包含共享内存，也不代表打开设置时的开销。详见[测试条件、原始数据和复测方法](benchmarks/README.md)。

## 一起做下一个伙伴

![番茄、胡萝卜、西兰花等 12 款果蔬伙伴，以及专注、暂停和休息时的像素表情](design/produce.png)

[查看 12 款伙伴的全部动作](design/produce-states.png)

想先试一个很小的改动？在 [design/produce.js](design/produce.js) 里找到草莓，调整一颗籽的位置，刷新本地的 `design/produce.html`，就能检查它戴耳机、捧杯子、盖毯子时的样子。

| 你感兴趣的方向 | 可以从这里开始 |
| --- | --- |
| 像素画和动效 | 给现有角色设计一个招手动作，附上 56 × 48 原尺寸预览 |
| React 和交互 | 为角色选择区增加方向键导航，测试键盘焦点是否清晰 |
| Rust 和桌面开发 | 补充多显示器、不同 DPI 下的定位测试，或讨论 macOS 与 Linux 的窗口适配 |
| 使用反馈 | 记录重现步骤、系统缩放比例和期望结果，帮助我们复现问题 |

欢迎通过 [Issues](https://github.com/biniiiiiiiiiii/pomodoro-technique-widget/issues) 提想法或报告问题。准备提 PR 时，请看 [贡献指南](CONTRIBUTING.md)，里面有目录索引、图集生成和测试命令。

## 许可

本项目采用 [MIT 许可证](LICENSE)。欢迎使用、修改和分发，请保留版权声明和许可文本。
