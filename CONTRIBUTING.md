# 参与番茄伙伴

欢迎提交小改动。一个可复现的显示问题、一张角色草图或一个边界测试，都能帮助项目往前走。

## 从哪里改

| 路径 | 内容 |
| --- | --- |
| `design/sprite.js`、`design/produce.js` | 共用表情、动作、道具和角色轮廓 |
| `src/themes.json` | 12 套配色，按角色顺序排列 |
| `src/Settings.tsx`、`src/settings.css` | 时间、外观和提醒设置 |
| `src-tauri/src/` | Tauri 设置进程，以及两端共享的时钟、配置和消息协议 |
| `native/src/` | Win32 窗口、绘制、缩放、托盘、提醒与设置预览 |
| `benchmarks/` | 内存采样脚本和早期对照数据 |

## 修改像素角色

1. 在浏览器打开 `design/produce.html`，修改角色绘制代码后刷新。查看待机、专注、暂停、短休、长休和完成六种状态。
2. 检查 56 × 48 像素原图和放大效果。重点看叶尖、眼睛和手是否被耳机或毯子遮挡。
3. 运行 `node design/atlas.mjs`，将更新后的 `native/src/buddy.idx` 与 `native/src/colors.rgb` 随源文件一起提交。请勿手改二进制图集。
4. 新增角色时，还要同步检查 `native/src/character.rs`、`theme.rs`、`settings.rs` 中的角色顺序、数量和取值范围。保持旧角色的配置键不变。

请使用你有权按项目许可提交的素材。修改角色时，附上原尺寸和放大后的效果图会让评审更容易。

## 构建与验证

在 Windows 上按 [README](README.md#从源码运行) 配置环境，然后在仓库根目录运行与改动相关的检查。

```powershell
node design/atlas.mjs
pnpm build
cargo test --release --locked --manifest-path native/Cargo.toml
cargo fmt --manifest-path native/Cargo.toml -- --check
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
```

原生测试默认跳过两项需要真实桌面的系统测试。使用带有 Explorer 的 Windows 桌面时，可在测试命令末尾追加 `-- --include-ignored`，这会实际显示测试通知并播放系统提示音。

涉及进程通信或窗口交互时，运行 `.\build-hybrid.ps1` 后启动 `.\hybrid\Buddy.exe`。建议检查专注中切换角色、取消还原、保存后重启和隐藏到托盘。测试时请避免提交本机路径、私人截图或个人配置。

## 提交变更

从自己的 Fork 新建分支。每个 PR 尽量只解决一个问题，说明改动原因、验证步骤和未覆盖的情况。如果涉及新的操作系统、配置格式或较大的交互改动，可以先开 Issue 讨论方案。
