# RustPlay Credits & Licensing

**RustPlay** is an independent desktop media player licensed under **GPL-3.0-or-later**.
It is NOT affiliated with, endorsed by, or branded as VLC or VideoLAN.

## Third-Party Components
- **libVLC 3.0.24 (`libvlc.dll`, `libvlccore.dll`, `plugins/`, `lua/`, `hrtfs/`)** — Copyright © VideoLAN and contributors.
  - libVLC API: LGPL-2.1-or-later.
  - Bundled VLC plugins include GPL-2.0-or-later / LGPL-2.1-or-later modules; see `COPYING-VLC.txt` and `AUTHORS-VLC.txt`.
  - Official source for VLC 3.0.24: https://download.videolan.org/pub/videolan/vlc/3.0.24/vlc-3.0.24.tar.xz
- **Slint 1.19.1** — Copyright © SixtyFPS GmbH, used under the **GPL-3.0-only** license option.
  - Source: https://github.com/slint-ui/slint
- **Lucide Icons v1.96.0** — Copyright © Lucide Contributors, used under the **ISC** license.
  - Source: https://github.com/lucide-icons/lucide
- **Rust crate dependencies** — see `rust-port/Cargo.lock` for exact pinned versions.

## Corresponding Source
RustPlay's own source code lives under `rust-port/` in this repository (distributed under GPL-3.0-or-later).
