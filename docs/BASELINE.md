# BASELINE.md — Stage 2 Measurements (VLC 3.0.24 vs `rustplay-proto`)

Captured on `2026-12-27`, Windows 10/11 x64 (`Microsoft Windows NT 10.0.26300.0`), Intel(R) UHD Graphics, single monitor `\\.\DISPLAY1` (1920x1080 physical, 1536x864 logical = **125% DPI**).

## Measurement Method
- Script: `C:\Users\Yashwin\.gemini\antigravity\brain\d4e5581c-10a9-4477-a3b9-e2b73ec1bafb\scratch\measure_baseline.py`
- Win32 APIs via `ctypes`:
  - **First window (ms):** Wall-clock from `Popen` until `EnumWindows` detects a visible top-level window for that PID with width ≥ 100 and height ≥ 80 (5 ms poll).
  - **RAM (`WorkingSetSize`, `PeakWorkingSetSize`, `PrivateUsage`):** `psapi.GetProcessMemoryInfo` (`PROCESS_MEMORY_COUNTERS_EX`), sampled after 2.5 s settle + CPU window.
  - **CPU (% of 1 core):** `kernel32.GetProcessTimes` (kernel + user delta) over 2.0 s (idle) or 1.5 s (playback).
- VLC 3.0.24 flags (isolated config so `%APPDATA%\vlc` is untouched):
  `reference\vlc-win64\vlc.exe --config=<empty_vlcrc> --ignore-config --no-qt-privacy-ask --no-metadata-network-access --no-one-instance --no-qt-updates-notif`
- Prototype flags/env:
  `PATH` prepended with `reference\vlc-win64`, `VLC_PLUGIN_PATH=reference\vlc-win64\plugins`, with default `femtovg` (WGL/OpenGL) and with `SLINT_BACKEND=winit-software`.
- Test media: `testmedia\synth_colorbars.avi` (`62,210,396` B, 640×360 BGR24 uncompressed 15 fps, 6 s).

## Disk Sizes
| Artifact | Bytes | MiB | Notes |
|---|---:|---:|---|
| VLC 3.0.24 `vlc-3.0.24-win64.zip` | 82,765,861 | 78.93 | Reference download |
| VLC 3.0.24 `vlc-3.0.24-win64.7z` | 39,384,682 | 37.56 | Reference download (contains `sdk/`) |
| VLC 3.0.24 extracted (without `sdk/`) | 197,063,123 | 187.93 | Full portable install |
| — `plugins/` | 145,330,990 | 138.60 | All VLC plugins (incl. GUI) |
| — `plugins/gui/libqt_plugin.dll` | 17,450,440 | 16.64 | VLC Qt UI (not needed by RustPlay) |
| — `plugins/gui/libskins2_plugin.dll` | 2,366,400 | 2.26 | VLC Skins2 UI (`BLOCKED`) |
| — `vlc.exe` | 1,050,048 | 1.00 | VLC launcher |
| — `libvlc.dll` | 192,448 | 0.18 | Shared engine (shipped with RustPlay) |
| — `libvlccore.dll` | 3,019,712 | 2.88 | Shared engine (shipped with RustPlay) |
| — `lua/` | 786,288 | 0.75 | Lua demux/playlist parsers |
| — `sdk/` | 1,901,174 | 1.81 | Build-time only |
| Installed VLC 3.0.23 (`C:\Program Files\VideoLAN\VLC`) | 191,879,986 | 182.99 | Host-installed reference (1 patch behind 3.0.24) |
| `rustplay-proto.exe` (release, stripped, fat LTO, `opt-level = "s"`) | 8,708,608 | 8.30 | Includes **both** `renderer-femtovg` + `renderer-software` |

*(Estimated packaged RustPlay payload without Qt/skins2/vlc.exe and keeping full plugins: ~187.93 − 19.90 + 8.30 ≈ ~176 MiB before removing unused `femtovg`/`glutin`.)*

## Runtime Comparison
| Scenario | First Window (ms) | Working Set (MiB) | Peak WS (MiB) | Private Bytes (MiB) | CPU % (1 core) |
|---|---:|---:|---:|---:|---:|
| VLC 3.0.24 idle (cold/first) | 1877.3 | 76.72 | 76.72 | 44.91 | 3.90 |
| VLC 3.0.24 play `synth_colorbars.avi` (warm) | 949.2 | 171.54 | 180.84 | 145.15 | 20.83 |
| `rustplay-proto` (`femtovg` WGL) idle | 1606.3 | 135.36 | 135.36 | 133.91 | 6.25 |
| `rustplay-proto` (`femtovg` WGL) play AVI | 1840.0 | 198.15 | 200.93 | 205.97 | 7.29 |
| `rustplay-proto` (`winit-software`) idle | **677.6** | **56.54** | **56.54** | 91.37 | 8.59 |
| `rustplay-proto` (`winit-software`) play AVI | **649.1** | **128.68** | **130.72** | 178.70 | **8.33** |

