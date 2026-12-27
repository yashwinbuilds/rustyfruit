# PORT_STATE.md — RustPlay Session Memory

- **Current Phase:** **0.1.0 Released Locally & Verified** — UI polish (Lucide v1.96.0 + unified theme tokens), GUI subsystem (no console), maximized auto-resize lock, `SpeedPopup`, `200%`/`300%` volume boost, Inno Setup `.exe` installer, full GPL-3.0 licensing, benchmark charts, and README overhaul complete.
- **Last Verified Artifacts (`rust-port/dist/`, gitignored):**
  - `RustPlay-0.1.0-win64-Setup.exe`: `39,073,965` bytes (`37.26 MiB`), SHA-256 `61C08910FEA8C3CEB8B3242CDAE4231C289871C1865BC8B2CBB0952CE7CB9859`.
  - `RustPlay-0.1.0-win64.zip`: `64,883,774` bytes (`61.88 MiB`).
  - `RustPlay-0.1.0-win64/`: `143,965,502` bytes (`137.30 MiB`), `rustplay.exe` `14,249,984` bytes (`PE_SUBSYSTEM=2` GUI).
- **Verified Gates & Tests:**
  - `clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets '--' -D warnings` → exit `0`.
  - `test -p rustplay-core -p rustplay-storage -p libvlc-safe` → **6/6 passed**.
  - `e2e_rustplay.py` → **16/16 `rc=0`**, zero stderr (`broken_mp4`: `errors=1 playback_ended=false`; `end_reached_replay`: `ended=true playback_ended=true`; idle `67.0 MB` WS / `0.0%` CPU / `600.3 ms` first window; playback `146.2 MB` WS / `9.37%` CPU).
  - Clean silent install (`/VERYSILENT /CURRENTUSER`) → stripped-`PATH` / no-`VLC_PLUGIN_PATH` smoke launch (`SMOKE_EXIT=0`, `events=77 errors=0 status="Playing"`) → silent uninstall (`UNINSTALL_EXIT=0`).
  - Maximized auto-resize guard (`auto_resize_video = true`): `before_zoom=True after_zoom=True`.
  - Real-click `SpeedPopup` & `145%` red volume boost visually confirmed in `ui-shots/after4/speed_popup_real_click.png` (and saved to `docs/assets/screenshot-speed-boost.png`).
  - Graphify architecture graph updated: **864 nodes, 1,667 edges, 45 communities**.
- **Minor Known Leftovers (Next Cycle):**
  1. Volume `%` label sits ~4 px above the slider track center (wrap in `VerticalLayout { alignment: center; }`).
  2. Closing `MainWindow` while `SpeedPopup` is visible should explicitly hide/close `SpeedPopup` so the process exits immediately.
  3. Light-mode Preferences dialog OS caption bar stays dark despite calling `set_window_titlebar_dark` after `d.show()`.
  4. Fullscreen controller rounded pill shows 4 tiny dark corner pixels under Slint software renderer.
  5. Broaden real-world media verification across the `80 PORTED` rows in `docs/PARITY.md` (H.264/HEVC 10-bit, MKV, FLAC, ASS, Indic subtitle shaping, multi-monitor drag, DVD/capture).
- **Next Step:** Optional GitHub Release upload of `RustPlay-0.1.0-win64-Setup.exe` and `RustPlay-0.1.0-win64.zip`, then tackle the 4 minor UI polish items above and real-world media QA.
- **Branch:** `rust-port` (synced with `main` on push).
- **Parity Matrix:** 27 `VERIFIED`, 80 `PORTED`, 0 `TODO`, 6 `BLOCKED` (113 total).
