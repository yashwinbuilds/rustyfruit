# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| `0.1.x` | Yes |

## Security Architecture

- **Memory safety boundary:** Pure Rust domain logic (`rustplay-core`), config/userdata persistence (`rustplay-storage`), and UI wiring (`rustplay`) contain zero `unsafe` code. All C FFI and Win32 calls are confined to `libvlc-sys-local` and `libvlc-safe`.
- **Media parsing surface:** Codecs, demuxers, and network protocol handlers run inside **libVLC 3.0.24**. Users should keep RustPlay updated when new libVLC security releases ship.
- **No telemetry / no auto-updater:** RustPlay does not contact VideoLAN update servers and makes network requests only when you open a network stream, cast to a renderer, or explicitly opt into metadata network access.
- **Atomic config writes:** Settings and user data are written safely under `%APPDATA%\RustPlay`.

## Reporting a Vulnerability

Please **do not** open a public GitHub issue for security vulnerabilities.

Instead, report vulnerabilities privately using **GitHub Security Advisories**:
`https://github.com/yashwinbuilds/rustyfruit/security/advisories/new`

Include:
1. Affected version (`rustplay.exe` version / commit hash) and Windows version.
2. Clear reproduction steps or a minimal proof-of-concept media/URL (without personal data).
3. Impact assessment (crash, memory corruption, arbitrary file write, command injection, etc.).

We aim to acknowledge reports within 72 hours and share a remediation or mitigation plan once triaged.
