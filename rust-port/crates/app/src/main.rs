#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(unsafe_code)]
// Note: `#![forbid(unsafe_code)]` conflicts with `#[allow(unsafe_code)]` emitted by Slint's
// generated `ItemTreeVTable_static!` macro; zero `unsafe` code exists in our source files.

mod app_state;
mod dialogs;
mod menus;

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::Result;
use crossbeam_channel::bounded;
use libvlc_safe::{
    IpcServer, MediaPlayer, TaskbarThumbs, TrayIcon, VideoHost, VlcInstance, ipc_send_to_existing,
};
use rustplay_core::format::format_time_label;
use rustplay_core::playlist::{Playlist, SortColumn, parse_m3u};
use rustplay_core::settings::build_libvlc_args;
use rustplay_storage::AppStore;
use slint::{ComponentHandle, Timer, TimerMode};

use crate::app_state::AppState;

slint::include_modules!();

type AppHandle = (slint::Weak<MainWindow>, Rc<RefCell<AppState>>);

thread_local! {
    static UI_APP: RefCell<Option<AppHandle>> = const { RefCell::new(None) };
}

fn schedule_drain(queued: &Arc<AtomicBool>) {
    if !queued.swap(true, Ordering::AcqRel) {
        let q = Arc::clone(queued);
        let _ = slint::invoke_from_event_loop(move || {
            q.store(false, Ordering::Release);
            UI_APP.with(|cell| {
                let cloned = cell.borrow().as_ref().map(|(w, s)| (w.clone(), Rc::clone(s)));
                if let Some((uw, sr)) = cloned
                    && let Some(ui) = uw.upgrade()
                    && let Ok(mut st) = sr.try_borrow_mut()
                {
                    st.drain_all(&ui, &uw, &sr);
                }
            });
        });
    }
}

struct CliArgs {
    media: Vec<PathBuf>,
    urls: Vec<String>,
    sub: Option<PathBuf>,
    start_fs: bool,
    config_dir: Option<PathBuf>,
    smoke_exit_ms: Option<u64>,
    seek_at: Option<(u64, f32)>,
    skip_ipc: bool,
    open_dialog_arg: Option<String>,
    open_menu_arg: Option<String>,
    show_fsc: bool,
}

fn parse_cli() -> CliArgs {
    let mut out = CliArgs {
        media: Vec::new(),
        urls: Vec::new(),
        sub: None,
        start_fs: false,
        config_dir: None,
        smoke_exit_ms: None,
        seek_at: None,
        skip_ipc: false,
        open_dialog_arg: None,
        open_menu_arg: None,
        show_fsc: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--media" => {
                if let Some(p) = it.next() { out.media.push(PathBuf::from(p)); }
            }
            "--sub" => out.sub = it.next().map(PathBuf::from),
            "--fullscreen" => out.start_fs = true,
            "--show-fsc" => out.show_fsc = true,
            "--config-dir" => out.config_dir = it.next().map(PathBuf::from),
            "--no-ipc" => out.skip_ipc = true,
            "--open-dialog" => out.open_dialog_arg = it.next(),
            "--open-menu" => out.open_menu_arg = it.next(),
            "--smoke-exit-ms" => out.smoke_exit_ms = it.next().and_then(|s| s.parse().ok()),
            "--seek-at" => {
                if let Some(spec) = it.next()
                    && let Some((ms, pos)) = spec.split_once(':')
                    && let (Ok(ms), Ok(pos)) = (ms.parse(), pos.parse())
                {
                    out.seek_at = Some((ms, pos));
                }
            }
            other if !other.starts_with('-') => {
                if other.contains("://") {
                    out.urls.push(other.to_owned());
                } else {
                    out.media.push(PathBuf::from(other));
                }
            }
            _ => {}
        }
    }
    out
}

