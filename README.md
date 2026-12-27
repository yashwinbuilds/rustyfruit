<p align="center">
  <img src="rust-port/crates/app/assets/rustplay-logo.svg" alt="RustPlay logo" width="112" height="112" />
</p>

<h1 align="center">RustPlay (rustyfruit)</h1>

<p align="center">
  A faster, lighter Windows 10/11 x64 desktop media player built in <strong>Rust</strong>, <strong>Slint</strong>, and <strong>libVLC 3.0.24</strong>.<br />
  Same battle-tested codecs. Modern dark &amp; light UI. Zero telemetry. Memory-safe application boundary.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0-or-later" src="https://img.shields.io/badge/license-GPL--3.0--or--later-d97706?style=flat-square" /></a>
  <img alt="Platform: Windows 10/11 x64" src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-27272a?style=flat-square" />
  <img alt="Engine: libVLC 3.0.24" src="https://img.shields.io/badge/engine-libVLC%203.0.24-27272a?style=flat-square" />
  <img alt="UI: Slint 1.19.1" src="https://img.shields.io/badge/UI-Slint%201.19.1-27272a?style=flat-square" />
  <img alt="unsafe in app/core/storage: 0" src="https://img.shields.io/badge/unsafe%20(app%2Fcore%2Fstorage)-0-15803d?style=flat-square" />
  <img alt="Version: 0.1.0" src="https://img.shields.io/badge/version-0.1.0-d97706?style=flat-square" />
</p>

<p align="center">
  <a href="#why-choose-rustplay-over-vlc">Why RustPlay?</a> ·
  <a href="#benchmarks--comparison">Benchmarks</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#features">Features</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#build-test--package">Build</a> ·
  <a href="#licensing--credits">License</a>
</p>

---

## Why Choose RustPlay Over VLC?

VLC has earned its place as the Swiss Army knife of media playback because of **libVLC** — decades of codec, demuxer, subtitle, and streaming engineering. **RustPlay keeps that exact `libVLC 3.0.24` engine**, and replaces the aging Qt 5 desktop shell with a lean, modern Rust + Slint frontend.

| What matters day to day | What RustPlay improves |
| --- | --- |
| **Instant launch** | **−68.0% faster** cold/first idle window (`600 ms` vs `1,877 ms`) and **−26.5% faster** AVI playback start (`698 ms` vs `949 ms`). |
| **Lower runtime overhead** | **`0.0%` idle CPU** (pure event-driven wakeups, zero polling timers), **−55.0% lower AVI playback CPU** (`9.37%` vs `20.83%`), and **−16.7% to −18.7% lower Working Set RAM**. |
| **Smaller disk footprint** | **−26.9% smaller** unpacked install (`137.3 MiB` vs `187.9 MiB`) and **−21.6% smaller** zip archive (`61.9 MiB` vs `78.9 MiB`). |
| **Modern Windows UI** | Native **Dark & Light themes**, unified design tokens ([`DESIGN.md`](DESIGN.md)), 40 crisp **Lucide v1.96.0** icons, DPI-aware scaling, custom Windows installer (`37.26 MiB`, GUI subsystem — no console window). |
| **Smarter daily UX** | End-of-playback **Replay** card (no blank black screen), dedicated corrupt-file **Error** card, floating **Speed Customizer** (`0.25×–4.00×` + 8 presets), **`200%`–`300%` volume boost** with `100%` notch and red zone, and **maximize lock** so portrait videos never shrink a maximized window. |
| **Stronger safety boundary** | **`0` `unsafe` blocks** in `rustplay-core`, `rustplay-storage`, and `rustplay`. All C FFI and Win32 calls are audited in two small crates (`libvlc-sys-local` and `libvlc-safe`). |
| **Zero telemetry** | No automatic update checks to VideoLAN servers, no background analytics, and opt-in metadata network access. |

### When VLC 3.0.24 Is Still the Better Choice

Be honest about trade-offs before switching:

- **Committed Private Bytes:** VLC commits less virtual memory (`44.9` vs `95.3 MiB` idle; `145.2` vs `182.3 MiB` playback), even though RustPlay's resident Working Set is smaller.
- **Cross-platform reach:** RustPlay currently targets **Windows 10/11 x64 only**; VLC runs on Linux, macOS, Android, and iOS.
- **6 `BLOCKED` VLC-internal features:** Not exposed by public libVLC 3.0.24 headers (or omitted by design): Check for Updates (`F-048`), Teletext color/transparency buttons (`F-057`), reverse trickplay (`F-076`), DVB/TS EPG grid (`F-089`), Skins2 `.vlt` engine (`F-102`), and third-party Lua UI extensions/addons (`F-103`).
- **Real-world maturity:** Of the `113` rows tracked in [`docs/PARITY.md`](docs/PARITY.md), `27` are `VERIFIED` and `80` are `PORTED` (compiled and E2E-smoked; still expanding real-world format testing).

