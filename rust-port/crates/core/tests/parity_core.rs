use std::path::Path;

use rustplay_core::all_options::builtin_core_options;
use rustplay_core::format::{
    build_snapshot_filename, clamp_jump, elide_left, format_time_label, format_time_ms,
    format_window_title, path_to_file_uri, step_rate, step_volume,
};
use rustplay_core::hotkeys::{
    default_hotkeys, detect_conflicts, find_action_for_key, vk_to_key_name,
};
use rustplay_core::i18n::{Language, strings};
use rustplay_core::mrl::{
    CaptureOpenRequest, DiscKind, DiscOpenRequest, build_capture_mrl_and_options,
    build_disc_mrl_and_options, build_open_more_options, clipboard_candidate, is_playlist_ext,
    is_subtitle_ext,
};
use rustplay_core::playback::{
    AbLoop, AbLoopStep, Bookmark, RecentList, SyncBookmarks, should_save_resume_position,
};
use rustplay_core::playlist::{Playlist, PlaylistItem, RepeatMode, SortColumn, parse_m3u};
use rustplay_core::settings::{
    AppSettings, build_libvlc_args, build_media_fx_options, caching_network_from_file,
};
use rustplay_core::sout::{
    StreamTarget, build_convert_sout, build_record_sout, build_stream_sout, builtin_profiles,
    escape_sout_value,
};

#[test]
fn unit_time_format_and_title() {
    assert_eq!(format_time_ms(0), "00:00");
    assert_eq!(format_time_ms(65_000), "01:05");
    assert_eq!(format_time_ms(3_661_000), "01:01:01");
    assert_eq!(format_time_label(10_000, 60_000, false), "00:10 / 01:00");
    assert_eq!(format_time_label(10_000, 60_000, true), "-00:50 / 01:00");
    assert_eq!(format_window_title("$Z", Some("Song"), Some("Artist"), None, None), "Artist - Song - RustPlay");
    assert_eq!(format_window_title("$Z", None, None, None, Some("clip.mp4")), "clip.mp4 - RustPlay");
    assert_eq!(format_window_title("$Z", None, None, None, None), "RustPlay");
    assert_eq!(elide_left("C:\\very\\long\\folder\\movie.mkv", 16), "...der\\movie.mkv");
}

#[test]
fn unit_vol_step_jumps_and_rates() {
    assert_eq!(step_volume(100, 1, 125), 105);
    assert_eq!(step_volume(124, 1, 125), 125);
    assert_eq!(step_volume(120, 3, 200), 135);
    assert_eq!(step_volume(2, -1, 125), 0);
    assert_eq!(clamp_jump(5_000, 10_000, 60_000), 10_000);
    assert_eq!(clamp_jump(2_000, 10_000, -5_000), 0);
    assert!((step_rate(1.0, true, false) - 1.10).abs() < 0.001);
    assert!((step_rate(1.0, true, true) - 1.10).abs() < 0.001);
    assert!((step_rate(1.0, false, false) - 0.90).abs() < 0.001);
    assert!(path_to_file_uri(Path::new("C:/media/my song.srt")).contains("my%20song.srt"));
    assert!(build_snapshot_filename(Path::new("C:/snaps"), "rp-", "jpg", true, 7).ends_with("rp-00007.jpg"));
}

