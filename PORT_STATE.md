# PORT_STATE.md — RustPlay Session Memory

- **Current Phase:** Stage 2 **COMPLETE** — **STOPPED at approval checkpoint** (awaiting `"approved"` before starting Stage 3 M1–M6)
- **Last Step:** Fixed `ld.lld.exe` response-file escaping via `tools/use-lld/ld_shim.rs`; built `rustplay-proto.exe` (`8,708,608` B, stripped release, fat LTO, `opt-level = "s"`); fixed two prototype bugs caught by running it (deferred `VideoHost::new` until winit `resumed()` creates the HWND, and `try_borrow()` in `on_layout_changed` for synchronous Win32 `SetWindowPos` -> `WM_SIZE` re-entrancy); ran all 6 smoke tests against `testmedia/`; captured VLC 3.0.24 vs `rustplay-proto` (`femtovg` and `winit-software`) measurements in `BASELINE.md`.
- **Next Step:** Wait for user `"approved"` (and answers to the open questions below). Once approved:
  1. Commit Stage 1 + Stage 2 baseline state on branch `rust-port` (confirm `reference/`, `testmedia/`, `tools/` stay ignored).
  2. Persist clean build helper script (e.g. `rust-port/build.ps1`) or switch to MSVC+LLVM if user approves installing them.
  3. Start **Stage 3 M1** (`F-001`–`F-021`), replacing the prototype 50 ms `Timer` with `AtomicBool`-coalesced `invoke_from_event_loop` + single-shot 1000 ms FSC hide timer, lazy `FullscreenController` creation, `GWLP_HWNDPARENT` ownership on FSC, proper percent-encoding via `url` crate, and `libvlc_dialog_set_callbacks` error handling.
- **Branch:** `rust-port` (no commits yet; `reference/`, `testmedia/`, `tools/`, `rust-port/target/` gitignored)
- **OS / Hardware Target:** Windows 10/11 x64 (`Microsoft Windows NT 10.0.26300.0`, Intel(R) UHD Graphics, 1920x1080 physical / 1536x864 logical = **125% DPI**, single monitor `\\.\DISPLAY1`).

## Installed Environment Notes
- `rustc 1.100.1 (20ddd0171 2026-11-25)` / `cargo 1.100.1`
- Active toolchain: **`stable-x86_64-pc-windows-gnu`** (linked via `self-contained\x86_64-w64-mingw32-gcc.exe` + `tools/use-lld/ld_shim.rs` + `ld.lld.exe` + `tools/llvm-mingw-20261215-ucrt-x86_64/bin/dlltool.exe` + `tools/libclang/libclang.dll` — see `D-013`).
- `x86_64-pc-windows-msvc`, VS C++ Build Tools, system LLVM, `ffmpeg`/`ffprobe`, `7z`, `rg`, `cargo-audit`, `cargo-bloat`, `iscc`, `makensis`, `wix`: **NOT installed**.
- Installed VLC: `C:\Program Files\VideoLAN\VLC\vlc.exe` (**3.0.23**). Reference portable VLC **3.0.24** (plus `sdk/`) is under `reference\vlc-win64\` (SHA-256 verified).
- `testmedia/`: contains only generated synthetic smoke files (`synth_colorbars.avi`, `synth_tone.wav`, `synth_telugu_kannada.srt`, `synth_playlist.m3u8`, `broken.mp4`).

## Stage 2 Smoke Test Results (`rustplay-proto.exe`)
- `video_colorbars`: `EXIT=0`, `DPI_SCALE=1.25`, `events=75`, `errors=0`, `has_vout=true`, `video_size=Some((640, 360))`, `time_ms=3233 / 6000`
- `seek_half` (`--seek-at 1500:0.5`): `EXIT=0`, `SEEK_ISSUED=0.50 NEW_TIME_MS=3000`, `events=121`, `errors=0`, `time_ms=5403 / 6000`
- `audio_wav`: `EXIT=0`, `events=46`, `errors=0`, `has_vout=false`, `time_ms=2200 / 5000`
- `sub_te_kn` (`synth_telugu_kannada.srt`): `EXIT=0`, `events=83`, `errors=0`, `has_vout=true`, `time_ms=4026 / 6000` (attach returned `Ok`; glyph shaping NOT visually inspected)
- `broken_mp4`: `EXIT=0`, `events=9`, `errors=0`, `ended=true`, `has_vout=false` (no crash; note libVLC 3.0.24 emitted `EndReached` rather than `EncounteredError` on this corrupt header)
- `fullscreen_fsc`: `EXIT=0`, `FULLSCREEN_TOGGLED is_fs=true fsc_visible=true` -> `SMOKE_SUMMARY ... is_fs=true fsc_visible=false` (auto-hid after 1000 ms, no panic after `try_borrow()` fix)

## Untested in Stage 2
- Real media formats (H.264, HEVC 10-bit, multi-track MKV, MP3, FLAC, ASS) — none in `testmedia/`
- Interactive manual drag-resize flicker & window move across DPI changes
- Dual-monitor drag (only 1 monitor `\\.\DISPLAY1` attached)
- Visual verification of video frames, controls, fullscreen overlay transparency, and Telugu/Kannada subtitle glyph shaping

## Open Questions / Risks for Approval Checkpoint
1. **Toolchain:** Keep the working portable GNU + `ld_shim.rs` + `ld.lld.exe` + `llvm-dlltool` + `libclang 18.1.1` workaround (`D-013`, zero host installs), OR install VS C++ Build Tools + `x86_64-pc-windows-msvc` + system LLVM (`winget install LLVM.LLVM`)?
2. **Default Slint renderer (`D-014`):** Approve defaulting to `winit-software` (649–678 ms startup, 56.5 MiB idle WS, 128.7 MiB play WS) vs `femtovg` OpenGL/WGL (1606–1840 ms startup, 135.4 MiB idle WS, 198.2 MiB play WS)?
3. **Win32 `unsafe` boundary:** Confirm placing Win32 child `HWND` hosting inside `libvlc-safe::win32_host` (keeping UI/core crates free of `unsafe` with `#![deny(unsafe_code)]`, since Slint's generated `ItemTreeVTable_static!` macro emits `#[allow(unsafe_code)]`) is acceptable.
4. **Test media:** Please drop real files (H.264, HEVC 10-bit, multi-track MKV, MP3, FLAC, Telugu/Kannada SRT/ASS, playlist) into `testmedia/` if you want automated coverage of them in Stage 3.
5. **Security quirks (`Q-005`, `Q-006`, `Q-012`, `Q-013`):** Confirm we should NOT port silent clipboard overwrite (`messages.cpp:199`), raw HTML log rendering (`messages.cpp:233`), `VLC.*` HKCR registry keys, or `update.videolan.org` polling.
6. **Installer & audit tooling (Stage 4):** Neither `iscc`, `makensis`, `wix`, `cargo-audit`, nor `cargo-bloat` is installed yet.
7. **`BLOCKED` items in `PARITY.md` (19 of 113):** Confirm acceptance of the 19 `BLOCKED` rows (or flag any where you want the startup-option / restart-with-sout alternative promoted into Stage 3).