---

## Benchmarks & Comparison

Measured on the same Windows machine (`1920×1080` @ `125%` DPI, Intel UHD Graphics, `synth_colorbars.avi` `640×360` BGR24, `n=1` sample per metric). Full methodology lives in [`docs/BASELINE.md`](docs/BASELINE.md).

<p align="center">
  <img src="docs/assets/benchmark-performance.svg" alt="VLC 3.0.24 vs RustPlay 0.1.0 runtime benchmark charts" width="100%" />
</p>

<p align="center">
  <img src="docs/assets/benchmark-footprint-parity.svg" alt="Disk footprint and VLC parity matrix chart" width="100%" />
</p>

### Detailed Numbers

| Metric | VLC 3.0.24 | RustPlay 0.1.0 | Delta |
| --- | ---: | ---: | ---: |
| GUI binaries (`vlc.exe` + Qt/Skins2 vs `rustplay.exe`) | `19.90 MiB` | **`13.59 MiB`** | **−31.7%** |
| Unpacked install size (excl. `sdk/`) | `187.93 MiB` | **`137.30 MiB`** | **−26.9%** |
| Zip package | `78.93 MiB` | **`61.88 MiB`** | **−21.6%** |
| Download / Installer | `37.56 MiB` (`.7z`)* | **`37.26 MiB`** (`.exe` Setup) | −0.8% |
| First window (idle, cold/first) | `1,877.3 ms` | **`600.3 ms`** | **−68.0%** |
| First window (play AVI, warm) | `949.2 ms` | **`698.0 ms`** | **−26.5%** |
| Idle Working Set RAM | `76.72 MiB` | **`63.92 MiB`** | **−16.7%** |
| Playback Working Set (AVI) | `171.54 MiB` | **`139.41 MiB`** | **−18.7%** |
| Playback Peak WS (AVI) | `180.84 MiB` | **`141.35 MiB`** | **−21.8%** |
| Idle Private Bytes | **`44.91 MiB`** | `95.29 MiB` | +112% (worse) |
| Playback Private Bytes (AVI) | **`145.15 MiB`** | `182.34 MiB` | +25.6% (worse) |
| Idle CPU (1 core) | `3.90%` | **`0.00%`** | **−3.90 pp** |
| Playback CPU (1 core, 640×360 AVI) | `20.83%` | **`9.37%`** | **−55.0%** |

*\*VLC's NSIS `.exe` installer is not in `reference/`, so only `vlc-3.0.24-win64.7z` is compared. Fresh first-ever launch after installing RustPlay takes ~`6.7 s` once while libVLC builds its plugin cache; subsequent launches take ~`375–600 ms`.*

### Feature & Architecture Comparison

| Area | VLC 3.0.24 | RustPlay 0.1.0 |
| --- | --- | --- |
| Media engine & codecs | libVLC 3.0.24 | **libVLC 3.0.24** (identical codecs, demuxers, streaming) |
| UI toolkit | Qt 5 (C++) | **Slint 1.19.1** (`renderer-software`, GPL-3.0) + Lucide v1.96.0 |
| Memory safety boundary | C/C++ throughout | `0` `unsafe` in `app`, `core`, `storage` (FFI isolated) |
| Dark / Light theme | Classic light Qt chrome | Built-in **Dark & Light** themes (`DESIGN.md` tokens) |
| Playback speed control | Status-bar popup | Floating **`SpeedPopup`**: `0.25×–4.00×`, `±0.05×`, Reset, 8 presets |
| Volume boost | `125%` default wedge (`200%` in prefs) | **`200%` default** (`100%` notch, red zone, click `%` to cycle `125/200/300%`) |
| End of playback / errors | Blank canvas | Centered **Replay** card + dedicated red **Error** card |
| Maximized playback | May resize unless disabled | Locked when maximized (`IsZoomed` guard); `auto_resize_video = false` default |
| Parity status | Reference (`113` rows) | `27 VERIFIED` · `80 PORTED` · `0 TODO` · `6 BLOCKED` |

---

## Screenshots

| Empty Start (Dark Theme) | Playing + Speed Popover + `145%` Boost |
| :---: | :---: |
| <img src="docs/assets/screenshot-empty-dark.png" alt="RustPlay empty dark window" width="460" /> | <img src="docs/assets/screenshot-speed-boost.png" alt="RustPlay playing with SpeedPopup and red 145% volume boost track" width="460" /> |
| **Playlist Drawer (Dark Theme)** | **Preferences (Light Theme)** |
| <img src="docs/assets/screenshot-playlist-dark.png" alt="RustPlay playlist drawer" width="460" /> | <img src="docs/assets/screenshot-prefs-light.png" alt="RustPlay light mode preferences dialog" width="460" /> |

