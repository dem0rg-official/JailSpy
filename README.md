# JailSpy

**Native Server Tracker & Auto-Joiner for Roblox Jailbreak**

JailSpy is a lightweight, native cross-platform desktop application written in Rust (`eframe` / `egui`, no WebView, ~25 MB RAM) for tracking live Roblox Jailbreak robberies. It polls the live feed from [MuffinHook](https://www.muffinhook.site), displays active servers grouped by robbery tabs, and launches Roblox through Sober on Linux or native Win32 APIs (`roblox://`) on Windows.

Current version: **0.5.3**. Interface languages: **Russian** and **English**. 12 built-in color themes (**Monochrome**, **Emerald**, **Catppuccin**, **Tokyo Night**, **Nord**, **Gruvbox**, **Rosé Pine**, **Dracula**, **Everforest**, **Vesper**, **Crimson**, **Oxocarbon**) — plus experimental **Material 3 Expressive** and **Frosted Glass** UI modes.

## Download & Run

Download the ready-to-run executable from [Releases](https://github.com/dem0rg-official/JailSpy/releases):

- **Windows:** run `jailspy-windows-x86_64.exe` directly — no Python, no WebView, no installer required. Needs Roblox (official client or Bloxstrap) with the `roblox://` protocol registered.
- **Linux:** make executable and run:
  ```bash
  chmod +x jailspy-linux-x86_64
  ./jailspy-linux-x86_64
  ```
  Flatpak `org.vinegarhq.Sober` is required for auto-join (manual join can fall back to `xdg-open`).

## Build from Source

Requires the [Rust toolchain](https://rustup.rs) (1.80+):

```bash
git clone https://github.com/dem0rg-official/JailSpy.git
cd JailSpy
cargo build --release
./target/release/jailspy
```

## Authentication (MuffinHook token)

JailSpy never reads your browser profile. On first run (or via Settings → Replace token):

1. Sign in with Discord at [muffinhook.site](https://www.muffinhook.site) in your browser.
2. Open DevTools (`F12`) → Application / Storage → Local Storage → `https://www.muffinhook.site`.
3. Copy the value of `muffin_auth_token` and paste it into JailSpy.

The token and settings are stored locally outside the project folder:
- **Linux:** `~/.local/share/jailspy/muffinhook-token` (mode `600`) and `~/.config/jailspy/config.json`
- **Windows:** `%APPDATA%\JailSpy\muffinhook-token` and `%APPDATA%\JailSpy\config.json`

## Features

- **Robbery server tabs:** instant switching between `All`, `Power Plant`, `Museum`, `Casino`, `Oil Rig`, `Rising Bank`, `Tomb`, `Jewelry Store`, `Mansion`, and more.
- **Filters:** text search (`/`), skip full servers (`F`), open robberies only (`O`), and max player cap.
- **Auto-join with Pity cooldown:** refreshes the server list before every launch, skips the previous server, handles early exits (`< 60s`) without pity delay, and shows a live countdown bar.
- **Windows tray & window awareness:** tracks visible Roblox windows via Win32 `EnumWindows` with a 6-second exit debounce and cleans up lingering tray processes automatically.
- **Experimental UI modes (Settings → Experimental):** opt-in **Material 3 Expressive** shapes, tonal containers, and spring motion, with a nested **Frosted Glass** translucent chrome layer inspired by [material-3-frosted](https://github.com/marodriguezd/material-3-frosted).
- **Keyboard shortcuts (EN & RU layouts):** `↑`/`↓` or `J`/`K` select, `Enter` join, `A` toggle auto-join, `P` toggle pity, `F` skip full, `O` open only, `/` search, `C` clear filter, `R` refresh, `S` settings.

## Diagnostics & Logs

- Persistent log: `~/.local/share/jailspy/jailspy.log` (Linux) or `%APPDATA%\JailSpy\jailspy.log` (Windows).
- Fresh per-launch log: `latest.log` next to the executable.
- In-app **Diagnostics** button (or `--diagnose` CLI flag) copies OS, `roblox://` handler, and running Roblox process info for bug reports.

## Tests

```bash
cargo test
```

> Looking for the older Python terminal (TUI) version? It remains available in the `v0.3.5b` release and git history.
