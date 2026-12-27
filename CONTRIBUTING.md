# Contributing to RustPlay

Thank you for helping improve RustPlay.

## Principles & Guardrails

1. **Preserve the `unsafe` boundary.** All `unsafe` code (libVLC FFI and Win32 platform hooks) lives strictly in `rust-port/crates/libvlc-sys-local` and `rust-port/crates/libvlc-safe`. Do not add `unsafe` blocks to `core`, `storage`, or `app`.
2. **Respect licensing & branding.** RustPlay is **GPL-3.0-or-later**. Do not submit code with incompatible licenses, and never add VLC branding, cone artwork, or VideoLAN trademarks.
3. **Follow the design system.** Reuse tokens from [`DESIGN.md`](DESIGN.md) and `rust-port/crates/app/ui/theme.slint`. Keep the neutral graphite/zinc + warm amber palette — no purple/indigo gradients.
4. **Keep `reference/` read-only.** All new code goes under `rust-port/`.
5. **No stubs or dead controls.** Every button, menu item, and hotkey should perform a real action or be explicitly tracked as `BLOCKED` in [`docs/PARITY.md`](docs/PARITY.md).

## Development Setup (Windows 10/11 x64)

- Rust toolchain: `stable-x86_64-pc-windows-gnu`
- Local libVLC 3.0.24 runtime + SDK extracted under `reference/vlc-win64` (not committed)
- Portable GNU/LLVM toolchain documented in [`docs/DECISIONS.md`](docs/DECISIONS.md) (`D-013`)
- Optional for `.exe` installer: Inno Setup 6 (`JRSoftware.InnoSetup`)

## Required Checks Before Opening a PR

Run from `rust-port/`:

```powershell
.\build.ps1 fmt --all -- --check
.\build.ps1 clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets '--' -D warnings
.\build.ps1 test -p rustplay-core -p rustplay-storage -p libvlc-safe
.\build.ps1 build --release -p rustplay
```

If your change affects the UI:
- Verify both **Dark** and **Light** themes.
- Verify scaling at `100%` and `125%`/`150%` DPI and check keyboard `Tab` focus rings.
- Attach before/after screenshots to your pull request.

## Pull Request Workflow

1. Fork or branch from `rust-port`.
2. Make focused, minimal commits matching existing style.
3. Update [`docs/PARITY.md`](docs/PARITY.md) or [`CHANGELOG.md`](CHANGELOG.md) when adding or changing user-visible behavior.
4. Fill out the PR template and note any tests you could not run.
