## Summary
- What changed and why?

## Type of Change
- [ ] Bug fix
- [ ] Feature / VLC parity item
- [ ] UI / theme polish
- [ ] Performance / build / packaging
- [ ] Documentation

## Checklist
- [ ] Zero `unsafe` code added outside `libvlc-sys-local` and `libvlc-safe`
- [ ] No VLC branding, cone logo, or incompatible license material added
- [ ] `clippy --all-targets -- -D warnings` passes
- [ ] Unit tests (`rustplay-core`, `rustplay-storage`, `libvlc-safe`) pass
- [ ] Release build tested (include before/after screenshots for UI changes)
- [ ] Updated `docs/PARITY.md` / `CHANGELOG.md` if behavior changed
