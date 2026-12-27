# Graph Report - rust-port  (2026-12-27)

## Corpus Check
- Corpus is ~38,473 words - fits in a single context window. You may not need a graph.

## Summary
- 846 nodes · 1629 edges · 46 communities (30 shown, 16 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 76 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- App State & Playback Actions
- Media Metadata & Track Info
- Media & Renderer Discoverers
- Menus & Storage Integration
- App Entry & Event Loop
- MediaPlayer Core Wrapper
- Playlist Parsing & Sorting
- Win32 Shell & Platform Helpers
- VLC Error & Async Startup
- Dialogs & Filter Wiring
- Player Event Trampoline
- Settings & Audio FX Config
- VideoHost Lifecycle
- Core Options & i18n
- VLC Instance & Dialog FFI
- Win32 Host Constants
- Discoverer Info Types
- Audio Device & Chapter Types
- Marquee Options
- Equalizer Wrapper
- Host Event Helpers
- Core Parity Tests
- Video Adjust Options
- Logo Overlay Options
- Sout Transcode Profiles
- Dialog Event Variants
- HostEvent Variants
- Hotkeys Table & Matching
- Log & Dialog Callback State
- Stream Target Variants
- HWND & Overlay Attachment
- MSVCRT Log Shim (C)
- Track Description Reader
- Workspace Crates
- Module Description Reader
- Continue Playback Enum
- Notify Mode Enum
- Wheel Mode Enum
- libvlc-sys-local FFI Root
- Host Callback State

## God Nodes (most connected - your core abstractions)
1. `MediaPlayer` - 91 edges
2. `AppState` - 76 edges
3. `VlcError` - 60 edges
4. `VlcInstance` - 51 edges
5. `MetaKey` - 30 edges
6. `VideoHost` - 28 edges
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

## Communities (46 total, 16 thin omitted)

### Community 0 - "App State & Playback Actions"
Cohesion: 0.11
Nodes (8): AppState, build_snapshot_filename(), clamp_jump(), elide_left(), format_window_title(), RATE_TABLE, step_rate(), step_volume()

### Community 1 - "Media Metadata & Track Info"
Cohesion: 0.05
Nodes (36): fourcc_to_string(), Media, MediaStats, MediaTrackInfo, MetaKey, Actors, Album, AlbumArtist (+28 more)

### Community 2 - "Media & Renderer Discoverers"
Cohesion: 0.06
Nodes (21): media_library_items(), MediaDiscoverer, rd_event_cb(), RdCtx, renderer_item_from_held_ptr(), RendererDiscoverer, RendererEvent, Added (+13 more)

### Community 3 - "Menus & Storage Integration"
Cohesion: 0.06
Nodes (21): build_menu_entries(), item(), sep(), AbLoop, AbLoopStep, Cleared, SetA, SetBAndLoop (+13 more)

### Community 4 - "App Entry & Event Loop"
Cohesion: 0.06
Nodes (19): embed_windows_icon(), main(), LOG_CAP, CliArgs, main(), parse_cli(), schedule_drain(), wire_ui_callbacks() (+11 more)

### Community 6 - "Playlist Parsing & Sorting"
Cohesion: 0.06
Nodes (25): cmp_ci(), cmp_num_or_str(), collect_files(), parse_m3u(), Playlist, PlaylistItem, RepeatMode, All (+17 more)

### Community 7 - "Win32 Shell & Platform Helpers"
Cohesion: 0.06
Nodes (25): add_to_recent_docs(), CF_UNICODETEXT, clipboard_get_text(), clipboard_set_text(), CLSID_TASKBAR_LIST, DRIVE_CDROM, GENERIC_WRITE_ACCESS, IID_ITASKBAR_LIST3 (+17 more)

### Community 8 - "VLC Error & Async Startup"
Cohesion: 0.10
Nodes (11): last_errmsg(), VlcError, InstanceCreate, InteriorNul, MediaCreate, OperationFailed, PlayerCreate, UnsupportedWindowHandle (+3 more)

### Community 9 - "Dialogs & Filter Wiring"
Cohesion: 0.13
Nodes (28): ALL_FSC_TB, ALL_MAIN_TB, ensure_dialog(), get_video_filter(), open_dialog(), populate_all_opts(), populate_bookmarks(), populate_effects() (+20 more)

### Community 10 - "Player Event Trampoline"
Cohesion: 0.11
Nodes (23): event_trampoline(), PlayerEvent, Buffering, ChapterChanged, EncounteredError, EndReached, EsAdded, EsDeleted (+15 more)

### Community 11 - "Settings & Audio FX Config"
Cohesion: 0.15
Nodes (12): AppSettings, audio_filter_chain(), AudioFxSettings, build_libvlc_args(), build_media_fx_options(), ThemeMode, Dark, Light (+4 more)

### Community 13 - "Core Options & i18n"
Cohesion: 0.12
Nodes (12): builtin_core_options(), VlcOptionSpec, Language, De, En, Es, Fr, Hi (+4 more)

### Community 14 - "VLC Instance & Dialog FFI"
Cohesion: 0.25
Nodes (8): cstr_opt(), dlg_cancel(), dlg_error(), dlg_login(), dlg_progress(), dlg_question(), dlg_update_progress(), log_sink()

### Community 15 - "Win32 Host Constants"
Cohesion: 0.11
Nodes (8): HOST_CLASS_NAME, SUBCLASS_ID, THBN_CLICKED, THUMB_BTN_NEXT, THUMB_BTN_PLAY_PAUSE, THUMB_BTN_PREV, WM_APPCOMMAND, WM_RUSTPLAY_TRAY

### Community 17 - "Audio Device & Chapter Types"
Cohesion: 0.13
Nodes (3): AudioDeviceEntry, ChapterEntry, TitleEntry

### Community 18 - "Marquee Options"
Cohesion: 0.16
Nodes (11): MarqueeOption, Color, Enable, Opacity, Position, Refresh, Size, Text (+3 more)

### Community 20 - "Host Event Helpers"
Cohesion: 0.23
Nodes (8): emit(), emit_ptr(), find_workerw(), FilesDropped, ThumbButton, key_modifiers(), parent_subclass_wndproc(), video_host_wndproc()

### Community 21 - "Core Parity Tests"
Cohesion: 0.18
Nodes (3): unit_hotkeys_table_and_conflicts(), clean_path(), main()

### Community 22 - "Video Adjust Options"
Cohesion: 0.23
Nodes (7): AdjustOption, Brightness, Contrast, Enable, Gamma, Hue, Saturation

### Community 23 - "Logo Overlay Options"
Cohesion: 0.20
Nodes (9): LogoOption, Delay, Enable, File, Opacity, Position, Repeat, X (+1 more)

### Community 24 - "Sout Transcode Profiles"
Cohesion: 0.36
Nodes (7): build_convert_sout(), build_record_sout(), build_stream_sout(), builtin_profiles(), transcode_segment(), TranscodeProfile, unit_mrl_sout_and_settings()

### Community 25 - "Dialog Event Variants"
Cohesion: 0.18
Nodes (11): DialogEvent, Cancel, Error, Login, Progress, Question, UpdateProgress, DialogQuestionType (+3 more)

### Community 26 - "HostEvent Variants"
Cohesion: 0.18
Nodes (11): HostEvent, AppCommand, Click, DoubleClick, KeyDown, MouseMove, MouseWheel, RightClick (+3 more)

### Community 27 - "Hotkeys Table & Matching"
Cohesion: 0.33
Nodes (6): default_hotkeys(), detect_conflicts(), find_action_for_key(), HotkeyEntry, KeyCombo, vk_to_key_name()

### Community 28 - "Log & Dialog Callback State"
Cohesion: 0.20
Nodes (8): DialogCallbackCtx, LogCallbackCtx, LogEntry, LogLevel, Debug, Error, Notice, Warning

### Community 29 - "Stream Target Variants"
Cohesion: 0.25
Nodes (8): StreamTarget, File, Http, Mmsh, Rist, RtpTs, Rtsp, Udp

### Community 33 - "Workspace Crates"
Cohesion: 0.40
Nodes (6): libvlc-safe, libvlc-sys-local, rustplay, rustplay-core, rustplay-proto, rustplay-storage

### Community 35 - "Continue Playback Enum"
Cohesion: 0.50
Nodes (4): ContinuePlaybackMode, Always, Ask, Never

### Community 36 - "Notify Mode Enum"
Cohesion: 0.50
Nodes (4): NotifyMode, Always, Minimized, Never

### Community 37 - "Wheel Mode Enum"
Cohesion: 0.50
Nodes (4): WheelMode, Ignore, Seek, Volume

## Knowledge Gaps
- **177 isolated node(s):** `LOG_CAP`, `ALL_MAIN_TB`, `ALL_FSC_TB`, `VIDEO_FILTER_KEYS`, `RATE_TABLE` (+172 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 370 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `App State & Playback Actions` to `Media & Renderer Discoverers`, `Menus & Storage Integration`, `App Entry & Event Loop`, `MediaPlayer Core Wrapper`, `Playlist Parsing & Sorting`, `Win32 Shell & Platform Helpers`, `VLC Error & Async Startup`, `Player Event Trampoline`, `Settings & Audio FX Config`, `VideoHost Lifecycle`, `Equalizer Wrapper`, `Sout Transcode Profiles`, `Dialog Event Variants`, `HostEvent Variants`, `Log & Dialog Callback State`?**
  _High betweenness centrality (0.386) - this node is a cross-community bridge._
- **Why does `MediaPlayer` connect `MediaPlayer Core Wrapper` to `App State & Playback Actions`, `Track Description Reader`, `Media & Renderer Discoverers`, `Media Metadata & Track Info`, `App Entry & Event Loop`, `VLC Error & Async Startup`, `VideoHost Lifecycle`, `Audio Device & Chapter Types`, `Marquee Options`, `Equalizer Wrapper`, `Video Adjust Options`, `Logo Overlay Options`?**
  _High betweenness centrality (0.178) - this node is a cross-community bridge._
- **Why does `VlcInstance` connect `VLC Error & Async Startup` to `App State & Playback Actions`, `Media Metadata & Track Info`, `Media & Renderer Discoverers`, `Module Description Reader`, `App Entry & Event Loop`, `VLC Instance & Dialog FFI`, `Discoverer Info Types`, `Audio Device & Chapter Types`, `Log & Dialog Callback State`?**
  _High betweenness centrality (0.121) - this node is a cross-community bridge._
- **What connects `LOG_CAP`, `ALL_MAIN_TB`, `ALL_FSC_TB` to the rest of the system?**
  _177 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `App State & Playback Actions` be split into smaller, more focused modules?**
  _Cohesion score 0.11256830601092896 - nodes in this community are weakly interconnected._
- **Should `Media Metadata & Track Info` be split into smaller, more focused modules?**
  _Cohesion score 0.05143191116306254 - nodes in this community are weakly interconnected._
- **Should `Media & Renderer Discoverers` be split into smaller, more focused modules?**
  _Cohesion score 0.057329462989840346 - nodes in this community are weakly interconnected._