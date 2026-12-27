# PORT_STATE.md — RustPlay Session Memory

- **Current Phase:** Stage 3 (M1–M6 built) + Stage 4 (portable bundle + zip packaged & clean-run verified) **COMPLETE for first full release pass**
- **Last Step:**
  - Built `libvlc-sys-local` (with MSVCRT-clean C `_vsnprintf` trampoline `log_shim.c`), `libvlc-safe` (full public libVLC 3.0.24 wrapper + Win32 tray, `ITaskbarList3`, named-pipe IPC, clipboard, optical drives, `HKCU` `RustPlay.*` associations, `WorkerW` wallpaper host), `rustplay-core` (6/6 parity tests passing), `rustplay-storage` (TOML persistence), and `rustplay` (`crates/app`, Slint 1.19.1 `renderer-software` only, zero polling timer, lazy FSC/menu/dialog windows).
  - Fixed `accesskit_windows` exit panic (`subclass.rs:47`) by switching `VideoHost` parent subclassing from `SetWindowLongPtrW(GWLP_WNDPROC)` to `comctl32` `SetWindowSubclass` / `RemoveWindowSubclass` / `DefSubclassProc`.
  - Passed 15/15 E2E smoke tests (`rc=0`, zero stderr) + clean standalone `dist/RustPlay-0.1.0-win64/rustplay.exe` test (`DIST_EXIT=0`, zero `PATH`/`VLC_PLUGIN_PATH` override, `modules=75`, `logs=203`).
  - Zero `unsafe` in `core`/`storage`/`app`; zero `todo!`/`unimplemented!`/`TODO`/`FIXME`/`mock` hits.
  - Passed `clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets -- -D warnings` (exit 0) and `test -p rustplay-core -p rustplay-storage -p libvlc-safe` (6/6 passed).
- **Next Step:**
  1. Rebuild `rustplay.exe` + rerun `rust-port/installer/package.ps1` so the final packaged binary includes the 3 mechanical post-benchmark `clippy` cleanups (`dispatch_hotkey` tuple arg, `eq_bands.iter_mut()`, `type AppHandle`) and `libvlc-safe` unnecessary-cast removals.
  2. Test manually on real media files once user drops H.264, HEVC 10-bit, multi-track MKV, MP3, FLAC, and Telugu/Kannada SRT/ASS files into `testmedia/` (and verify visual UI, drag-drop, menus, dialogs, Telugu/Kannada glyph shaping, wallpaper mode, Chromecast/renderer, disc/capture, convert/stream/VLM, and dual-monitor DPI drag).
  3. Install `cargo-audit` (for supply-chain check) and NSIS/Inno Setup/WiX if a classic `Setup.exe`/`.msi` installer is desired in addition to `RustPlay-0.1.0-win64.zip` + `Install-RustPlay.ps1`.
- **Branch:** `rust-port`
- **Parity Matrix:** 27 `VERIFIED`, 80 `PORTED`, 6 `BLOCKED` (113 total).
