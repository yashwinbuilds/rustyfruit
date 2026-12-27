<p align="center">
  <img src="rust-port/crates/app/assets/rustplay-logo.svg" alt="RustPlay logo" width="112" height="112" />
</p>

<h1 align="center">RustPlay (rustyfruit)</h1>

<p align="center">
  A fast, low-memory Windows 10/11 x64 media player built in Rust with <strong>Slint</strong> and <strong>libVLC 3.0.24</strong>.
</p>

---

## Overview

**RustPlay** targets desktop feature and behavior parity with VLC 3.0.24 while keeping a small footprint, fast startup, and clean Rust architecture:

- **Playback Engine:** `libVLC 3.0.24` (reuses battle-tested codecs and demuxers via custom `bindgen` bindings + safe RAII wrapper).
- **UI:** Slint 1.19.1 (`winit-software` renderer), custom 24×24 vector `Path` icons, neutral graphite/zinc + amber design system, lazy overlay/menu/dialog windows.
- **Safety Boundary:** All `unsafe` code (libVLC FFI and Win32 HWND/platform hooks) is strictly isolated inside `crates/libvlc-sys-local` and `crates/libvlc-safe`. `rustplay-core` and `rustplay-storage` use `#![forbid(unsafe_code)]`.
- **Branding:** Independent product — does not include VLC branding, cone artwork, or VideoLAN trademarks.

## Repository Structure

```text
.
├── README.md
├── docs/                           # Architecture, parity matrix, decisions, quirks, baselines
│   ├── BASELINE.md
│   ├── DECISIONS.md
│   ├── PARITY.md
│   ├── PORT_STATE.md
│   ├── QUIRKS.md
│   └── VLC_TO_RUST_GUIDE.md
├── graphify-out/                   # Generated dependency graph & audit report
└── rust-port/                      # Rust workspace
    ├── Cargo.toml
    ├── Cargo.lock
    ├── CREDITS.md                  # Third-party attributions & GPL licensing
    ├── README.md
    ├── build.ps1
    ├── crates/
    │   ├── app/                    # Slint UI, assets (SVG/PNG/ICO/RC), app wiring
    │   ├── core/                   # Pure domain logic (playlist, hotkeys, mrl, sout, settings, i18n)
    │   ├── storage/                # Atomic TOML config & userdata persistence
    │   ├── libvlc-safe/            # Safe RAII wrapper + Win32 video host, tray, taskbar, IPC
    │   ├── libvlc-sys-local/       # bindgen FFI bindings + MSVCRT-safe log shim
    │   └── proto/                  # Stage 2 prototype crate
    └── installer/                  # Portable release bundler + install/uninstall scripts
```

## Key Features Implemented

- Playback controls, seeking, chapter markers, A–B loop, frame stepping, recording, snapshots, end-of-playback **Replay** card.
- Docked playlist drawer with search/filter, multi-column sort, M3U/M3U8/XSPF/PLS import & export, Repeat Off/All/One, Shuffle, LAN & Library tabs.
- Full keyboard shortcuts via subclassed main window (`Space`, `F`/`F11`, `A`, `Z`/`Shift+Z`, `O`, `Alt+O`, `Alt+1..4`, `Ctrl+O`, `Ctrl+L`, `Ctrl+P`, arrows, media keys, etc.).
- Audio/video/subtitle track switching, equalizer, audio & video effects, 360° viewpoint controls, teletext, aspect ratio, crop, deinterlace, zoom (`Fit`, `1:4`, `1:2`, `1:1`, `1.5×`, `2×`, `3×`).
- Network streams, optical discs, capture devices, renderer/casting discovery, Convert/Save, Stream, VLM configuration, Preferences (including i18n & light/dark themes), Messages & Modules viewer.
- Windows integrations: DWM-opaque Win32 video hosting, fullscreen auto-hiding controller, drag & drop, system tray, taskbar thumbnail buttons (`ITaskbarList3`), single-instance named-pipe IPC, Jump List recents, per-user file associations.

## Build, Test & Package

Prerequisites: Windows 10/11 x64, Rust toolchain (`stable-x86_64-pc-windows-gnu`), local `reference/vlc-win64` SDK/runtime, and portable GNU/LLVM tools documented in [`docs/DECISIONS.md`](docs/DECISIONS.md) (`D-013`).

```powershell
cd rust-port

# Lint & unit tests
.\build.ps1 clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets '--' -D warnings
.\build.ps1 test -p rustplay-core -p rustplay-storage -p libvlc-safe

# Release build
.\build.ps1 build --release -p rustplay

# Package portable distribution + zip
.\installer\package.ps1
```

## Measured Snapshot (vs VLC 3.0.24)

See [`docs/BASELINE.md`](docs/BASELINE.md) and [`docs/PORT_STATE.md`](docs/PORT_STATE.md) for full methodology and measurements (startup, Working Set, Private Bytes, CPU, bundle size, and parity status).

## Credits & Licensing

Licensed under **GPL-3.0-or-later** (compatible with Slint GPL-3.0-only and libVLC 3.0.24). See [`rust-port/CREDITS.md`](rust-port/CREDITS.md) for full VideoLAN and SixtyFPS attributions.
