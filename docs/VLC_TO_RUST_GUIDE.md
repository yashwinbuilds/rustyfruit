# VLC to Rust: guide and prompts for Google Antigravity

## 1. Read this first

**The plan:** rewrite VLC's *application* (window, menus, playlist, settings, hotkeys, dialogs) in Rust, and keep **libVLC**, VideoLAN's C engine, for decoding and playback.

Rewriting the engine too means replacing a very large C/C++ codebase of demuxers, codecs, outputs and protocols built up over 25 years. No prompt or agent run will deliver that with full parity.

What this means for your goals:

| Goal | Realistic expectation |
|---|---|
| Plays what VLC plays | Yes, because it is the same engine |
| Same features | Most. Anything libVLC does not expose gets marked `BLOCKED` |
| Smaller | Only modestly. Engine plugins are likely most of the size; measure it |
| Less RAM | Little change during playback, since decoding is the same code |
| "Written in Rust" | The app layer only. Say this honestly if you publish it |

**Legal:** VLC is open source. A port based on its code must be released as GPL-2.0-or-later with source and credits. Do **not** use the VLC name or cone logo; they are VideoLAN trademarks. Pick your own name.

**Choices made for you** (change them if needed): Windows 10/11 x64 first, VLC 3.0.24 (stable) as the reference, Slint for the UI (under its GPL option), own FFI bindings to libVLC generated with `bindgen`, because the old `vlc-rs` crate is outdated.

## 2. Setup (do this yourself)

1. Install Rust with `rustup` (MSVC toolchain), Visual Studio C++ Build Tools, LLVM (needed by bindgen) and Git.
2. Install VLC 3.0.24 so you can compare side by side.
3. From the official VideoLAN site, get the 3.0.24 **source** archive and the win64 **7z** package (check that it has the `sdk` folder).
4. Make this layout and run `git init`:

```
vlc-port-workspace/
  .agents/skills/rust-port/SKILL.md
  reference/vlc-source/      # read only
  reference/vlc-win64/       # libvlc.dll, plugins, sdk
  testmedia/
```

5. Put your own files in `testmedia/`: MP4 (H.264 and HEVC 10-bit), MKV with several audio and subtitle tracks, MP3, FLAC, SRT and ASS subtitles (include Telugu and Kannada text), a playlist and one broken file.

## 3. Antigravity settings

- **Best if your plan has it:** Orchestrator, with Gemini Neon or Carbon planning and Gemini Helium executing.
- **Helium only:** use Extra High for Prompts 1 and 2, High for the rest.
- Use a new conversation for each milestone. The state files carry the memory.
- Read terminal commands before approving them.

## 4. Prompts (run in order)

### Prompt 1: Plan and inventory

```
/rust-port

PROJECT: Build a Windows 10/11 x64 media player in Rust with feature and behaviour
parity with VLC 3.0.24's desktop app. Working name: <YOUR NAME>.

FIXED DECISIONS
- Engine: libVLC 3.0.24 (reference/vlc-win64). Do not rewrite codecs or demuxers.
- Bindings: our own crate libvlc-sys-local using bindgen on the SDK headers,
  plus a safe wrapper crate. All unsafe code stays in these two crates.
- UI: Slint under GPL-3.0. License the project GPL-compatible, credit VideoLAN.
- Do not use the VLC name, cone logo or VLC branding in the product.
  This overrides the skill's "reuse original assets" rule for branding.
- reference/ is read only. Write code in rust-port/.

TASK: Do Phase 0 and Phase 1 only. No app code.
1. Inventory the desktop interface in reference/vlc-source/modules/gui/qt:
   every menu item, dialog, toolbar button, context menu and preference.
2. Get hotkeys and option defaults from the source (start at src/libvlc-module.c).
3. For every PARITY.md row, add a column "How": libVLC API call, our Rust code,
   or BLOCKED (not reachable through libVLC). Verify each API exists in the
   SDK headers. Never invent a function or option name.
4. Keep a checklist of source files read. Say what you have not read.
5. Group rows into milestones M1 to M6 and list the top risks.

Stop and show me: row counts per milestone, all BLOCKED rows, and the risks.
```

### Prompt 2: Prove the risky parts

```
/rust-port
Read PARITY.md, PORT_STATE.md and DECISIONS.md first.
Build a throwaway prototype that proves:
1. A Slint window shows libVLC video in a native child window (HWND).
2. Controls work over or beside the video, including fullscreen and auto-hide.
3. Resize, DPI scaling and moving between two monitors do not flicker or crash.
4. libVLC events reach the UI thread safely without deadlocks. Never call back
   into libVLC from inside its event callback.
Run it on files in testmedia/. Measure RAM and startup against real VLC.
If Slint cannot do this well, explain why and propose an alternative. Then stop.
```

### Prompt 3: Build one milestone (repeat for M1 to M6)

```
/rust-port
Read PARITY.md, PORT_STATE.md, DECISIONS.md and QUIRKS.md first.
Implement milestone <M#> only, one vertical slice at a time, following the skill.
For each row: read the original source, implement, test, run it, then update the
row and commit.
A row is VERIFIED only with an automated test or a manual check I have confirmed.
If you only built it, mark it PORTED.
No stubs or dead buttons.
At the end give me: command output for all quality gates, rows done and left, and
a numbered manual test checklist comparing with real VLC.
```

| Milestone | Scope |
|---|---|
| M1 | Open file, play, pause, stop, seek, volume, mute, fullscreen |
| M2 | Playlist, menus, context menus, hotkeys, drag and drop, recent files |
| M3 | Audio, video and subtitle tracks, speed, A-B loop, equalizer, video adjustments, snapshot |
| M4 | Network streams, discs, capture devices, media information |
| M5 | Preferences, saved settings, themes, translations |
| M6 | Convert/stream, recording, remaining rows, installer, file associations |

### Prompt 4: Audit (after each milestone, in a fresh conversation)

```
You did not write this code. Audit it, do not trust PARITY.md.
Do not fix anything yet.
1. Pick every PORTED or VERIFIED row in <M#> and compare the code with the
   VLC 3.0.24 source behaviour.
2. Find stubs, unwired UI, unwrap() on external input, unsound unsafe code,
   leaks of libVLC objects, UI thread blocking and invented APIs.
3. Run the release build and all tests.
Report findings by severity with file and line.
```

### Prompt 5: Fix

```
/rust-port
Fix these audit findings, most severe first. Add a regression test for each.
Reset any false VERIFIED rows. Do not change anything unrelated.
<PASTE FINDINGS>
```

### Prompt 6: Release

```
/rust-port
Prepare the release. Run every gate. Package the exe with libvlc.dll, libvlccore.dll
and the plugins folder in an installer. Include licenses, credits and a source link.
Test on a clean Windows machine or VM (give me the steps if you cannot).
Do not remove plugins to save space unless I approve the list of lost formats.
Write the final report with VLC vs our app: size, cold start, idle and playback RAM.
```

## 5. Your checks after every milestone

- Open the same test file in VLC and in your app, side by side.
- Click every new button and menu item yourself.
- Leave a long video looping and watch RAM in Task Manager.
- If the agent repeats the same failed fix, stop it and say: "Write the root cause with evidence before changing more code."