---

## Features

- **Core playback:** Play/Pause/Stop/Previous/Next, chapter markers on seek bar, A–B loop, frame stepping (`E`), snapshots (`Shift+S`), live recording (`Shift+R`), end-of-playback **Replay** card, resume-playback banner.
- **Speed & audio boost:** Floating `SpeedPopup` (`0.25×–4.00×`, `±0.05×`, `0.5×`–`4×` presets), volume boost up to `300%` with `100%` tick notch and red boost indicator, 10-band equalizer with presets, compressor, spatializer, stereo widener, normalizer, audio device & channel switching, visualizer modes.
- **Video & subtitles:** Track switching, aspect ratio, crop, deinterlace, zoom (`Fit`, `1:4`, `1:2`, `1:1`, `1.5×`, `2×`, `3×`), video adjust & 27 filter toggles, marquee/logo overlays, external subtitle attachment, subtitle scale/delay, teletext toggle.
- **Playlist & discovery:** Docked Queue / Library / LAN drawer, live search filter, multi-column sort, Repeat Off/All/One, Shuffle, M3U/M3U8/XSPF/PLS import & export.
- **Network, discs & transcoding:** Open File/Multiple/Folder/Disc/Network/Capture/Clipboard, renderer/casting discovery, Convert/Save, Stream, VLM Configurator, Profile Editor, Podcasts, Media & Codec Information, Messages & Modules log viewer.
- **Windows desktop integration:** DWM-opaque Win32 child video hosting, auto-hiding fullscreen controller, drag & drop, system tray icon, taskbar thumbnail buttons (`ITaskbarList3`), single-instance named-pipe IPC, Jump List recents, per-user file associations, GUI-subsystem binary (`PE_SUBSYSTEM=2`).

### Essential Keyboard Shortcuts

| Keys | Action | Keys | Action |
| --- | --- | --- | --- |
| `Space` | Play / Pause / Replay | `Ctrl+O` | Open media file |
| `F` / `F11` / `Esc` | Fullscreen / Exit | `Ctrl+L` | Toggle playlist drawer |
| `M` / `Ctrl+Up` / `Ctrl+Down` | Mute / Volume | `Ctrl+P` / `Ctrl+E` | Preferences / Effects & Filters |
| `+` / `-` / `=` / `[` / `]` | Playback speed (coarse / fine) | `Ctrl+I` / `Ctrl+M` | Media Info / Messages |
| `Z` / `Shift+Z` / `O` | Cycle zoom / Auto Fit | `Ctrl+R` / `Ctrl+S` | Convert / Stream |
| `Alt+O` / `Alt+Shift+O` | Zoom in / out (`±25%`) | `Shift+L` / `E` | A–B loop / Next frame |
| `A` / `C` / `D` | Aspect / Crop / Deinterlace | `Shift+S` / `Shift+R` | Snapshot / Record |

---

## Architecture

```mermaid
flowchart LR
    subgraph Safe["Safe Rust (0 unsafe)"]
        APP["rustplay<br/>Slint 1.19.1 UI & wiring"]
        CORE["rustplay-core<br/>Playlist, hotkeys, MRL, sout, settings, i18n"]
        STORE["rustplay-storage<br/>Atomic TOML persistence"]
    end

    subgraph FFI["Audited FFI Boundary (unsafe isolated here)"]
        SAFE["libvlc-safe<br/>RAII wrappers, Win32 host, tray, IPC"]
        SYS["libvlc-sys-local<br/>bindgen FFI + log shim"]
    end

    LIBVLC["libVLC 3.0.24<br/>libvlc.dll · libvlccore.dll · plugins/"]

    APP --> CORE
    APP --> STORE
    APP --> SAFE
    SAFE --> SYS
    SYS --> LIBVLC
```

### Repository Layout