#[test]
fn unit_playlist_crud_sort_filter_modes_and_export() {
    let mut pl = Playlist::new();
    assert_eq!(SortColumn::all().len(), 13);
    pl.add(PlaylistItem {
        mrl: "file:///b.mp4".into(),
        title: "Beta".into(),
        artist: "Zed".into(),
        duration_ms: 20_000,
        track_number: "2".into(),
        ..PlaylistItem::default()
    });
    pl.add(PlaylistItem {
        mrl: "file:///a.mp4".into(),
        title: "Alpha".into(),
        artist: "Amy".into(),
        duration_ms: 5_000,
        track_number: "10".into(),
        ..PlaylistItem::default()
    });
    pl.sort_by(SortColumn::Title, true);
    assert_eq!(pl.items[0].title, "Alpha");
    pl.sort_by(SortColumn::TrackNumber, true);
    assert_eq!(pl.items[0].track_number, "2");
    assert_eq!(pl.filtered_indices("amy"), vec![1]);
    assert_eq!(pl.repeat.cycle(), RepeatMode::All);
    assert_eq!(pl.repeat.cycle().cycle(), RepeatMode::One);

    pl.current_index = Some(0);
    assert_eq!(pl.advance_next(false), Some(1));
    assert_eq!(pl.advance_next(false), None);
    pl.repeat = RepeatMode::All;
    assert_eq!(pl.advance_next(false), Some(0));

    let m3u = pl.export_m3u();
    assert!(m3u.starts_with("#EXTM3U"));
    assert_eq!(parse_m3u(&m3u, None).len(), 2);
    assert!(pl.export_xspf().contains("<trackList>"));
    assert!(pl.export_html().contains("<ol>"));
    pl.remove(0);
    assert_eq!(pl.items.len(), 1);
}

