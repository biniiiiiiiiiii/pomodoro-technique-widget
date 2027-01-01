# 历史性能测试

这些数据来自不同开发阶段，供比较常驻 WebView 和按需启动设置窗口的开销。新版的 12 款角色和主题设置尚未做同样时长的回归测试。

## Windows x64 发布版内存测试

使用原有 release 配置（opt-level = "s"，strip = true）和内嵌生产前端。调试版已退出。测试程序位于 release/Tomato.exe，需保留同目录的 WebView2Loader.dll。以下数据单位均为十进制 MB。每次采样重新枚举进程树，合计主进程和 6 个 WebView2 子进程。

| 状态 | 时长 | 样本数 | 私有驻留均值 / 峰值 | 私有提交均值 / 峰值 |
| --- | --- | --- | --- | --- |
| 准备专注 | 61.06 秒 | 32 | 83.36 / 84.46 | 157.37 / 158.54 |
| 专注倒计时 | 61.27 秒 | 33 | 84.62 / 87.29 | 157.95 / 160.54 |

私有驻留量使用 WorkingSetPrivate，只统计当前在物理内存中的进程私有页，排除共享页。私有提交量使用 PrivateBytes，与上次调试版口径一致（上次单位为 MiB）。倒计时期间主程序平均私有驻留 9.31 MB，子进程合计约 75.31 MB。两组采样的私有驻留均低于 100 MB，私有提交均超过目标。短测不覆盖启动瞬间、采样间隔内的瞬时峰值、长期运行和未来新增功能。

采样脚本和原始 CSV 在 benchmarks 目录。运行发布版后可通过 PowerShell 执行以下命令复测，使用新的 Label 以保留原始数据。

```powershell
.\benchmarks\measure.ps1 -AppId (Get-Process Tomato).Id -Label retest -Seconds 60
```

## 混合架构验证 · Windows x64

启动 hybrid/Buddy.exe，保持同目录的 icon.ico、Settings.exe 和 WebView2Loader.dll。默认开启伙伴模式。拖动番茄移动窗口，点击番茄打招呼，点击时间气泡开始或暂停，右键打开专注设置、切换阶段、重置、置顶和退出。时间设置保存在当前用户的本地目录，已有进度会保留，重置时使用新的专注时长。

常驻端使用 Rust、Win32 和 GDI 绘制，空闲时停止定时刷新。设置端由独立的 Tauri 2 + React 进程承载，设置窗口保存后退出，伙伴随后重新读取本地配置。原有全 WebView 版保留在 release 目录。构建前准备好 Rust、pnpm、Windows 开发环境和前端依赖，运行 build-hybrid.ps1。原生计时测试可用 cargo test --manifest-path native/Cargo.toml 执行。

| 状态 | 秒 / 样本 | 进程 | 私有驻留平均 / 峰值 MB | 私有提交平均 / 峰值 MB |
| --- | --- | --- | --- | --- |
| 空闲 | 61.63 / 33 | 1 | 6.88 / 6.91 | 8.92 / 8.97 |
| 倒计时 | 60.86 / 33 | 1 | 6.79 / 6.80 | 8.94 / 8.96 |
| 设置打开 | 21.25 / 12 | 8 | 88.29 / 88.32 | 163.47 / 163.50 |
| 关闭设置后继续计时 | 61.34 / 32 | 1 | 6.77 / 6.83 | 8.74 / 8.86 |

数据位于 benchmarks/hybrid-*.csv。与上次测试同为十进制 MB，每次采样重新统计子进程。可用 benchmarks/measure.ps1 -Native -AppId (Get-Process Buddy).Id -Label repeat 复测。私有驻留不含共享页。关闭设置后另一次点测含共享页的工作集为 24.22 MB。

空闲测试默认隐藏任务栏图标。为让自动化工具识别窗口，交互测试在测试程序旁放置同名 .taskbar 文件，临时显示任务栏图标。采样后调整了设置窗口置顶顺序，并再次验证打开、应用时长和关闭操作。首次关闭后按进程 ID 核对过设置和 WebView2 子进程均已退出。

30 MB 目标在本机常驻阶段达成，设置窗口打开期间超出。数据不涵盖长期运行、瞬时峰值、复杂动画、多屏不同缩放和其他系统。原生绘制部分仅适用于 Windows，移植时需要其他平台的窗口和渲染实现。

## 伙伴模式复测

原生程序与设计稿共用 design/sprite.js 和 design/produce.js。node design/atlas.mjs 从角色数据和 src/themes.json 生成 native/src/buddy.idx 与 native/src/colors.rgb。修改后运行 node design/preview.mjs 生成交互稿，再用 build-hybrid.ps1 更新原生程序。Windows 发布版专注计时 60.66 秒，32 个样本，单进程私有驻留均值 6.98 MB，峰值 7.00 MB，私有提交峰值 8.95 MB。原始数据见 benchmarks/hybrid-partner.csv。测试期间为定位窗口临时显示任务栏图标。