```text
.
├── README.md
├── LICENSE                         # Official GNU GPL v3.0 text
├── NOTICE                          # Copyright, non-affiliation, third-party notices
├── DESIGN.md                       # Visual tokens, spacing grid, interaction states
├── CHANGELOG.md                    # Release notes & known limitations
├── CONTRIBUTING.md                 # Dev setup, guardrails, PR checklist
├── SECURITY.md                     # Architecture & private vulnerability reporting
├── CODE_OF_CONDUCT.md
├── .github/                        # Issue templates & PR template
├── docs/
│   ├── assets/                     # Benchmark SVG charts & curated screenshots
│   ├── BASELINE.md                 # VLC 3.0.24 vs RustPlay measurements
│   ├── DECISIONS.md                # Architectural & tooling decision log
│   ├── PARITY.md                   # 113-row VLC 3.0.24 parity matrix
│   ├── PORT_STATE.md               # Session resume state
│   ├── QUIRKS.md                   # Intentionally preserved VLC behaviors
│   └── VLC_TO_RUST_GUIDE.md
├── graphify-out/                   # Generated architectural dependency graph
└── rust-port/                      # Cargo workspace
    ├── Cargo.toml
    ├── Cargo.lock
    ├── CREDITS.md                  # Third-party attributions
    ├── build.ps1                   # Portable toolchain build wrapper
    ├── crates/
    │   ├── app/                    # Slint UI, Lucide icons, assets, app wiring
    │   ├── core/                   # Pure domain logic
    │   ├── storage/                # Atomic config & userdata storage
    │   ├── libvlc-safe/            # Safe RAII + Win32 platform layer
    │   ├── libvlc-sys-local/       # bindgen bindings + MSVCRT-safe log shim
    │   └── proto/                  # Stage 2 prototype crate
    └── installer/
        ├── package.ps1             # Portable bundle + zip builder
        └── RustPlay.iss            # Inno Setup 6 Windows installer script
```

---

## Build, Test & Package

### Prerequisites (Windows 10/11 x64)
- Rust toolchain: `stable-x86_64-pc-windows-gnu`
- Local `libVLC 3.0.24` runtime + SDK extracted under `reference/vlc-win64` (kept read-only, not committed)
- Portable GNU/LLVM tools as documented in [`docs/DECISIONS.md`](docs/DECISIONS.md) (`D-013`)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) (optional, only required to compile `Setup.exe`)

### Commands

```powershell
cd rust-port

# Lint & unit tests
.\build.ps1 clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets '--' -D warnings
.\build.ps1 test -p rustplay-core -p rustplay-storage -p libvlc-safe

# Optimized release build (fat LTO, opt-level = "s", stripped, GUI subsystem)
.\build.ps1 build --release -p rustplay

# Stage portable folder + .zip archive
.\installer\package.ps1

# Compile Windows installer (.exe) with Inno Setup 6
& "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe" .\installer\RustPlay.iss
```

Release outputs land in `rust-port/dist/`:
- `RustPlay-0.1.0-win64-Setup.exe` (`37.26 MiB`, per-user install by default via `PrivilegesRequired=lowest`)
- `RustPlay-0.1.0-win64.zip` (`61.88 MiB`, portable archive)
- `RustPlay-0.1.0-win64/` (`137.30 MiB`, unpacked runtime bundle)

---

## Licensing & Credits

RustPlay is licensed under **GNU General Public License v3.0 or later (`GPL-3.0-or-later`)** — full text in [`LICENSE`](LICENSE), third-party notices in [`NOTICE`](NOTICE) and [`rust-port/CREDITS.md`](rust-port/CREDITS.md).

| Component | Copyright | License | Source |
| --- | --- | --- | --- |
| **RustPlay** | RustPlay Contributors | `GPL-3.0-or-later` | `rust-port/` |
| **libVLC 3.0.24** (`libvlc.dll`, `libvlccore.dll`, `plugins/`, `lua/`, `hrtfs/`) | VideoLAN and contributors | `LGPL-2.1-or-later` (API) / `GPL-2.0+` & `LGPL-2.1+` (plugins) | [videolan.org](https://download.videolan.org/pub/videolan/vlc/3.0.24/vlc-3.0.24.tar.xz) |
| **Slint 1.19.1** | SixtyFPS GmbH | `GPL-3.0-only` | [slint-ui/slint](https://github.com/slint-ui/slint) |
| **Lucide Icons v1.96.0** | Lucide Contributors | `ISC` | [lucide-icons/lucide](https://github.com/lucide-icons/lucide) |
| **Rust dependencies** | Respective authors | See `rust-port/Cargo.lock` | [crates.io](https://crates.io) |

> **Non-Affiliation:** RustPlay is an independent open-source project. It is **not** affiliated with, endorsed by, or sponsored by VideoLAN, and it does not include VLC trademarks or cone artwork.

---

## Contributing & Security

- Read [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a pull request.
- Report bugs or parity gaps using the templates under [`.github/ISSUE_TEMPLATE/`](.github/ISSUE_TEMPLATE/).
- Report security issues privately per [`SECURITY.md`](SECURITY.md).
- Community expectations are outlined in [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
