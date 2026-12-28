# DeskTram

[English](README.md) · [العربية](README.ar.md) · **中文** · [Русский](README.ru.md)

> **在虚拟桌面之间移动窗口——可用快捷键，也可将窗口拖到屏幕顶部。**

一款用 Rust 编写的小巧、无依赖的 Windows 托盘应用。它让窗口在虚拟桌面之间
移动像用鼠标移动一样迅速，并同时支持阿拉伯语（RTL）和英语。它在笔记本以及
单显示器配置中尤其有用，因为在这类场景中，
虚拟桌面替代了第二块屏幕。

![DeskTram](docs/banner.png)

[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white)](#requirements)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust&logoColor=white)](#build-from-source)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Release](https://img.shields.io/github/v/release/M410ok/DeskTram?color=0b7bd6)](https://github.com/M410ok/DeskTram/releases/latest)

## 为什么选择 DeskTram

Windows 可以用 `Win+Ctrl+Arrows` 切换虚拟桌面，但把*当前窗口*移到另一个
桌面却没有原生快捷键。DeskTram 正是补上了这一点——还提供了
一个恰好在需要时出现的可视化桌面选择器。

- **一个快捷键**，移动当前聚焦的窗口。
- **一个手势**（拖到顶部边缘），用鼠标选择桌面。
- **一次点击**（导航模式），只切换桌面，不移动任何窗口。

## 功能

- **键盘：** 可配置的快捷键，用于移动当前聚焦的窗口（默认 `Win+Shift+Left/Right`）。
- **拖动选择器：** 把任意窗口拖到屏幕顶部，再把它放到某个桌面上。
- **拖动时按 `Ctrl+Alt`：** 立即显示选择器。
- **导航模式：** 按住 `Ctrl+Alt`，或把鼠标移到顶部边缘，然后点击
  某个桌面，仅切换桌面。
- **侧边导航（仅鼠标）：** 在未拖动任何窗口时，将光标停留在屏幕左边缘或右边缘
  500 毫秒，即可切换到该侧的桌面。光标会重新出现在对侧的前四分之一处（25% / 75%），
  并带有 Windows 原生的切换动画。
- **OSD：** 显示桌面名称和应用名称。
- **双语：** 跟随 Windows 界面语言（阿拉伯语使用 RTL 布局，或英语）。
- **每显示器 DPI 感知**（FHD / 2K / 4K）。
- **托盘菜单：** 更改快捷键（显示可用/已保留状态）、打开日志文件夹、
  关于、随 Windows 启动、退出。
- **单实例**、轮转日志文件，以及供支持使用的 `--diagnose` 报告。

## 快捷键

| 快捷键 | 操作 |
|---|---|
| `Win+Shift+Left / Right` | 将当前窗口移到左侧 / 右侧的桌面 |
| `Ctrl+Alt`（按住，不拖动） | 打开选择器——仅切换 |
| 拖动窗口时按 `Ctrl+Alt` | 打开选择器——带着窗口一起移动 |
| 将窗口拖到顶部边缘 | 自动打开选择器 |
| 将鼠标移到顶部边缘 | 不拖动即打开选择器 |
| 将鼠标移到左/右边缘（不拖动） | 500 毫秒后切换到相邻桌面；光标跳到对侧的对应四分之一处 |
| `Win+Ctrl+Left / Right` | Windows 内置的桌面切换 |

> 在阿拉伯语（RTL）界面中，箭头方向相反：`Left` = 下一个桌面。
> 默认快捷键会被拦截，因为 Windows 将 `Win+Shift+Arrows` 保留给
> 在显示器之间移动窗口。备选方案：`Ctrl+Alt` 或 `Ctrl+Shift`。

## 安装

1. 从 [Releases](https://github.com/M410ok/DeskTram/releases/latest) 下载 **`DeskTram-?-win64.zip`**。
2. 解压到任意位置并运行 `DeskTram.exe`（或 `run.cmd`）。
3. 应用会出现在通知区域（可能隐藏在 `^` 溢出区中）。
4. 可选：运行 `install.cmd` 使其随 Windows 启动。

如果找不到图标，请运行：

```powershell
DeskTram.exe --menu    # open the menu at the mouse cursor
DeskTram.exe --about   # show the shortcut cheat sheet
```

## 系统要求

| Windows | 内部版本 | 状态 |
|---|---|---|
| Windows 10 2004–22H2 | 19041–19045 | 受支持，已测试 |
| Windows 11 24H2 / 25H2 / 26H2 | 26100+ | 受支持，已测试 |
| Windows 11 21H2 / 22H2 / 23H2 | 22000–22631 | 不受支持（显示明确提示） |

各版本使用的 COM 接口和 vtable 槽位见 [`docs/builds.md`](docs/builds.md)。

## 命令行

```text
DeskTram.exe                 Run in the background
DeskTram.exe --install       Register autostart + launch
DeskTram.exe --uninstall     Remove autostart + close
DeskTram.exe --startup on|off
DeskTram.exe --hotkey win+shift|ctrl+alt|ctrl+shift
DeskTram.exe --menu          Open the tray menu at the cursor
DeskTram.exe --about         Show the shortcut cheat sheet
DeskTram.exe --diagnose      Compatibility report (saved to diagnose.txt)
DeskTram.exe --move <n>      Move the foreground window to desktop n
DeskTram.exe --version
```

## 从源代码构建

```powershell
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
```

要求：Rust 1.80+（MSVC 工具链）和 Windows SDK（用于 `rc.exe`，它
负责嵌入图标和版本信息）。

```text
crates/
  core/    COM access, build profiles, window queries, locales, config
  hooks/   shortcut parsing, window move/size tracking
  ui/      overlay layout and theme constants
  app/     the binary: lifecycle, tray, hotkeys, picker, CLI
packaging/ wrapper .cmd scripts shipped next to the exe
docs/      architecture, overlay, builds, config, privacy
```

## 配置

`%APPDATA%\DeskTram\config.json` 在首次保存时创建。请参见 [`docs/config.md`](docs/config.md)。

## 隐私与安全

- **无网络访问。无遥测。无数据收集。**
- 以普通用户权限运行（无需管理员）。
- 为保留的快捷键使用低级键盘钩子（`WH_KEYBOARD_LL`），
  因此部分启发式扫描器可能会误报。
- 该二进制文件目前**未签名**；运行前请核对公布的 SHA256。
- 请参见 [`docs/privacy.md`](docs/privacy.md)。

## 管理员窗口（UIPI）

DeskTram 按设计**不以管理员权限运行**：最小权限、不触发 UAC 提示，
并使用普通的每用户自启动项。

Windows 阻止低权限进程操作高权限窗口（UIPI），
因此在 DeskTram 以正常权限运行时，**以管理员身份运行的应用窗口无法移动**。
切换桌面仍然有效；只有移动这些窗口会被阻止。

如需移动提权窗口，请打开托盘菜单：

- **以管理员身份重启** - 以提权方式重新启动 DeskTram（一次 UAC 提示）。
- **登录时以提权方式启动** - 注册一个计划任务，在登录时以提权方式启动 DeskTram
  且不显示提示；可在同一菜单中禁用。

权衡：提权后，DeskTram 可以移动所有窗口，但手动启动它
需要 UAC 提示，除非已启用该计划任务。以提权方式运行是
可选的，正常使用从不需要。

## 故障排除

- 运行 `diagnose.cmd`，然后发送 `%LOCALAPPDATA%\DeskTram\diagnose.txt` 和 `log.txt`。
- 在 [GitHub Issues](https://github.com/M410ok/DeskTram/issues) 报告问题。
- 请附上 Windows 内部版本、显示器数量和具体的复现步骤。

## 许可证

MIT — 请参见 [LICENSE](LICENSE)。
