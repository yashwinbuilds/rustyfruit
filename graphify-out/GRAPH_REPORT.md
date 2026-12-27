# Graph Report - rust-port  (2026-12-27)

## Corpus Check
- 44 files · ~39,848 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 10 file(s) not represented in the graph (top: .slint 6, .toml 1, .ico 1)

## Summary
- 864 nodes · 1667 edges · 45 communities (28 shown, 17 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 76 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `014cb627`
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
- parity_core.rs
- discoverer.rs
- MetaKey
- PlayerEvent
- win32_host.rs
- instance.rs
- VideoHost
- media.rs
- Media
- HostEvent
- Language
- .as_ptr
- player.rs
- .new
- MarqueeOption
- Equalizer
- AdjustOption
- LogoOption
- DialogEvent
- parent_subclass_wndproc
- LogLevel
- extract_hwnd
- NavigateMode
- log_shim.c
- libvlc-safe
- read_module_list
- RustPlay (Windows 10/11 x64)
- rustplay_install_log_cb
- RustPlay Credits & Licensing

## God Nodes (most connected - your core abstractions)
1. `MediaPlayer` - 91 edges
2. `AppState` - 82 edges
3. `VlcError` - 60 edges
4. `VlcInstance` - 51 edges
5. `VideoHost` - 31 edges
6. `MetaKey` - 30 edges
7. `last_errmsg()` - 27 edges
8. `Media` - 25 edges
9. `PlayerEvent` - 25 edges
10. `Playlist` - 23 edges

## Surprising Connections (you probably didn't know these)
- `build_menu_entries()` --calls--> `elide_left()`  [INFERRED]
  crates/app/src/menus.rs → crates/core/src/format.rs
- `ensure_dialog()` --calls--> `register_file_associations()`  [INFERRED]
  crates/app/src/dialogs.rs → crates/libvlc-safe/src/win32_platform.rs
- `populate_bookmarks()` --calls--> `format_time_ms()`  [INFERRED]
  crates/app/src/dialogs.rs → crates/core/src/format.rs
- `populate_prefs()` --calls--> `default_hotkeys()`  [INFERRED]
  crates/app/src/dialogs.rs → crates/core/src/hotkeys.rs
- `populate_all_opts()` --calls--> `builtin_core_options()`  [INFERRED]
  crates/app/src/dialogs.rs → crates/core/src/all_options.rs

## Import Cycles
- None detected.

## Communities (45 total, 17 thin omitted)

### Community 1 - "settings.rs"
Cohesion: 0.06
Nodes (33): builtin_core_options(), VlcOptionSpec, ContinuePlaybackMode, Always, Ask, Never, AppSettings, audio_filter_chain() (+25 more)

### Community 2 - "dialogs.rs"
Cohesion: 0.08
Nodes (43): ALL_FSC_TB, ALL_MAIN_TB, ensure_dialog(), get_video_filter(), open_dialog(), populate_all_opts(), populate_bookmarks(), populate_effects() (+35 more)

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
Cohesion: 0.10
Nodes (11): last_errmsg(), VlcError, InstanceCreate, InteriorNul, MediaCreate, OperationFailed, PlayerCreate, UnsupportedWindowHandle (+3 more)

### Community 8 - "playback.rs"
Cohesion: 0.08
Nodes (14): build_menu_entries(), item(), sep(), AbLoop, AbLoopStep, Cleared, SetA, SetBAndLoop (+6 more)

### Community 9 - "parity_core.rs"
Cohesion: 0.08
Nodes (18): build_snapshot_filename(), clamp_jump(), elide_left(), format_time_label(), format_time_ms(), format_window_title(), RATE_TABLE, step_rate() (+10 more)

### Community 10 - "discoverer.rs"
Cohesion: 0.10
Nodes (11): media_library_items(), MediaDiscoverer, rd_event_cb(), RdCtx, renderer_item_from_held_ptr(), RendererDiscoverer, RendererEvent, Added (+3 more)

### Community 11 - "MetaKey"
Cohesion: 0.07
Nodes (27): MetaKey, Actors, Album, AlbumArtist, Artist, ArtworkUrl, Copyright, Date (+19 more)

### Community 12 - "PlayerEvent"
Cohesion: 0.11
Nodes (23): event_trampoline(), PlayerEvent, Buffering, ChapterChanged, EncounteredError, EndReached, EsAdded, EsDeleted (+15 more)

### Community 13 - "win32_host.rs"
Cohesion: 0.09
Nodes (9): HOST_CLASS_NAME, SavedWindowState, SUBCLASS_ID, THBN_CLICKED, THUMB_BTN_NEXT, THUMB_BTN_PLAY_PAUSE, THUMB_BTN_PREV, WM_APPCOMMAND (+1 more)

### Community 14 - "instance.rs"
Cohesion: 0.25
Nodes (8): cstr_opt(), dlg_cancel(), dlg_error(), dlg_login(), dlg_progress(), dlg_question(), dlg_update_progress(), log_sink()

### Community 16 - "media.rs"
Cohesion: 0.14
Nodes (8): fourcc_to_string(), MediaStats, MediaTrackInfo, TrackKindInfo, Audio, Subtitle, Unknown, Video

### Community 18 - "HostEvent"
Cohesion: 0.14
Nodes (14): emit(), emit_ptr(), HostCallbackState, HostEvent, AppCommand, Click, DoubleClick, KeyDown (+6 more)

### Community 19 - "Language"
Cohesion: 0.15
Nodes (10): Language, De, En, Es, Fr, Hi, Kn, Te (+2 more)

### Community 21 - "player.rs"
Cohesion: 0.19
Nodes (5): AttachedEvents, EventCallbackCtx, read_track_desc_list(), SUBSCRIBED_EVENTS, TrackEntry

### Community 22 - ".new"
Cohesion: 0.13
Nodes (3): AudioDeviceEntry, ChapterEntry, TitleEntry

### Community 23 - "MarqueeOption"
Cohesion: 0.16
Nodes (11): MarqueeOption, Color, Enable, Opacity, Position, Refresh, Size, Text (+3 more)

### Community 25 - "AdjustOption"
Cohesion: 0.23
Nodes (7): AdjustOption, Brightness, Contrast, Enable, Gamma, Hue, Saturation

### Community 26 - "LogoOption"
Cohesion: 0.20
Nodes (9): LogoOption, Delay, Enable, File, Opacity, Position, Repeat, X (+1 more)

### Community 27 - "DialogEvent"
Cohesion: 0.18
Nodes (11): DialogEvent, Cancel, Error, Login, Progress, Question, UpdateProgress, DialogQuestionType (+3 more)

### Community 28 - "parent_subclass_wndproc"
Cohesion: 0.25
Nodes (6): find_workerw(), FilesDropped, ThumbButton, key_modifiers(), parent_subclass_wndproc(), video_host_wndproc()

### Community 29 - "LogLevel"
Cohesion: 0.20
Nodes (8): DialogCallbackCtx, LogCallbackCtx, LogEntry, LogLevel, Debug, Error, Notice, Warning

### Community 31 - "NavigateMode"
Cohesion: 0.25
Nodes (7): NavigateMode, Activate, Down, Left, Popup, Right, Up

### Community 33 - "libvlc-safe"
Cohesion: 0.40
Nodes (6): libvlc-safe, libvlc-sys-local, rustplay, rustplay-core, rustplay-proto, rustplay-storage

### Community 35 - "RustPlay (Windows 10/11 x64)"
Cohesion: 0.40
Nodes (4): Build, Package Release Bundle, RustPlay (Windows 10/11 x64), Test & Quality Gates

### Community 37 - "RustPlay Credits & Licensing"
Cohesion: 0.50
Nodes (3): Corresponding Source, RustPlay Credits & Licensing, Third-Party Components

## Knowledge Gaps
- **182 isolated node(s):** `LOG_CAP`, `ALL_MAIN_TB`, `ALL_FSC_TB`, `VIDEO_FILTER_KEYS`, `RATE_TABLE` (+177 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 378 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **17 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `AppState` connect `AppState` to `settings.rs`, `dialogs.rs`, `MediaPlayer`, `app_state.rs`, `Playlist`, `win32_platform.rs`, `VlcError`, `playback.rs`, `discoverer.rs`, `PlayerEvent`, `VideoHost`, `HostEvent`, `Equalizer`, `DialogEvent`, `LogLevel`?**
  _High betweenness centrality (0.386) - this node is a cross-community bridge._
- **Why does `MediaPlayer` connect `MediaPlayer` to `AppState`, `app_state.rs`, `VlcError`, `discoverer.rs`, `VideoHost`, `Media`, `player.rs`, `.new`, `MarqueeOption`, `Equalizer`, `AdjustOption`, `LogoOption`, `NavigateMode`?**
  _High betweenness centrality (0.174) - this node is a cross-community bridge._
- **Why does `VlcInstance` connect `VlcError` to `AppState`, `read_module_list`, `app_state.rs`, `discoverer.rs`, `instance.rs`, `media.rs`, `Media`, `.as_ptr`, `player.rs`, `.new`, `LogLevel`?**
  _High betweenness centrality (0.118) - this node is a cross-community bridge._
- **What connects `LOG_CAP`, `ALL_MAIN_TB`, `ALL_FSC_TB` to the rest of the system?**
  _182 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `AppState` be split into smaller, more focused modules?**
  _Cohesion score 0.13127646702964307 - nodes in this community are weakly interconnected._
- **Should `settings.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.05701754385964912 - nodes in this community are weakly interconnected._
- **Should `dialogs.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.07676767676767676 - nodes in this community are weakly interconnected._