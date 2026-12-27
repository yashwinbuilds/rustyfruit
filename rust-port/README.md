# RustPlay (Windows 10/11 x64)

A fast, low-memory desktop media player built in Rust with **Slint 1.19.1** (`winit-software` renderer) and **libVLC 3.0.24** (custom `bindgen` + safe RAII wrapper). All `unsafe` code is isolated inside `crates/libvlc-sys-local` and `crates/libvlc-safe`.

## Build
```powershell
cd rust-port
.\build.ps1 build --release -p rustplay
```
*(Uses the portable GNU + `ld.lld` response-file shim + `libclang 18.1.1` setup documented in [`docs/DECISIONS.md`](../docs/DECISIONS.md) `D-013`.)*

## Test & Quality Gates
```powershell
.\build.ps1 test -p rustplay-core
.\build.ps1 clippy -p rustplay-core -p rustplay-storage -p libvlc-safe -p rustplay --all-targets -- -D warnings
```

## Package Release Bundle
```powershell
.\installer\package.ps1
```
Produces `rust-port\dist\RustPlay-0.1.0-win64\` and `rust-port\dist\RustPlay-0.1.0-win64.zip` with `rustplay.exe`, `libvlc.dll`, `libvlccore.dll`, `plugins/` (excluding unused VLC `libqt_plugin.dll` and `libskins2_plugin.dll`), `lua/`, `hrtfs/`, VideoLAN notices, `CREDITS.md`, and per-user install/uninstall scripts.
