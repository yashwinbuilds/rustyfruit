# Changelog

All notable changes to RustPlay are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [0.1.0] — 2026-12-27

### Added
- **Windows 10/11 x64 desktop media player** powered by `libVLC 3.0.24` (`bindgen` FFI + safe RAII wrapper) and **Slint 1.19.1** (`renderer-software`, GPL-3.0).
- **Strict `unsafe` isolation:** zero `unsafe` blocks in `rustplay-core`, `rustplay-storage`, and `rustplay`; all FFI and Win32 calls live inside `libvlc-sys-local` and `libvlc-safe`.
- **Playback & controls:** play/pause/stop/prev/next, seeking with chapter markers, A–B loop, frame step, record, snapshot, end-of-playback **Replay** card, dedicated corrupt/unsupported media **Error** card.
- **Custom speed popover (`SpeedPopup`):** continuous `0.25×–4.00×` slider, `±0.05×` step buttons, Reset, and 8 preset chips (`0.5×`–`4×`).
- **Extra volume boost:** default `200%` max volume (up to `300%`), `100%` tick notch, red boost indicator past `100%`, and 1-click `%` readout cycle (`125% → 200% → 300%`).
- **Playlist drawer:** search/filter, multi-column sort, Queue / Library / LAN tabs, M3U/M3U8/XSPF/PLS import & export, Repeat Off/All/One, Shuffle.
- **Full desktop menus & dialogs:** Open Media (File/Disc/Network/Capture), Effects & Filters (10-band EQ + audio/video filters + sync), Media Information, Messages & Modules, Convert/Save, Stream, VLM Configurator, Profile Editor, Podcasts, Bookmarks, Go to Time, Toolbars Editor, Preferences (Dark/Light theme, i18n, hotkeys, all options), Help/About, First-Run Privacy dialog.
- **Design system & branding:** unified tokens (`DESIGN.md`, `theme.slint`), 40 official Lucide v1.96.0 icons, custom RustPlay SVG/ICO app logo, taskbar thumbnail buttons, system tray icon, single-instance named-pipe IPC, Jump List recents, per-user file associations.
- **Packaging:** Inno Setup 6 Windows installer (`RustPlay-0.1.0-win64-Setup.exe`, `37.26 MiB`) and portable `.zip` (`61.88 MiB`).

### Fixed
- Media allowlist (`is_media_ext`) in folder scanning so `.pdf`, `.md`, `.xlsx`, `.html`, `.zip`, etc. never pollute the playlist queue; direct folder opening via CLI/Explorer.
- Windows Explorer **Open with**, **Default Apps**, **`"Play with RustPlay"`** (28 video/audio/playlist formats), and **`"Play folder with RustPlay"`** registration in both `RustPlay.iss` (per-user `HKA`, removed on uninstall) and `register_file_associations()` (with `SHChangeNotify`).
- GUI Windows subsystem (`PE_SUBSYSTEM=2`) so launching RustPlay no longer opens a console window.
- Maximized window resize lock (`IsZoomed`/`IsIconic` guard + DPI-scaled clamps) so starting a portrait/small video never shrinks a maximized window.
- Opaque DWM pillarbox composition (disabled `DwmEnableBlurBehindWindow` + explicit `WM_PAINT` fill).
- Subclassed main-window keyboard shortcuts (`WM_KEYDOWN`/`WM_SYSKEYDOWN`/`WM_SYSCHAR`), zoom cycling (`Z`/`Shift+Z`/`O`/`Alt+O`), stuck `"Buffering 75%"` status, empty Video/Subtitle menu separators, idle Teletext checkmark, unified Preferences footer, centered volume `%` readout, and clean child-window shutdown on `on_close_requested`.
- `broken.mp4` false `"Playback finished"` state (now shows dedicated Error card).

### Known Limitations
- Committed Private Bytes are higher than VLC 3.0.24 (`+37–50 MiB`), though Working Set RAM is lower (`−16.7%` to `−18.7%`).
- `6` VLC 3.0.24 features are `BLOCKED` due to missing public libVLC 3.0.24 APIs or intentional omission (updater, Teletext color buttons, reverse trickplay, EPG grid, Skins2, third-party Lua UI extensions).
- Minor polish items: dark caption bar on light Preferences dialog, 4 tiny dark corner pixels on rounded fullscreen pill.