fn wire_ui_callbacks(ui: &MainWindow, ui_weak: &slint::Weak<MainWindow>, st_rc: &Rc<RefCell<AppState>>) {
    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_menu_clicked(move |name, x| {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().show_menu(&u, name.as_str(), x, 26.0, &sr, &uw);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_layout_changed(move || {
        // Synchronous WM_SIZE from SetWindowPos can re-enter here; skip safely.
        if let (Some(u), Ok(st)) = (uw.upgrade(), sr.try_borrow()) {
            st.update_video_layout(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_open_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().pick_and_open_file(&u, false);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_play_pause_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().action_play_pause(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_replay_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().action_replay(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_prev_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().action_prev(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_stop_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().action_stop(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_next_clicked(move || {
        if let Some(u) = uw.upgrade() {
            let _ = sr.borrow_mut().action_next(&u, true);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_loop_clicked(move || {
        if let Some(u) = uw.upgrade() {
            let mut st = sr.borrow_mut();
            st.playlist.repeat = st.playlist.repeat.cycle();
            st.sync_repeat_ui(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_random_clicked(move || {
        if let Some(u) = uw.upgrade() {
            let mut st = sr.borrow_mut();
            st.playlist.random = !st.playlist.random;
            u.set_is_random(st.playlist.random);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_speed_clicked(move |anchor_x| {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().toggle_speed_popup(&u, anchor_x, &sr, &uw);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_volume_boost_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().cycle_max_volume(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_zoom_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().cycle_zoom(&u, true);
        }
    });

    let sr = Rc::clone(st_rc);
    ui.on_text_input_focus_changed(move |focused| {
        if let Ok(mut st) = sr.try_borrow_mut() {
            st.text_input_focused = focused;
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_time_clicked(move || {
        if let Some(u) = uw.upgrade() {
            let mut st = sr.borrow_mut();
            st.show_remaining = !st.show_remaining;
            u.set_time_text(format_time_label(st.time_ms, st.length_ms, st.show_remaining).into());
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_time_double_clicked(move || {
        if uw.upgrade().is_some() {
            let mut st = sr.borrow_mut();
            dialogs::open_dialog(&mut st, &uw, &sr, "goto_time", "Go to Time");
        }
    });

    let sr = Rc::clone(st_rc);
    ui.on_seek_changed(move |pos| sr.borrow().player.set_position(pos));

    let sr = Rc::clone(st_rc);
    ui.on_volume_changed(move |v| {
        let mut st = sr.borrow_mut();
        let vol = v.round() as i32;
        let _ = st.player.set_volume(vol);
        st.settings.default_volume = vol;
    });

    let sr = Rc::clone(st_rc);
    ui.on_mute_clicked(move || sr.borrow().player.toggle_mute());

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_playlist_toggle_clicked(move || {
        if let Some(u) = uw.upgrade() {
            let mut st = sr.borrow_mut();
            st.settings.window.playlist_visible = !st.settings.window.playlist_visible;
            if !st.settings.window.playlist_visible {
                st.text_input_focused = false;
            }
            u.set_playlist_visible(st.settings.window.playlist_visible);
            st.update_video_layout(&u);
            st.persist_all();
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_fullscreen_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().toggle_fullscreen(&u, &uw, &sr);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_snapshot_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().take_snapshot(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_record_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().toggle_recording(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_ab_loop_clicked(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().press_ab_loop(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    ui.on_next_frame_clicked(move || sr.borrow().player.next_frame());

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_resume_accept(move || {
        if let Some(u) = uw.upgrade() {
            let st = sr.borrow();
            st.player.set_time_ms(st.pending_resume_ms);
            u.set_resume_banner_visible(false);
        }
    });
    let uw = ui_weak.clone();
    ui.on_resume_dismiss(move || {
        if let Some(u) = uw.upgrade() {
            u.set_resume_banner_visible(false);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_search_changed(move |_| {
        if let Some(u) = uw.upgrade() {
            sr.borrow().refresh_playlist_ui(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_sort_changed(move |idx| {
        if let Some(u) = uw.upgrade() {
            let mut st = sr.borrow_mut();
            if let Some(&col) = SortColumn::all().get(idx.max(0) as usize) {
                st.playlist.sort_by(col, true);
                st.refresh_playlist_ui(&u);
            }
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_source_changed(move |src| {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().load_playlist_source(&u, src);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_item_double_clicked(move |idx| {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().play_index(&u, idx.max(0) as usize, &[], 0);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_item_remove(move |idx| {
        if let Some(u) = uw.upgrade() {
            let mut st = sr.borrow_mut();
            st.playlist.remove(idx.max(0) as usize);
            st.refresh_playlist_ui(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_clear(move || {
        if let Some(u) = uw.upgrade() {
            let mut st = sr.borrow_mut();
            st.playlist.clear();
            st.refresh_playlist_ui(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_export(move || {
        if let Some(u) = uw.upgrade() {
            sr.borrow_mut().export_playlist_dialog(&u);
        }
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    ui.on_pl_import(move || {
        if let Some(u) = uw.upgrade()
            && let Some(p) = rfd::FileDialog::new()
                .add_filter("Playlists", &["m3u", "m3u8", "xspf", "pls"])
                .pick_file()
            && let Ok(txt) = std::fs::read_to_string(&p)
        {
            let mut st = sr.borrow_mut();
            for it in parse_m3u(&txt, p.parent()) {
                st.playlist.add(it);
            }
            st.refresh_playlist_ui(&u);
        }
    });
}

fn main() -> Result<()> {
    let start_instant = Instant::now();
    let args = Rc::new(parse_cli());

    let cfg_dir = args
        .config_dir
        .clone()
        .unwrap_or_else(AppStore::default_dir);
    let store = AppStore::open(cfg_dir)?;
    let settings = store.load_settings().unwrap_or_default();
    let userdata = store.load_userdata().unwrap_or_default();

    // Single-instance IPC (F-021): forward CLI files/URLs to running instance when enabled.
    if settings.one_instance && !args.skip_ipc && args.smoke_exit_ms.is_none() {
        let mut lines = Vec::new();
        for p in &args.media { lines.push(p.to_string_lossy().into_owned()); }
        for u in &args.urls { lines.push(u.clone()); }
        if !lines.is_empty() && ipc_send_to_existing(&lines.join("\n")) {
            return Ok(());
        }
    }

    let vlc_args = build_libvlc_args(&settings);
    let instance = VlcInstance::new(&vlc_args)?;
    let _ = instance.set_app_id("org.rustplay.player", "0.1.0", "");
    let _ = instance.set_user_agent("RustPlay/0.1.0", "RustPlay/0.1.0");
    let mut player = MediaPlayer::new(&instance)?;

    let ui = MainWindow::new()?;
    ui.show()?;
    println!(
        "STARTUP_MS={} LIBVLC_VERSION={}",
        start_instant.elapsed().as_millis(),
        VlcInstance::version()
    );

    let wake_queued = Arc::new(AtomicBool::new(false));
    let wake_cb: Arc<dyn Fn() + Send + Sync> = {
        let q = Arc::clone(&wake_queued);
        Arc::new(move || schedule_drain(&q))
    };

    let vlc_rx = player.attach_events(512, {
        let w = Arc::clone(&wake_cb);
        move || w()
    })?;
    let log_rx = instance.set_log_callback(512, {
        let w = Arc::clone(&wake_cb);
        move || w()
    });
    let dialog_rx = instance.set_dialog_callbacks(64, {
        let w = Arc::clone(&wake_cb);
        move || w()
    });
    let (ipc_tx, ipc_rx) = bounded(32);
    let ipc_srv = if settings.one_instance && !args.skip_ipc && args.smoke_exit_ms.is_none() {
        let w = Arc::clone(&wake_cb);
        Some(IpcServer::start(move |msg| {
            if ipc_tx.try_send(msg).is_ok() {
                w();
            }
        }))
    } else {
        None
    };

    // winit 0.30 realizes the native HWND inside `ui.run()` -> `resumed()`.
    let init_timer = Rc::new(Timer::default());
    let fs_timer = Rc::new(Timer::default());
    let seek_timer = Rc::new(Timer::default());
    let exit_timer = Rc::new(Timer::default());
    let attempts = Rc::new(Cell::new(0u32));

    let pending = Rc::new(RefCell::new(Some((
        instance, player, store, settings, userdata, vlc_rx, log_rx, dialog_rx, ipc_rx, ipc_srv,
        wake_cb,
    ))));
    let ui_w = ui.as_weak();
    let init_t = Rc::clone(&init_timer);
    let fs_t = Rc::clone(&fs_timer);
    let seek_t = Rc::clone(&seek_timer);
    let exit_t = Rc::clone(&exit_timer);
    let args_c = Rc::clone(&args);

    init_timer.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        let Some(ui) = ui_w.upgrade() else {
            init_t.stop();
            return;
        };
        let wake_for_host = pending
            .borrow()
            .as_ref()
            .map(|p| Arc::clone(&p.10))
            .unwrap_or_else(|| Arc::new(|| {}));
        match VideoHost::new(&ui.window().window_handle(), move || wake_for_host()) {
            Ok((host, host_rx)) => {
                init_t.stop();
                println!("HWND_READY_MS={}", start_instant.elapsed().as_millis());
                println!("DPI_SCALE={:.2}", host.dpi_scale());
                let Some((
                    instance, player, store, settings, userdata, vlc_rx, log_rx, dialog_rx,
                    ipc_rx, ipc_srv, wake_cb,
                )) = pending.borrow_mut().take()
                else {
                    return;
                };
                let tray = if settings.systray_enabled && args_c.smoke_exit_ms.is_none() {
                    TrayIcon::new(host.parent_hwnd_raw(), "RustPlay").ok()
                } else {
                    None
                };
                let thumbs = if args_c.smoke_exit_ms.is_none() {
                    TaskbarThumbs::new(host.parent_hwnd_raw())
                } else {
                    None
                };
                let st_rc = Rc::new(RefCell::new(AppState {
                    player,
                    renderer_discoverers: Vec::new(),
                    media_discoverer: None,
                    host,
                    _tray: tray,
                    thumbs,
                    _ipc: ipc_srv,
                    instance,
                    fsc: None,
                    menu_popup: None,
                    speed_popup: None,
                    dialog: None,
                    vlc_rx,
                    host_rx,
                    log_rx,
                    dialog_rx,
                    ipc_rx,
                    renderer_rx: None,
                    wake_cb,
                    store,
                    settings,
                    userdata,
                    playlist: Playlist::new(),
                    ab_loop: rustplay_core::playback::AbLoop::default(),
                    sync_bm: rustplay_core::playback::SyncBookmarks::default(),
                    active_mrl: String::new(),
                    current_title: String::new(),
                    length_ms: 0,
                    time_ms: 0,
                    position: 0.0,
                    has_vout: false,
                    show_remaining: false,
                    fsc_visible: false,
                    current_scale: 0.0,
                    current_aspect: String::new(),
                    current_crop: String::new(),
                    current_deinterlace: String::new(),
                    current_program_sid: None,
                    is_recording: false,
                    snap_seq: 0,
                    pending_resume_ms: 0,
                    pending_vlc_dialog_id: 0,
                    pending_vlc_dialog_kind: String::new(),
                    discovered_renderers: Vec::new(),
                    active_renderer_name: None,
                    logs: VecDeque::new(),
                    opened_menu: String::new(),
                    speed_popup_open: false,
                    fsc_hide_timer: Timer::default(),
                    fsc_pos_timer: Timer::default(),
                    popup_pos_timer: Timer::default(),
                    speed_pos_timer: Timer::default(),
                    resume_hide_timer: Timer::default(),
                    pending_popup: None,
                    pending_speed_popup: None,
                    pending_sub: args_c.sub.clone(),
                    auto_resized_for_mrl: String::new(),
                    event_count: 0,
                    error_count: 0,
                    ended: false,
                    had_media_activity: false,
                    last_displayed_sec: -1,
                    last_ui_pos: -1.0,
                    last_buf_pct: -1,
                    text_input_focused: false,
                    equalizer: None,
                }));

                UI_APP.with(|cell| {
                    *cell.borrow_mut() = Some((ui_w.clone(), Rc::clone(&st_rc)));
                });

                wire_ui_callbacks(&ui, &ui_w, &st_rc);
                {
                    let sr = Rc::clone(&st_rc);
                    let uw = ui_w.clone();
                    ui.window().on_close_requested(move || {
                        if let Ok(mut st) = sr.try_borrow_mut() {
                            if st.settings.close_to_tray && st._tray.is_some() {
                                if let Some(u) = uw.upgrade() {
                                    st.hide_menu(&u);
                                    st.hide_speed_popup(&u);
                                }
                                st.host.hide_parent();
                                return slint::CloseRequestResponse::KeepWindowShown;
                            }
                            if let Some(ref mp) = st.menu_popup {
                                let _ = mp.hide();
                            }
                            if let Some(ref sp) = st.speed_popup {
                                let _ = sp.hide();
                            }
                            if let Some(ref fsc) = st.fsc {
                                let _ = fsc.hide();
                            }
                            if let Some(ref d) = st.dialog {
                                let _ = d.hide();
                            }
                        }
                        let _ = slint::quit_event_loop();
                        slint::CloseRequestResponse::HideWindow
                    });
                }
                {
                    let mut st = st_rc.borrow_mut();
                    st.apply_i18n_and_theme(&ui);
                    st.update_video_layout(&ui);
                    for (i, p) in args_c.media.iter().enumerate() {
                        st.open_path(&ui, p, i > 0);
                    }
                    for (i, u) in args_c.urls.iter().enumerate() {
                        st.open_mrl(&ui, u, &[], i > 0 || !args_c.media.is_empty());
                    }
                    if let Some(ref dlg_name) = args_c.open_dialog_arg {
                        let title = match dlg_name.as_str() {
                            "open" => "Open Media",
                            "open_url" => "Open Location from Clipboard",
                            "goto_time" => "Go to Time",
                            "bookmarks" => "Bookmarks",
                            "effects" => "Effects and Filters",
                            "mediainfo" => "Media Information",
                            "messages" => "Messages & Modules",
                            "convert" => "Convert / Save",
                            "stream" => "Stream",
                            "profile_editor" => "Profile Editor",
                            "vlm" => "VLM Configuration",
                            "podcasts" => "Podcast Configuration",
                            "toolbar_editor" => "Toolbars Editor",
                            "program_sid" => "Program SID",
                            "prefs" => "Preferences",
                            "firstrun" => "Privacy Policy",
                            "help" => "About RustPlay",
                            other => other,
                        };
                        dialogs::open_dialog(&mut st, &ui_w, &st_rc, dlg_name, title);
                    } else if let Some(ref menu_name) = args_c.open_menu_arg {
                        let x = match menu_name.as_str() {
                            "media" => 4.0,
                            "playback" => 58.0,
                            "audio" => 126.0,
                            "video" => 178.0,
                            "subtitle" => 230.0,
                            "tools" => 294.0,
                            "view" => 346.0,
                            "help" => 394.0,
                            _ => 4.0,
                        };
                        st.show_menu(&ui, menu_name, x, 26.0, &st_rc, &ui_w);
                    } else if !st.settings.first_run_done && args_c.smoke_exit_ms.is_none() {
                        dialogs::open_dialog(&mut st, &ui_w, &st_rc, "firstrun", "Privacy Policy");
                    }
                }

                if args_c.start_fs {
                    let sr = Rc::clone(&st_rc);
                    let uw = ui_w.clone();
                    let keep_fsc = args_c.show_fsc;
                    fs_t.start(TimerMode::SingleShot, Duration::from_millis(800), move || {
                        if let Some(u) = uw.upgrade() {
                            let mut st = sr.borrow_mut();
                            if !st.host.is_fullscreen() {
                                st.toggle_fullscreen(&u, &uw, &sr);
                            }
                            if keep_fsc {
                                st.fsc_hide_timer.stop();
                                st.fsc_visible = true;
                                st.update_video_layout(&u);
                                st.schedule_fsc_reposition(&uw, &sr);
                            }
                        }
                    });
                }

                if let Some((ms, pos)) = args_c.seek_at {
                    let sr = Rc::clone(&st_rc);
                    seek_t.start(TimerMode::SingleShot, Duration::from_millis(ms), move || {
                        let st = sr.borrow();
                        st.player.set_position(pos);
                        println!("SEEK_ISSUED={pos:.2} NEW_TIME_MS={}", st.player.get_time_ms());
                    });
                }

                if let Some(exit_ms) = args_c.smoke_exit_ms {
                    let sr = Rc::clone(&st_rc);
                    let uw = ui_w.clone();
                    exit_t.start(TimerMode::SingleShot, Duration::from_millis(exit_ms), move || {
                        if let Some(u) = uw.upgrade() {
                            let mut st = sr.borrow_mut();
                            st.drain_all(&u, &uw, &sr);
                            println!(
                                "SMOKE_SUMMARY events={} errors={} ended={} playback_ended={} host_has_vout={} has_vout={} video_size={:?} scale={:.2} time_ms={} len_ms={} is_fs={} fsc_visible={} status={:?} logs={} modules={}",
                                st.event_count,
                                st.error_count,
                                st.ended,
                                u.get_playback_ended(),
                                st.has_vout,
                                st.player.has_vout(),
                                st.player.get_video_size(),
                                st.player.scale(),
                                st.player.get_time_ms(),
                                st.player.get_length_ms(),
                                st.host.is_fullscreen(),
                                st.fsc_visible,
                                u.get_status_text().as_str(),
                                st.logs.len(),
                                st.list_modules_rows().len(),
                            );
                        }
                        let _ = slint::quit_event_loop();
                    });
                }
            }
            Err(e) => {
                let n = attempts.get() + 1;
                attempts.set(n);
                if n >= 100 {
                    init_t.stop();
                    eprintln!("VideoHost::new failed after {n} attempts: {e}");
                    let _ = slint::quit_event_loop();
                }
            }
        }
    });

    ui.run()?;
    UI_APP.with(|cell| {
        if let Some((_, sr)) = cell.borrow_mut().take() {
            let mut st = sr.borrow_mut();
            st.save_resume_if_applicable();
            st.persist_all();
        }
    });
    Ok(())
}
