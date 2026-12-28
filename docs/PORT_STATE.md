# PORT_STATE.md — RustPlay Session Memory

- **Current Phase:** **0.1.0 Released Locally & Verified** — UI polish (Lucide v1.96.0 + unified theme tokens), GUI subsystem (no console), maximized auto-resize lock, `SpeedPopup`, `200%`/`300%` volume boost, Inno Setup `.exe` installer, full GPL-3.0 licensing, benchmark charts, and README overhaul complete.
- **Last Verified Smoothness Pass (`plugins.dat` + quiet logs + UI throttle + Low-End Mode):**
  - Pre-generated `plugins\plugins.dat` (`302,245` B) via `vlc-cache-gen.exe` in `package.ps1` → fresh isolated cold launch dropped from **`6,739–8,095 ms` to `STARTUP_MS=96 ms` (`HWND_READY_MS=333 ms`)**!
  - Quiet background log ring buffer (`set_log_verbose_wake`) → playback log allocations/UI wakeups dropped **`227–310` → `2–4`** (`dlg_messages` still streams verbose logs when opened).
  - Hidden/redundant UI update throttling (`TimeChanged`, `PositionChanged`, `Buffering`) → idle first window **`547.2 ms`** (was `600.3 ms`), AVI play first window **`630.4 ms`** (was `698.0 ms`), idle WS `63.89 MiB` / Private `94.61 MiB` / CPU **`0.0%`**.
  - Added opt-in **Low-end smooth mode** (`--avcodec-fast`, `--avcodec-skiploopfilter=1`, `--drop-late-frames`, `--skip-frames`) in Preferences → Input/Codecs.
  - Added `.gitattributes` marking `graphify-out/**`, `rust-port/graphify-out/**`, and `docs/assets/*.svg` as `linguist-generated=true` so GitHub counts actual Rust/Slint source rather than generated HTML.
  - Gates: `clippy --all-targets -- -D warnings` (exit `0`), unit tests **`7/7` passed**, E2E **`16/16 rc=0`** (zero stderr).
  - `RustPlay-0.1.0-win64-Setup.exe`: `39,137,289` bytes (`37.32 MiB`), SHA-256 `497277DCAE9DB45E05DEAD70430C00FF3957A8A02A52A37A4B9232F8338E2CAF`.
  - `RustPlay-0.1.0-win64.zip`: `64,961,444` bytes (`61.95 MiB`).
  - `RustPlay-0.1.0-win64/`: `144,277,987` bytes (`137.59 MiB`, incl. `plugins\plugins.dat`), `PE_SUBSYSTEM=2` GUI.
- **Verified Gates & Tests:**
  - `clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets '--' -D warnings` → exit `0`.
  - `test -p rustplay-core -p rustplay-storage -p libvlc-safe` → **7/7 passed** (incl. `unit_scan_folder_filters_non_media`).
  - `e2e_rustplay.py` → **16/16 `rc=0`**, zero stderr (`broken_mp4`: `errors=1 playback_ended=false`; `end_reached_replay`: `ended=true playback_ended=true`; idle `67.0 MB` WS / `0.0%` CPU / `600.3 ms` first window; playback `146.2 MB` WS / `9.37%` CPU).
  - Clean silent install (`/VERYSILENT /CURRENTUSER`) → verified `HKCU` keys (`FriendlyAppName=RustPlay`, `SupportedTypes`, `RegisteredApplications\RustPlay`, `"Play with RustPlay"` on `.mp4` + 27 formats, `"Play folder with RustPlay"`) → folder smoke test (`notes.pdf` + `readme.md` + `clip.avi`, `FOLDER_SMOKE_EXIT=0`, `errors=0`, `status="Playing"`) → silent uninstall (`UNINSTALL_EXIT=0`, registry keys cleanly removed).
  - Maximized auto-resize guard (`auto_resize_video = true`): `before_zoom=True after_zoom=True`.
  - Real-click `SpeedPopup` & `145%` red volume boost visually confirmed in `docs/assets/screenshot-speed-boost.png`.
  - Graphify architecture graph updated: **866 nodes, 1,670 edges, 43 communities**.
- **Minor Known Leftovers (Next Cycle):**
  1. Light-mode Preferences dialog OS caption bar stays dark despite calling `set_window_titlebar_dark` after `d.show()`.
  2. Fullscreen controller rounded pill shows 4 tiny dark corner pixels under Slint software renderer.
  3. Broaden real-world media verification across the `80 PORTED` rows in `docs/PARITY.md` (H.264/HEVC 10-bit, MKV, FLAC, ASS, Indic subtitle shaping, multi-monitor drag, DVD/capture).
- **Next Step:** Optional GitHub Release upload of `RustPlay-0.1.0-win64-Setup.exe` and `RustPlay-0.1.0-win64.zip`, then tackle the 4 minor UI polish items above and real-world media QA.
- **Branch:** `rust-port` (synced with `main` on push).
- **Parity Matrix:** 27 `VERIFIED`, 80 `PORTED`, 0 `TODO`, 6 `BLOCKED` (113 total).
