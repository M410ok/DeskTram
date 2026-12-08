# DeskTram

> **Move windows between virtual desktops — with a shortcut, or by dragging a window to the top of the screen.**

A small, dependency-free Windows tray app written in Rust. It makes moving windows
between virtual desktops as fast as moving them with the mouse, and it works in both
Arabic (RTL) and English. It is especially useful on laptops and single-monitor setups,
where virtual desktops replace a second screen.

![DeskTram](docs/banner.png)

[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white)](#requirements)
[![Rust](https://img.shields.io/badge/Rust-1.80%2B-orange?logo=rust&logoColor=white)](#build-from-source)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Release](https://img.shields.io/github/v/release/M410ok/DeskTram?color=0b7bd6)](https://github.com/M410ok/DeskTram/releases/latest)

## Why DeskTram

Windows can switch virtual desktops with `Win+Ctrl+Arrows`, but moving *the current
window* to another desktop has no native shortcut. DeskTram adds exactly that — plus a
visual desktop picker that appears exactly when you need it.

- **One shortcut** to move the focused window.
- **One gesture** (drag to the top edge) to pick a desktop with the mouse.
- **One click** (navigation mode) to switch without moving any window.

## Features

- **Keyboard:** configurable shortcut to move the focused window (default `Win+Shift+Left/Right`).
- **Drag picker:** drag any window to the top of the screen and drop it on a desktop.
- **`Ctrl+Alt` while dragging:** show the picker immediately.
- **Navigation mode:** hold `Ctrl+Alt`, or move the mouse to the top edge, then click a
  desktop to switch only.
- **OSD:** shows the desktop name and the app name.
- **Bilingual:** follows the Windows UI language (Arabic with RTL layout, or English).
- **Per-monitor DPI aware** (FHD / 2K / 4K).
- **Tray menu:** change shortcut (with available/reserved status), open log folder,
  about, start with Windows, exit.
- **Single instance**, rotating log file, and `--diagnose` report for support.

## Shortcuts

| Shortcut | Action |
|---|---|
| `Win+Shift+Left / Right` | Move the current window to the desktop on the left / right |
| `Ctrl+Alt` (hold, no drag) | Open the picker — switch only |
| `Ctrl+Alt` while dragging a window | Open the picker — move the window with you |
| Drag a window to the top edge | Open the picker automatically |
| Move the mouse to the top edge | Open the picker without dragging |
| `Win+Ctrl+Left / Right` | Windows built-in desktop switching |

> In the Arabic (RTL) UI the arrow direction is reversed: `Left` = next desktop.
> The default shortcut is intercepted because Windows reserves `Win+Shift+Arrows` for
> moving windows between monitors. Alternatives: `Ctrl+Alt` or `Ctrl+Shift`.

## Install

1. Download **`DeskTram-?-win64.zip`** from [Releases](https://github.com/M410ok/DeskTram/releases/latest).
2. Extract it anywhere and run `DeskTram.exe` (or `run.cmd`).
3. The app appears in the notification area (it may be hidden under the `^` overflow).
4. Optional: run `install.cmd` to start it with Windows.

If you cannot find the icon, run:

```powershell
DeskTram.exe --menu    # open the menu at the mouse cursor
DeskTram.exe --about   # show the shortcut cheat sheet
```

## Requirements

| Windows | Build | Status |
|---|---|---|
| Windows 10 2004–22H2 | 19041–19045 | Supported, tested |
| Windows 11 24H2 / 25H2 / 26H2 | 26100+ | Supported, tested |
| Windows 11 21H2 / 22H2 / 23H2 | 22000–22631 | Not supported (clear message) |

See [`docs/builds.md`](docs/builds.md) for the COM interfaces and vtable slots used per build.

## Command line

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

## Build from source

```powershell
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
```

Requirements: Rust 1.80+ (MSVC toolchain) and the Windows SDK (for `rc.exe`, which
embeds the icon and version info).

```text
crates/
  core/    COM access, build profiles, window queries, locales, config
  hooks/   shortcut parsing, window move/size tracking
  ui/      overlay layout and theme constants
  app/     the binary: lifecycle, tray, hotkeys, picker, CLI
packaging/ wrapper .cmd scripts shipped next to the exe
docs/      architecture, overlay, builds, config, privacy
```

## Configuration

`%APPDATA%\DeskTram\config.json` is created on first save. See [`docs/config.md`](docs/config.md).

## Privacy and security

- **No network access. No telemetry. No data collection.**
- Runs with normal user rights (no administrator required).
- Uses a low-level keyboard hook (`WH_KEYBOARD_LL`) for the reserved shortcut, which
  is why some heuristic scanners may raise a false positive.
- The binary is currently **unsigned**; verify the published SHA256 before running.
- See [`docs/privacy.md`](docs/privacy.md).

## Administrator windows (UIPI)

DeskTram runs **without administrator rights** by design: least privilege, no UAC
prompt, and a normal per-user autostart entry.

Windows blocks lower-privilege processes from touching higher-privilege windows (UIPI),
so **windows of apps running as administrator cannot be moved** while DeskTram runs
normally. Switching desktops still works; only moving those windows is blocked.

If you need to move elevated windows, open the tray menu:

- **Restart as administrator** - relaunches DeskTram elevated (one UAC prompt).
- **Start elevated at logon** - registers a scheduled task that starts DeskTram
  elevated at sign-in without a prompt; disable it from the same menu.

Trade-off: while elevated, DeskTram can move every window, but starting it manually
requires a UAC prompt unless the scheduled task is enabled. Running elevated is
optional and never required for normal use.

## Troubleshooting

- Run `diagnose.cmd`, then send `%LOCALAPPDATA%\DeskTram\diagnose.txt` and `log.txt`.
- Report issues at [GitHub Issues](https://github.com/M410ok/DeskTram/issues).
- Include your Windows build, number of monitors, and the exact steps to reproduce.

## License

MIT — see [LICENSE](LICENSE).

---

## نبذة عربية

**DeskTram** أداة صغيرة تعمل في منطقة الإشعارات لنقل نوافذ التطبيقات بين أسطح مكتب ويندوز:

- `Win+Shift+←/→` لنقل النافذة الحالية إلى السطح التالي أو السابق (قابل للتغيير من التراي).
- اسحب أي نافذة إلى أعلى الشاشة، ثم أفلتها على السطح المطلوب.
- أثناء السحب: `Ctrl+Alt` لإظهار الشريط فورًا. بدون سحب: ثبّت `Ctrl+Alt` أو مرّر الماوس
  على الحافة العلوية، ثم انقر على السطح للانتقال فقط.
- واجهة عربية/إنجليزية تلقائيًا حسب لغة النظام، مع دعم الشاشات عالية الدقة.
- لا تتصل بالإنترنت ولا تجمع أي بيانات.

**التنزيل:** من صفحة [الإصدارات](https://github.com/M410ok/DeskTram/releases/latest)
(Windows 10 بناء 19041+ أو Windows 11 بناء 26100+). الترخيص MIT.