#[test]
fn unit_scan_folder_filters_non_media() {
    let dir = std::env::temp_dir().join(format!("rp_scan_filter_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for name in [
        "clip.mp4",
        "song.flac",
        "movie.mkv",
        "list.m3u8",
        "notes.pdf",
        "readme.md",
        "photo.jpg",
        "sheet.xlsx",
        "archive.zip",
        "page.html",
    ] {
        std::fs::write(dir.join(name), b"x").unwrap();
    }
    let items = rustplay_core::playlist::scan_folder(&dir, false, "m3u", false);
    let _ = std::fs::remove_dir_all(&dir);
    let titles: Vec<&str> = items.iter().map(|i| i.title.as_str()).collect();
    assert_eq!(titles, vec!["clip.mp4", "list.m3u8", "movie.mkv", "song.flac"]);
}

#[test]
fn unit_ab_loop_resume_recents_bookmarks_and_sync() {
    let mut ab = AbLoop::default();
    assert_eq!(ab.press(0, true), AbLoopStep::Cleared); // Q-001 quirk preserved on request
    assert_eq!(ab.press(0, false), AbLoopStep::SetA(0));
    assert_eq!(ab.press(5_000, false), AbLoopStep::SetBAndLoop { a_ms: 0, b_ms: 5_000 });
    assert_eq!(ab.should_jump_to_a(4_999), None);
    assert_eq!(ab.should_jump_to_a(5_000), Some(0));
    assert_eq!(ab.press(5_100, false), AbLoopStep::Cleared);

    assert!(!should_save_resume_position(0.5, 59_000)); // Q-007
    assert!(!should_save_resume_position(0.04, 120_000));
    assert!(!should_save_resume_position(0.96, 120_000));
    assert!(should_save_resume_position(0.5, 120_000));

    let mut rec = RecentList::default();
    for i in 0..12 {
        rec.add(&format!("file:///m{i}.mp4"), r"skip");
    }
    rec.add("file:///skip_me.mp4", r"skip");
    assert_eq!(rec.items.len(), 10);
    assert_eq!(rec.items[0].mrl, "file:///m11.mp4");
    assert_eq!(RecentList::shortcut_for_index(0).as_deref(), Some("Ctrl+1"));
    assert_eq!(RecentList::shortcut_for_index(8).as_deref(), Some("Ctrl+9"));
    assert_eq!(RecentList::shortcut_for_index(9), None);

    let bm = Bookmark::new("Intro", 12_000);
    assert_eq!(bm.bytes_display, "-"); // Q-019

    let mut sync = SyncBookmarks::default();
    sync.mark_audio(10_500);
    sync.mark_sub(10_000);
    assert_eq!(sync.compute_sub_delay_delta_ms(), Some(500));
}

#[test]
fn unit_hotkeys_table_and_conflicts() {
    let hk = default_hotkeys();
    assert!(hk.len() >= 100); // all Windows bindings + Shift+L A-B loop
    assert!(detect_conflicts(&hk).is_empty(), "conflicts: {:?}", detect_conflicts(&hk));
    assert_eq!(find_action_for_key(&hk, false, false, true, "L").as_deref(), Some("key-ab-loop"));
    assert_eq!(find_action_for_key(&hk, true, false, false, "Q").as_deref(), Some("key-quit"));
    assert_eq!(find_action_for_key(&hk, false, false, true, "=").as_deref(), Some("key-faster"));
    assert_eq!(vk_to_key_name(0x46).as_deref(), Some("F"));
}

#[test]
fn unit_mrl_sout_and_settings() {
    let (mrl, opts) = build_disc_mrl_and_options(&DiscOpenRequest {
        kind: DiscKind::Dvd,
        device: "E:".into(),
        no_menus: true,
        title: Some(2),
        chapter: Some(3),
        audio_track: Some(1),
        sub_track: None,
    });
    assert_eq!(mrl, "dvdsimple:///E:/#2:3");
    assert_eq!(opts, vec![":audio-track=1"]);

    let (cap, cap_opts) = build_capture_mrl_and_options(&CaptureOpenRequest {
        desktop: true,
        video_device: String::new(),
        audio_device: String::new(),
        video_size: String::new(),
        screen_fps: 30.0,
    });
    assert_eq!(cap, "screen://");
    assert!(cap_opts.iter().any(|o| o.starts_with(":screen-fps=30.00")));
    assert_eq!(build_open_more_options(500, 10.0, 20.0, ":no-audio").len(), 5);
    assert!(is_subtitle_ext(Path::new("te.srt")));
    assert!(is_playlist_ext(Path::new("list.m3u8")));
    assert_eq!(clipboard_candidate("https://example.com/a.m3u8").as_deref(), Some("https://example.com/a.m3u8"));
    assert_eq!(clipboard_candidate("just plain text"), None);

    let profiles = builtin_profiles();
    assert_eq!(profiles.len(), 23);
    assert_eq!(escape_sout_value(r"C:\a'b\c"), r"C:\\a\'b\\c");
    let conv = build_convert_sout(&profiles[0], r"C:\out\my'vid.mp4", true, true, false);
    assert!(conv[0].contains("duplicate{dst=display"));
    let st = build_stream_sout(Some(&profiles[0]), &[StreamTarget::Http { port: 8080, path: "/live".into() }], false, true);
    assert!(st[0].contains("access=http") && st.contains(&":sout-all".to_owned()));
    let rec = build_record_sout(r"C:\rec\cap.ts", "ts", 5_500);
    assert!(rec[0].contains("duplicate{dst=display") && rec.contains(&":start-time=5.500".to_owned()));

    assert_eq!(caching_network_from_file(300), 900); // Q-004
    let mut s = AppSettings {
        lastfm_enabled: true,
        lastfm_username: "alice".into(),
        lastfm_password: "secret-password".into(),
        sub_text_scale: 140,
        audio_visual: "goom".into(),
        ..AppSettings::default()
    };
    assert!(!format!("{s:?}").contains("secret-password"));
    s.audio_fx.compressor_enabled = true;
    s.video_fx.sepia_enabled = true;
    let args = build_libvlc_args(&s);
    assert!(args.iter().any(|a| a == "--extraintf=audioscrobbler"));
    assert!(args.iter().any(|a| a == "--audio-filter=compressor"));
    assert!(args.iter().any(|a| a == "--sub-text-scale=140"));
    let fx = build_media_fx_options(&s, Some(101));
    assert!(fx.iter().any(|a| a == ":video-filter=sepia"));
    assert!(fx.iter().any(|a| a == ":program=101"));
    assert!(builtin_core_options().len() >= 45);
    assert_eq!(strings(Language::Te).menu_media, "మీడియా");
    assert_eq!(strings(Language::Kn).menu_media, "ಮಾಧ್ಯಮ");
}
