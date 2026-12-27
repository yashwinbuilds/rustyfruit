<p align="center">
  <img src="rust-port/crates/app/assets/rustplay-logo.svg" alt="RustPlay logo" width="96" height="96" />
</p>

<h1 align="center">RustPlay</h1>

<p align="center">
  A faster, lighter Windows media player built in <strong>Rust</strong> and <strong>Slint</strong> —<br />
  powered by the same <strong>libVLC 3.0.24</strong> engine as VLC, with a modern UI and zero telemetry.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square" /></a>
  <img alt="Platform: Windows 10/11 x64" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-lightgrey?style=flat-square" />
  <img alt="Engine: libVLC 3.0.24" src="https://img.shields.io/badge/engine-libVLC%203.0.24-lightgrey?style=flat-square" />
  <img alt="Version: 0.1.0" src="https://img.shields.io/badge/version-0.1.0-lightgrey?style=flat-square" />
</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> ·
  <a href="#features">Features</a> ·
  <a href="#benchmarks">Benchmarks</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#build-test--package">Build</a> ·
  <a href="#documentation">Docs</a> ·
  <a href="#license">License</a>
</p>

---

RustPlay keeps libVLC 3.0.24 — the same codecs, demuxers, subtitles, and
streaming plugins as VLC — and replaces the Qt 5 interface with a native
Rust + [Slint](https://slint.dev) frontend. The `app`, `core`, and `storage`
crates contain **zero `unsafe` code**; all C FFI and Win32 calls are isolated
in two small audited crates.

## Screenshots

| Empty window (dark) | Playing — speed & volume boost |
| :---: | :---: |
| <img src="docs/assets/screenshot-empty-dark.png" alt="RustPlay — empty window, dark theme" width="460" /> | <img src="docs/assets/screenshot-speed-boost.png" alt="RustPlay — playing with the speed popover and volume boost" width="460" /> |
| **Playlist drawer** | **Preferences (light)** |
| <img src="docs/assets/screenshot-playlist-dark.png" alt="RustPlay — playlist drawer" width="460" /> | <img src="docs/assets/screenshot-prefs-light.png" alt="RustPlay — preferences dialog, light theme" width="460" /> |

## Features

- **Core playback** — play/pause/stop/prev/next, seek with chapter markers, A–B loop, frame stepping, snapshots, live recording, resume-playback prompt, and an end-of-playback **Replay** card (plus a dedicated error card for corrupt media)
- **Speed & audio** — floating speed popover (0.25×–4.00×, ±0.05× steps, 8 presets), volume boost up to 300% with a 100% notch and red boost zone, 10-band equalizer with presets, compressor, spatializer, stereo widener, normalizer, and audio device/channel switching
- **Video & subtitles** — track switching, aspect ratio, crop, deinterlace, zoom presets, image adjust and video-filter toggles, marquee/logo overlays, external subtitle attachment, and subtitle scale/delay
- **Playlist & library** — docked Queue / Library / LAN drawer, live search, multi-column sort, Repeat Off/All/One, Shuffle, and M3U/M3U8/XSPF/PLS import & export
- **Open & convert** — files, folders, discs, network streams, capture devices, and clipboard; casting/renderer discovery, Convert/Save, Stream, VLM Configurator, and Profile Editor
- **Windows integration** — dark & light themes (40 Lucide icons, DPI-aware), drag & drop, system tray, taskbar thumbnail controls, single-instance IPC, jump-list recents, per-user file associations, and a GUI-subsystem binary with no console window

### Keyboard shortcuts

| Keys | Action | Keys | Action |
| --- | --- | --- | --- |
| `Space` | Play / pause / replay | `Ctrl+O` | Open file |
| `F` / `F11` / `Esc` | Fullscreen / exit | `Ctrl+L` | Playlist drawer |
| `M` · `Ctrl+Up/Down` | Mute · volume | `Ctrl+P` / `Ctrl+E` | Preferences / effects |
| `+` `-` `=` · `[` `]` | Speed (coarse / fine) | `Ctrl+I` / `Ctrl+M` | Media info / messages |
| `Z` / `Shift+Z` / `O` | Zoom cycle / auto-fit | `Shift+L` · `E` | A–B loop · next frame |
| `A` / `C` / `D` | Aspect / crop / deinterlace | `Shift+S` / `Shift+R` | Snapshot / record |

## Benchmarks

Measured against VLC 3.0.24 on the same Windows 10/11 x64 machine
(1920×1080 @ 125% DPI, Intel UHD Graphics, `synth_colorbars.avi` 640×360
BGR24, **n = 1 sample per metric**). Full methodology in
[`docs/BASELINE.md`](docs/BASELINE.md); latest verified release run in
[`docs/PORT_STATE.md`](docs/PORT_STATE.md).

<p align="center">
  <img src="docs/assets/benchmark-performance.svg" alt="VLC 3.0.24 vs RustPlay 0.1.0 — runtime benchmarks" width="100%" />
</p>

<p align="center">
  <img src="docs/assets/benchmark-footprint-parity.svg" alt="VLC 3.0.24 vs RustPlay 0.1.0 — disk footprint and feature parity" width="100%" />
</p>

| Metric | VLC 3.0.24 | RustPlay 0.1.0 | Delta |
| --- | ---: | ---: | ---: |
| GUI binaries (Qt/Skins2/`vlc.exe` vs `rustplay.exe`) | 19.90 MiB | **13.59 MiB** | **−31.7%** |
| Unpacked install (excl. `sdk/`) | 187.93 MiB | **137.30 MiB** | **−26.9%** |
| Zip package | 78.93 MiB | **61.88 MiB** | **−21.6%** |
| First window, idle (cold/first) | 1,877 ms | **600 ms** | **−68.0%** |
| First window, play AVI (warm) | 949 ms | **698 ms** | **−26.5%** |
| Idle CPU (1 core) | 3.90% | **0.00%** | **−3.90 pp** |
| Playback CPU, 640×360 AVI (1 core) | 20.83% | **9.37%** | **−55.0%** |
| Idle working-set RAM | 76.72 MiB | **63.92 MiB** | **−16.7%** |
| Playback working-set RAM | 171.54 MiB | **139.41 MiB** | **−18.7%** |
| Idle / playback committed private bytes | 44.91 / 145.15 MiB | 95.29 / 182.34 MiB | Higher (trade-off) |

> **Honest caveats:** single-sample runs (`n=1`) on one machine — warm/cold
> cache affects first-window times. RustPlay's resident working set is
> smaller, but its committed private bytes are higher than VLC's. RustPlay is
> currently Windows 10/11 x64 only; VLC also runs on Linux, macOS, Android,
> and iOS. Of the 113 tracked VLC features, **27 are VERIFIED, 80 PORTED, 0
> TODO, and 6 BLOCKED** (no public libVLC 3.0.24 API: update check, teletext
> colour buttons, reverse trickplay, DVB/TS EPG grid, Skins2, Lua UI
> extensions) — see [`docs/PARITY.md`](docs/PARITY.md).

## Architecture

```text
app (Slint UI) ──► core (playlist, hotkeys, MRL, settings)
              └─► storage (atomic TOML persistence)
              └─► libvlc-safe (RAII wrappers, Win32 host/tray/IPC)
                        └─► libvlc-sys-local (bindgen FFI)
                                  └─► libVLC 3.0.24 (plugins, lua/, hrtfs/)
```

| Crate | Role |
| --- | --- |
| `rustplay` (`crates/app`) | Slint 1.19.1 UI (software renderer), menus, dialogs, wiring |
| `rustplay-core` | Pure domain logic: playlist, hotkeys, MRL/sout builders, i18n |
| `rustplay-storage` | Atomic TOML config, recents, bookmarks, preferences |
| `libvlc-safe` | Safe libVLC wrappers, Win32 window hosting, tray, taskbar, IPC |
| `libvlc-sys-local` | bindgen FFI to the official 3.0.24 SDK headers (unsafe isolated here) |

Release builds use fat LTO, `opt-level = "s"`, stripped symbols, and
`panic = "abort"`. The packaged bundle ships 358 of VLC's 360 plugin DLLs —
only the Qt and Skins2 GUI plugins are excluded, since RustPlay provides its
own interface.

## Build, test & package

**Requirements:** Windows 10/11 x64 · Rust `stable-x86_64-pc-windows-gnu` ·
local libVLC 3.0.24 in `reference/vlc-win64` (not committed) · portable
GNU/LLVM tools per [`docs/DECISIONS.md`](docs/DECISIONS.md) (D-013).
Inno Setup 6 is only needed to compile the installer.

```powershell
cd rust-port

# Lint & unit tests
.\build.ps1 clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets '--' -D warnings
.\build.ps1 test -p rustplay-core -p rustplay-storage -p libvlc-safe

# Release build
.\build.ps1 build --release -p rustplay

# Portable bundle + .zip, then the Inno Setup installer
.\installer\package.ps1
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" .\installer\RustPlay.iss
```

Outputs in `rust-port/dist/`: `RustPlay-0.1.0-win64-Setup.exe` (37.26 MiB) ·
`RustPlay-0.1.0-win64.zip` (61.88 MiB) · unpacked bundle (137.30 MiB).

## Documentation

| Document | Contents |
| --- | --- |
| [`docs/BASELINE.md`](docs/BASELINE.md) | Benchmark methodology and raw measurements |
| [`docs/PARITY.md`](docs/PARITY.md) | 113-row VLC 3.0.24 feature-parity matrix |
| [`docs/DECISIONS.md`](docs/DECISIONS.md) | Architecture & tooling decision log |
| [`docs/QUIRKS.md`](docs/QUIRKS.md) | Preserved VLC behaviours (and bugs intentionally not ported) |
| [`docs/PORT_STATE.md`](docs/PORT_STATE.md) | Current milestone, verified artifacts, known leftovers |
| [`DESIGN.md`](DESIGN.md) | Visual tokens, spacing grid, interaction states |
| [`CHANGELOG.md`](CHANGELOG.md) | Release notes for 0.1.0 |

## License

RustPlay is **GPL-3.0-or-later** — see [`LICENSE`](LICENSE), [`NOTICE`](NOTICE),
and [`rust-port/CREDITS.md`](rust-port/CREDITS.md). libVLC is by VideoLAN
(LGPL-2.1-or-later API; plugins GPL/LGPL), Slint is by SixtyFPS (GPL-3.0), and
icons are Lucide (ISC). RustPlay is an independent project, not affiliated
with or endorsed by VideoLAN.

Contributions: see [`CONTRIBUTING.md`](CONTRIBUTING.md). Security reports:
[`SECURITY.md`](SECURITY.md) (private advisories, please).
