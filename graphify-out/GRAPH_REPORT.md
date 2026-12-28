# Graph Report - rust-port  (2026-12-28)

## Corpus Check
- 44 files · ~40,713 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: .slint 6, .toml 1, .ico 1)

## Summary
- 868 nodes · 1674 edges · 44 communities (31 shown, 13 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 78 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `5f02a520`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- AppState
- settings.rs
- dialogs.rs
- MediaPlayer
- app_state.rs
- Playlist
- win32_platform.rs
- VlcError
- playback.rs
- Language
- discoverer.rs
- MetaKey
- PlayerEvent
- win32_host.rs
- instance.rs
- VideoHost
- parity_core.rs
- read_track_desc_list
- HostEvent
- sout.rs
- hotkeys.rs
- player.rs
- StreamTarget
- MarqueeOption
- Equalizer
- AdjustOption
- LogoOption
- NotifyMode
- parent_subclass_wndproc
- WheelMode
- extract_hwnd
- NavigateMode
- log_shim.c
- libvlc-safe
- ThemeMode
- RustPlay (Windows 10/11 x64)
- rustplay_install_log_cb
- RustPlay Credits & Licensing

## God Nodes (most connected - your core abstractions)
1. `MediaPlayer` - 91 edges
2. `AppState` - 82 edges
3. `VlcError` - 60 edges
4. `VlcInstance` - 53 edges
5. `VideoHost` - 31 edges
6. `MetaKey` - 30 edges
7. `last_errmsg()` - 27 edges
8. `Media` - 25 edges
9. `PlayerEvent` - 25 edges
10. `Playlist` - 23 edges

## Surprising Connections (you probably didn't know these)
- `build_menu_entries()` --calls--> `elide_left()`  [INFERRED]
  crates/app/src/menus.rs → crates/core/src/format.rs
- `unit_hotkeys_table_and_conflicts()` --calls--> `default_hotkeys()`  [INFERRED]
  crates/core/tests/parity_core.rs → crates/core/src/hotkeys.rs
- `ensure_dialog()` --calls--> `build_convert_sout()`  [INFERRED]
  crates/app/src/dialogs.rs → crates/core/src/sout.rs
- `ensure_dialog()` --calls--> `build_stream_sout()`  [INFERRED]
  crates/app/src/dialogs.rs → crates/core/src/sout.rs
- `ensure_dialog()` --calls--> `register_file_associations()`  [INFERRED]
  crates/app/src/dialogs.rs → crates/libvlc-safe/src/win32_platform.rs

## Import Cycles
- None detected.

## Communities (44 total, 13 thin omitted)

### Community 0 - "AppState"
Cohesion: 0.10
Nodes (10): AppState, build_snapshot_filename(), clamp_jump(), elide_left(), format_time_label(), format_time_ms(), format_window_title(), RATE_TABLE (+2 more)

### Community 1 - "settings.rs"
Cohesion: 0.13
Nodes (13): ContinuePlaybackMode, Always, Ask, Never, AppSettings, audio_filter_chain(), AudioFxSettings, build_libvlc_args() (+5 more)

### Community 2 - "dialogs.rs"
Cohesion: 0.12
Nodes (28): ALL_FSC_TB, ALL_MAIN_TB, ensure_dialog(), get_video_filter(), open_dialog(), populate_all_opts(), populate_bookmarks(), populate_effects() (+20 more)

### Community 4 - "app_state.rs"
Cohesion: 0.07
Nodes (17): embed_windows_icon(), main(), LOG_CAP, CliArgs, main(), parse_cli(), schedule_drain(), wire_ui_callbacks() (+9 more)

### Community 5 - "Playlist"
Cohesion: 0.06
Nodes (25): cmp_ci(), cmp_num_or_str(), collect_files(), parse_m3u(), Playlist, PlaylistItem, RepeatMode, All (+17 more)

### Community 6 - "win32_platform.rs"
Cohesion: 0.06
Nodes (25): add_to_recent_docs(), CF_UNICODETEXT, clipboard_get_text(), clipboard_set_text(), CLSID_TASKBAR_LIST, DRIVE_CDROM, GENERIC_WRITE_ACCESS, IID_ITASKBAR_LIST3 (+17 more)

### Community 7 - "VlcError"
Cohesion: 0.07
Nodes (13): last_errmsg(), VlcError, InstanceCreate, InteriorNul, MediaCreate, OperationFailed, PlayerCreate, UnsupportedWindowHandle (+5 more)

### Community 8 - "playback.rs"
Cohesion: 0.06
Nodes (21): build_menu_entries(), item(), sep(), AbLoop, AbLoopStep, Cleared, SetA, SetBAndLoop (+13 more)

### Community 9 - "Language"
Cohesion: 0.12
Nodes (12): builtin_core_options(), VlcOptionSpec, Language, De, En, Es, Fr, Hi (+4 more)

### Community 10 - "discoverer.rs"
Cohesion: 0.11
Nodes (11): media_library_items(), MediaDiscoverer, rd_event_cb(), RdCtx, renderer_item_from_held_ptr(), RendererDiscoverer, RendererEvent, Added (+3 more)

### Community 11 - "MetaKey"
Cohesion: 0.05
Nodes (36): fourcc_to_string(), Media, MediaStats, MediaTrackInfo, MetaKey, Actors, Album, AlbumArtist (+28 more)

### Community 12 - "PlayerEvent"
Cohesion: 0.11
Nodes (23): event_trampoline(), PlayerEvent, Buffering, ChapterChanged, EncounteredError, EndReached, EsAdded, EsDeleted (+15 more)

### Community 13 - "win32_host.rs"
Cohesion: 0.09
Nodes (9): HOST_CLASS_NAME, SavedWindowState, SUBCLASS_ID, THBN_CLICKED, THUMB_BTN_NEXT, THUMB_BTN_PLAY_PAUSE, THUMB_BTN_PREV, WM_APPCOMMAND (+1 more)

### Community 14 - "instance.rs"
Cohesion: 0.08
Nodes (29): cstr_opt(), DialogCallbackCtx, DialogEvent, Cancel, Error, Login, Progress, Question (+21 more)

### Community 16 - "parity_core.rs"
Cohesion: 0.17
Nodes (3): unit_hotkeys_table_and_conflicts(), clean_path(), main()

### Community 18 - "HostEvent"
Cohesion: 0.14
Nodes (14): emit(), emit_ptr(), HostCallbackState, HostEvent, AppCommand, Click, DoubleClick, KeyDown (+6 more)

### Community 19 - "sout.rs"
Cohesion: 0.36
Nodes (7): build_convert_sout(), build_record_sout(), build_stream_sout(), builtin_profiles(), transcode_segment(), TranscodeProfile, unit_mrl_sout_and_settings()

### Community 20 - "hotkeys.rs"
Cohesion: 0.39
Nodes (6): default_hotkeys(), detect_conflicts(), find_action_for_key(), HotkeyEntry, KeyCombo, vk_to_key_name()

### Community 21 - "player.rs"
Cohesion: 0.12
Nodes (6): AttachedEvents, AudioDeviceEntry, ChapterEntry, EventCallbackCtx, SUBSCRIBED_EVENTS, TitleEntry

### Community 22 - "StreamTarget"
Cohesion: 0.25
Nodes (8): StreamTarget, File, Http, Mmsh, Rist, RtpTs, Rtsp, Udp

### Community 23 - "MarqueeOption"
Cohesion: 0.17
Nodes (11): MarqueeOption, Color, Enable, Opacity, Position, Refresh, Size, Text (+3 more)

### Community 25 - "AdjustOption"
Cohesion: 0.23
Nodes (7): AdjustOption, Brightness, Contrast, Enable, Gamma, Hue, Saturation

### Community 26 - "LogoOption"
Cohesion: 0.20
Nodes (9): LogoOption, Delay, Enable, File, Opacity, Position, Repeat, X (+1 more)

### Community 27 - "NotifyMode"
Cohesion: 0.50
Nodes (4): NotifyMode, Always, Minimized, Never

### Community 28 - "parent_subclass_wndproc"
Cohesion: 0.25
Nodes (6): find_workerw(), FilesDropped, ThumbButton, key_modifiers(), parent_subclass_wndproc(), video_host_wndproc()

### Community 29 - "WheelMode"
Cohesion: 0.50
Nodes (4): WheelMode, Ignore, Seek, Volume

### Community 31 - "NavigateMode"
Cohesion: 0.25
Nodes (7): NavigateMode, Activate, Down, Left, Popup, Right, Up

### Community 33 - "libvlc-safe"
Cohesion: 0.40
Nodes (6): libvlc-safe, libvlc-sys-local, rustplay, rustplay-core, rustplay-proto, rustplay-storage

### Community 34 - "ThemeMode"
Cohesion: 0.67
Nodes (3): ThemeMode, Dark, Light

### Community 35 - "RustPlay (Windows 10/11 x64)"
Cohesion: 0.40
Nodes (4): Build, Package Release Bundle, RustPlay (Windows 10/11 x64), Test & Quality Gates

### Community 37 - "RustPlay Credits & Licensing"
Cohesion: 0.50
Nodes (3): Corresponding Source, RustPlay Credits & Licensing, Third-Party Components

## Knowledge Gaps
- **182 isolated node(s):** `LOG_CAP`, `ALL_MAIN_TB`, `ALL_FSC_TB`, `VIDEO_FILTER_KEYS`, `RATE_TABLE` (+177 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 381 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **13 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `AppState` to `settings.rs`, `MediaPlayer`, `app_state.rs`, `Playlist`, `win32_platform.rs`, `VlcError`, `playback.rs`, `discoverer.rs`, `PlayerEvent`, `instance.rs`, `VideoHost`, `HostEvent`, `sout.rs`, `Equalizer`?**
  _High betweenness centrality (0.385) - this node is a cross-community bridge._
- **Why does `MediaPlayer` connect `MediaPlayer` to `AppState`, `app_state.rs`, `VlcError`, `MetaKey`, `VideoHost`, `read_track_desc_list`, `player.rs`, `MarqueeOption`, `Equalizer`, `AdjustOption`, `LogoOption`, `NavigateMode`?**
  _High betweenness centrality (0.173) - this node is a cross-community bridge._
- **Why does `VlcInstance` connect `VlcError` to `AppState`, `app_state.rs`, `discoverer.rs`, `MetaKey`, `instance.rs`, `player.rs`?**
  _High betweenness centrality (0.122) - this node is a cross-community bridge._
- **What connects `LOG_CAP`, `ALL_MAIN_TB`, `ALL_FSC_TB` to the rest of the system?**
  _182 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `AppState` be split into smaller, more focused modules?**
  _Cohesion score 0.10059676044330776 - nodes in this community are weakly interconnected._
- **Should `settings.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.13043478260869565 - nodes in this community are weakly interconnected._
- **Should `dialogs.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12162162162162163 - nodes in this community are weakly interconnected._