Internal `rustplay-proto` timestamps (for reference):
- First-ever execution after compile (`video_colorbars`, cold AV/OS scan): `STARTUP_MS=28169` (subsequent launches: `STARTUP_MS=511..824`).
- `HWND_READY_MS`: `1474..1988` ms with `femtovg` (WGL/OpenGL driver init on Intel UHD); `740..752` ms with `winit-software` (−977 ms).

## Final Release `rustplay.exe` Comparison (Stage 3 + Stage 4)
Built with `renderer-software` only (zero `femtovg`/`glutin`), fat LTO, `opt-level = "s"`, `strip = true`, `panic = "abort"`, pure `AtomicBool`-coalesced `invoke_from_event_loop` wakeups (zero 50 ms polling timer), and lazy `FullscreenController` / `MenuPopup` / `DialogWindow`.

| Metric | VLC 3.0.24 (`reference/vlc-win64`) | RustPlay 0.1.0 (`rustplay.exe`) | Change |
|---|---:|---:|---:|
| GUI binaries | 19.90 MiB (`libqt_plugin.dll` + `libskins2_plugin.dll` + `vlc.exe`) | **12.70 MiB** (`13,312,512` B) | **−7.20 MiB (−36.2%)** |
| Zip package | 78.93 MiB (`82,765,861` B) | **61.48 MiB** (`64,465,595` B) | **−17.45 MiB (−22.1%)** |
| Unpacked bundle | 187.93 MiB (`197,063,123` B, no `sdk/`) | **136.34 MiB** (`142,965,355` B, 358/360 plugins) | **−51.59 MiB (−27.5%)** |
| First window (idle) | 1877.3 ms (cold/first) | **674.0 ms** | **−1203.3 ms (−64.1%)** |
| First window (play AVI) | 949.2 ms (warm) | **823.8 ms** | **−125.4 ms (−13.2%)** |
| Idle Working Set RAM | 76.72 MiB | **62.44 MiB** (`65,470,464` B) | **−14.28 MiB (−18.6%)** |
| Idle Private Bytes | 44.91 MiB | 94.54 MiB (`99,131,392` B) | +49.63 MiB worse |
| Playback Working Set (AVI) | 171.54 MiB | **132.21 MiB** (`138,637,312` B) | **−39.33 MiB (−22.9%)** |
| Playback Peak WS (AVI) | 180.84 MiB | **134.09 MiB** (`140,599,296` B) | **−46.75 MiB (−25.9%)** |
| Playback Private Bytes (AVI) | 145.15 MiB | 177.03 MiB (`185,630,720` B) | +31.88 MiB worse |
| Idle CPU (1 core) | 3.90% | **2.34%** | **−1.56 pp (−40.0%)** |
| Playback CPU (1 core) | 20.83% | **14.58%** | **−6.25 pp (−30.0%)** |

*(Note: `clippy -D warnings` refactoring in `app_state.rs`, `dialogs.rs`, `main.rs`, and `libvlc-safe` ran after the release binary benchmark above — strictly mechanical signature/cast/iterator cleanups; rebuild `rustplay.exe` + rerun `package.ps1` if producing a tagged release artifact.)*

## Honest Caveats & Items to Fix in Stage 3 (M1)
1. **Private Bytes is currently higher in `rustplay-proto` than VLC 3.0.24** (`91.37` vs `44.91` MiB idle; `178.70` vs `145.15` MiB play under `winit-software`). Needs heap/module attribution in M1 (candidates: `fontique`/ICU font tables, creating `FullscreenController` eagerly at startup, `VLC_PLUGIN_PATH` plugin load).
2. **Idle CPU is elevated (`6.25%`–`8.59%`)** because `rustplay-proto` still uses a **50 ms repeating `Timer`** to drain channels and check the 1000 ms FSC auto-hide timeout. Stage 3 M1 must replace this with `AtomicBool`-coalesced `slint::invoke_from_event_loop` wakeups + a single-shot 1000 ms FSC hide timer to target ~0% idle CPU.
3. **`femtovg` (OpenGL/WGL) adds ~79 MiB WS and ~977 ms startup** on Intel UHD because it loads OpenGL ICD drivers just to draw Slint chrome while libVLC already renders video directly into the child HWND via D3D11/Direct3D9. Recommend defaulting to `winit-software` in Stage 3 (and dropping `femtovg`/`glutin` features after verifying complex M2–M5 dialogs stay smooth).
4. **One sample run each** (`n=1`); warm/cold OS file-cache differences affect `first_window_ms` (note VLC idle ran first at 1877.3 ms, VLC play second at 949.2 ms).
5. **Not tested yet:** H.264/HEVC 10-bit/MKV/MP3/FLAC/ASS playback (user `testmedia/` has only synthetic files), interactive drag-resize flicker, dual-monitor drag (only 1 monitor attached), visual verification of Telugu/Kannada glyph shaping.
