# PORT_STATE.md — RustPlay Session Memory

- **Current Phase:** **0.1.0 Released Locally & Verified** — UI polish (Lucide v1.96.0 + unified theme tokens), GUI subsystem (no console), maximized auto-resize lock, `SpeedPopup`, `200%`/`300%` volume boost, Inno Setup `.exe` installer, full GPL-3.0 licensing, benchmark charts, and README overhaul complete.
- **Last Verified Artifacts (`rust-port/dist/`, gitignored):**
  - `RustPlay-0.1.0-win64-Setup.exe`: `39,077,780` bytes (`37.27 MiB`), SHA-256 `E6B6ECB59FC15D2EAC33E48FCD330BCC70BAFD4D9B6173C64AA4D757B5ACFDCD`.
  - `RustPlay-0.1.0-win64.zip`: `64,885,135` bytes (`61.88 MiB`).
  - `RustPlay-0.1.0-win64/`: `143,971,134` bytes (`137.30 MiB`), `PE_SUBSYSTEM=2` GUI.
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
