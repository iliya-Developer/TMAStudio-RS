# TMAStudio-RS

A native Rust desktop development, simulation, and debugging environment for Telegram Mini Apps — built from scratch with **GPUI (`gpui.rs`)**, **`gpui-component`**, and **`gpui-webview` (`wry`)** for **Linux, Windows, and macOS**.

## Downloads

Prebuilt binaries for **Linux (`x86_64`)**, **Windows (`x86_64`)**, and **macOS (`arm64` & `x86_64`)** are available on the [Releases](https://github.com/iliya-Developer/TMAStudio-RS/releases) page.

## Architecture

- **`crates/tma-core`**: Pure Rust domain crate containing Telegram Mini App protocol helpers (`TGWebAppVersion = 7.10`, HMAC-SHA256 `initData` signing, `receiveEvent` JS dispatch), platform themes (`android`, `ios`, `tdesktop`, `macos`, `web`, `weba`), viewport presets, IETF language codes, color utilities, and persistent preference models.
- **`crates/tma-studio`**: Native GPU-rendered desktop application powered by **GPUI (`gpui-kit` / `gpui 0.3.0`)** and **`gpui-component`**, embedding isolated OS WebViews via **`gpui-webview` + `wry`** (WebKitGTK on Linux X11/XWayland, WebView2 on Windows, WKWebView on macOS).

## Features

- **Welcome & Main Windows**: Frameless custom titlebar with Light/Dark theme toggle, collapsible sidebar, multi-tab workspace (`Projects`, open `Project` tabs, `Preferences`), and live GitHub star counter.
- **Project & User Management**: Create, edit, and delete Mini App projects (URL + optional Bot Token for valid `initData` HMAC-SHA256 signatures) and simulated Telegram users (ID, name, username, photo URL, IETF language code, Premium, `allows_write_to_pm`).
- **6 Platform Viewports**: `iOS` (iPhone 16 Pro frame), `Android` (Samsung S22 frame), `Desktop`, `MacOS`, `Web K`, and `Web A` (up to 3 active simultaneously per project), with per-platform dark/light mode, expand/collapse, DevTools (`Inspect Element`), and floating always-on-top windows with system tray support.
- **Telegram Mini App Bridge (`v7.10`)**: Full `TelegramWebviewProxy.postEvent` / `receiveEvent` emulation including `MainButton`, `SecondaryButton`, `BackButton`, `SettingsButton`, dynamic header/background/bottom-bar colors, haptic shake feedback, regular popups, QR scanner simulation, story share preview, clipboard access, write/contact prompts, and device/secure storage.
- **Keyboard Shortcuts**:
  - `Ctrl/Cmd + N`: New Project
  - `Ctrl/Cmd + U`: New User
  - `Ctrl/Cmd + B`: Toggle Sidebar
  - `Ctrl/Cmd + W`: Close Active Tab
  - `Ctrl/Cmd + ,`: Open Preferences
  - `Ctrl + Tab` / `Ctrl + Shift + Tab`: Switch Tabs
  - `Esc`: Close Active Dialog

## Building from Source

### Linux (Ubuntu / Debian)

```bash
sudo apt-get install -y libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev libxdo-dev libxkbcommon-x11-dev libxcb-xkb-dev libvulkan-dev
cargo build --release --workspace
```

### Windows & macOS

```bash
cargo build --release --workspace
```

### Tests

```bash
cargo test --workspace
```

## License

MIT License — Copyright (c) 2026 [iliya-Developer](https://github.com/iliya-Developer)
