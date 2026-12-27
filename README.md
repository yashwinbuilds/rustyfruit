<p align="center">
  <img src="rust-port/crates/app/assets/rustplay-logo.svg" alt="RustPlay logo" width="96" height="96" />
</p>

<h1 align="center">RustPlay</h1>

<p align="center">
  A modern Windows media player built in Rust — powered by libVLC, with a Slint UI.<br />
  Familiar playback, a cleaner interface, and no telemetry.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square" /></a>
  <img alt="Platform: Windows 10/11 x64" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-lightgrey?style=flat-square" />
  <img alt="Version: 0.1.0" src="https://img.shields.io/badge/version-0.1.0-lightgrey?style=flat-square" />
</p>

---

RustPlay keeps the **libVLC 3.0.24** playback engine — the same codecs, formats,
and streaming support as VLC — and replaces the Qt interface with a native
Rust + [Slint](https://slint.dev) frontend. The app, core, and storage crates
contain no `unsafe` code; all FFI is isolated in small audited crates.

## Screenshots

| Dark | Playing |
| :---: | :---: |
| <img src="docs/assets/screenshot-empty-dark.png" alt="RustPlay — empty window, dark theme" width="460" /> | <img src="docs/assets/screenshot-speed-boost.png" alt="RustPlay — playing with speed and volume controls" width="460" /> |

## Features

- **Playback** — play/pause, seek, chapters, A–B loop, frame stepping, snapshots, and recording
- **Audio & video** — speed control (0.25×–4×), volume boost up to 300%, 10-band equalizer, subtitle and track switching, aspect/crop/zoom controls
- **Playlist & library** — queue, search, sorting, shuffle, repeat, and M3U/M3U8/XSPF/PLS import/export
- **Open anything** — files, folders, discs, network streams, clipboard, plus casting discovery and convert/stream tools
- **Windows integration** — dark/light themes, drag & drop, tray icon, taskbar controls, recent-files jump list, and file associations
- **Private by design** — no telemetry or automatic update checks

In local benchmarks against VLC 3.0.24 on the same machine, RustPlay launched
faster and used less CPU and memory during playback. See
[`docs/BASELINE.md`](docs/BASELINE.md) for methodology and full results, and
[`docs/PARITY.md`](docs/PARITY.md) for the VLC feature-parity tracker.

## Build

**Requirements:** Windows 10/11 x64, Rust `stable-x86_64-pc-windows-gnu`,
and a local libVLC 3.0.24 (`reference/vlc-win64`, not committed).
Inno Setup 6 is only needed to build the installer.

```powershell
cd rust-port

# Test
.\build.ps1 test -p rustplay-core -p rustplay-storage -p libvlc-safe

# Release build
.\build.ps1 build --release -p rustplay

# Package portable .zip (and installer, if Inno Setup 6 is installed)
.\installer\package.ps1
```

## Project layout

```text
rust-port/crates/
├── app/             Slint UI and app wiring
├── core/            Playlist, hotkeys, settings, and domain logic
├── storage/         Atomic TOML persistence
├── libvlc-safe/     Safe libVLC wrappers and Win32 integration
└── libvlc-sys-local FFI bindings (isolated unsafe boundary)
```

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) to get started, and
[`SECURITY.md`](SECURITY.md) for reporting vulnerabilities privately.

## License

RustPlay is licensed under **GPL-3.0-or-later** — see [`LICENSE`](LICENSE) and
[`NOTICE`](NOTICE). libVLC is by VideoLAN; RustPlay is an independent project
and is not affiliated with or endorsed by VideoLAN.
