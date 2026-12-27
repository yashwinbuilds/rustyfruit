#![deny(unsafe_code)]
// Note: `#![forbid(unsafe_code)]` conflicts with `#[allow(unsafe_code)]` emitted by Slint's
// generated `ItemTreeVTable_static!` macro; zero `unsafe` code exists in our source files.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::time::{Duration, Instant};

use anyhow::Result;
use libvlc_safe::{HostEvent, Media, MediaPlayer, PlayerEvent, VideoHost, VlcInstance};
use slint::{ComponentHandle, Timer, TimerMode};

slint::include_modules!();

struct Args {
    media: Option<PathBuf>,
    sub: Option<PathBuf>,
    start_fs: bool,
    smoke_exit_ms: Option<u64>,
    seek_at_ms: Option<(u64, f32)>,
}

fn parse_args() -> Args {
    let mut args = Args {
        media: None,
        sub: None,
        start_fs: false,
        smoke_exit_ms: None,
        seek_at_ms: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--media" => args.media = it.next().map(PathBuf::from),
            "--sub" => args.sub = it.next().map(PathBuf::from),
            "--fullscreen" => args.start_fs = true,
            "--smoke-exit-ms" => {
                args.smoke_exit_ms = it.next().and_then(|s| s.parse::<u64>().ok());
            }
            "--seek-at" => {
                if let Some(spec) = it.next()
                    && let Some((ms, pos)) = spec.split_once(':')
                    && let (Ok(ms), Ok(pos)) = (ms.parse::<u64>(), pos.parse::<f32>())
                {
                    args.seek_at_ms = Some((ms, pos));
                }
            }
            _ => {}
        }
    }
    args
}

fn format_ms(ms: i64) -> String {
    let total_secs = (ms.max(0)) / 1000;
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

fn path_to_file_uri(path: &std::path::Path) -> String {
    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let s = abs.to_string_lossy().replace('\\', "/");
    let trimmed = s.strip_prefix("//?/").unwrap_or(&s);
    format!("file:///{}", trimmed.replace(' ', "%20"))
}

struct AppState {
    // Drop order matters: release player (stops + clears HWND) before destroying VideoHost HWND,
    // and destroy VideoHost before releasing VlcInstance.
    player: MediaPlayer,
    host: VideoHost,
    instance: VlcInstance,
    fsc: FullscreenController,
    length_ms: i64,
    time_ms: i64,
    has_vout: bool,
    fsc_visible: bool,
    last_mouse_move: Instant,
    event_count: u64,
    error_count: u64,
    ended: bool,
    pending_sub: Option<PathBuf>,
}

fn update_video_layout(ui: &ProtoWindow, state: &AppState) {
    let fs = state.host.is_fullscreen();
    let (cw, ch) = state.host.parent_client_size();
    let scale = state.host.dpi_scale();
    let header_px = if fs { 0 } else { (32.0 * scale).round() as i32 };
    let footer_px = if fs { 0 } else { (72.0 * scale).round() as i32 };
    let video_h = (ch - header_px - footer_px).max(1);
    let show_video = state.has_vout || fs;
    state.host.set_bounds(0, header_px, cw, video_h, show_video);

    if fs {
        let fsc_w = (680.0 * scale).round() as i32;
        let fsc_h = (74.0 * scale).round() as i32;
        let margin = (24.0 * scale).round() as i32;
        if let Err(e) = state.host.position_overlay(
            &state.fsc.window().window_handle(),
            fsc_w,
            fsc_h,
            margin,
            false,
            state.fsc_visible,
        ) {
            eprintln!("position_overlay(fs) failed: {e}");
        }
    } else if let Err(e) = state.host.position_overlay(
        &state.fsc.window().window_handle(),
        680,
        74,
        24,
        false,
        false,
    ) {
        // FSC HWND is only created after first `fsc.show()`, ignore until fullscreen is entered.
        let _ = e;
    }
    let _ = ui;
}

fn open_media(ui: &ProtoWindow, state: &mut AppState, path: &std::path::Path) {
    match Media::from_path(&state.instance, path) {
        Ok(media) => {
            state.player.set_media(&media);
            state.player.set_video_host(&state.host);
            if let Err(e) = state.player.play() {
                ui.set_status_text(format!("Play failed: {e}").into());
                return;
            }
            if let Some(sub) = state.pending_sub.take() {
                let uri = path_to_file_uri(&sub);
                if let Err(e) = state.player.add_subtitle_slave(&uri, true) {
                    eprintln!("subtitle attach failed: {e}");
                }
            }
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.to_string_lossy().into_owned());
            ui.set_status_text(format!("Opening: {name}").into());
            update_video_layout(ui, state);
        }
        Err(e) => {
            ui.set_status_text(format!("Open failed: {e}").into());
        }
    }
}

fn toggle_fullscreen(ui: &ProtoWindow, state: &mut AppState) {
    let want = !state.host.is_fullscreen();
    if let Err(e) = state.host.set_fullscreen(want) {
        eprintln!("fullscreen failed: {e}");
        return;
    }
    ui.set_is_fullscreen(want);
    state.fsc_visible = want;
    state.last_mouse_move = Instant::now();
    if want {
        // Realize FSC window once so it owns a native HWND before positioning.
        let _ = state.fsc.show();
    }
    update_video_layout(ui, state);
    println!("FULLSCREEN_TOGGLED is_fs={want} fsc_visible={}", state.fsc_visible);
}

fn wire_runtime(
    ui: &ProtoWindow,
    host: VideoHost,
    host_rx: crossbeam_channel::Receiver<HostEvent>,
    mut player: MediaPlayer,
    instance: VlcInstance,
    fsc: FullscreenController,
    args: &Args,
    ui_timer: &Timer,
    fs_timer: &Timer,
    seek_timer: &Timer,
    exit_timer: &Timer,
) -> Result<()> {
    let ui_weak = ui.as_weak();
    let vlc_rx = player.attach_events(256, {
        let ui_weak = ui_weak.clone();
        move || {
            let ui_weak = ui_weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                let _ = ui_weak.upgrade();
            });
        }
    })?;

    println!("DPI_SCALE={:.2}", host.dpi_scale());

    let state = Rc::new(RefCell::new(AppState {
        player,
        host,
        instance,
        fsc,
        length_ms: 0,
        time_ms: 0,
        has_vout: false,
        fsc_visible: false,
        last_mouse_move: Instant::now(),
        event_count: 0,
        error_count: 0,
        ended: false,
        pending_sub: args.sub.clone(),
    }));

    // Keep track of whether drain callback is scheduled (avoid spamming invoke_from_event_loop)
    let drain_queued = Arc::new(AtomicBool::new(false));
    let raw_events_seen = Arc::new(AtomicU64::new(0));

    let ui_weak_drain = ui.as_weak();
    let state_drain = Rc::clone(&state);
    let drain_fn = {
        let ui_weak = ui_weak_drain.clone();
        let state = Rc::clone(&state_drain);
        let vlc_rx = vlc_rx.clone();
        let host_rx = host_rx.clone();
        Rc::new(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let mut st = state.borrow_mut();

            while let Ok(ev) = vlc_rx.try_recv() {
                st.event_count += 1;
                match ev {
                    PlayerEvent::Opening => {
                        ui.set_status_text("Opening...".into());
                        st.ended = false;
                    }
                    PlayerEvent::Buffering(pct) => {
                        if pct < 99.9 {
                            ui.set_status_text(format!("Buffering {pct:.0}%").into());
                        }
                    }
                    PlayerEvent::Playing => {
                        ui.set_is_playing(true);
                        st.fsc.set_is_playing(true);
                        ui.set_status_text("Playing".into());
                    }
                    PlayerEvent::Paused => {
                        ui.set_is_playing(false);
                        st.fsc.set_is_playing(false);
                        ui.set_status_text("Paused".into());
                    }
                    PlayerEvent::Stopped => {
                        ui.set_is_playing(false);
                        st.fsc.set_is_playing(false);
                        ui.set_position(0.0);
                        st.fsc.set_position(0.0);
                        st.time_ms = 0;
                        st.has_vout = false;
                        ui.set_has_video(false);
                        ui.set_time_text("00:00 / 00:00".into());
                        st.fsc.set_time_text("00:00 / 00:00".into());
                        ui.set_status_text("Stopped".into());
                        update_video_layout(&ui, &st);
                    }
                    PlayerEvent::EndReached => {
                        st.ended = true;
                        ui.set_is_playing(false);
                        st.fsc.set_is_playing(false);
                        ui.set_status_text("Ended".into());
                    }
                    PlayerEvent::EncounteredError => {
                        st.error_count += 1;
                        ui.set_is_playing(false);
                        st.fsc.set_is_playing(false);
                        ui.set_status_text("Playback error (corrupt or unsupported media)".into());
                    }
                    PlayerEvent::TimeChanged(ms) => {
                        st.time_ms = ms;
                        let txt = format!("{} / {}", format_ms(ms), format_ms(st.length_ms));
                        ui.set_time_text(txt.clone().into());
                        st.fsc.set_time_text(txt.into());
                    }
                    PlayerEvent::PositionChanged(pos) => {
                        ui.set_position(pos);
                        st.fsc.set_position(pos);
                    }
                    PlayerEvent::LengthChanged(len) => {
                        st.length_ms = len;
                        let txt = format!("{} / {}", format_ms(st.time_ms), format_ms(len));
                        ui.set_time_text(txt.clone().into());
                        st.fsc.set_time_text(txt.into());
                    }
                    PlayerEvent::SeekableChanged(ok) => {
                        ui.set_is_seekable(ok);
                        st.fsc.set_is_seekable(ok);
                    }
                    PlayerEvent::VoutChanged(count) => {
                        st.has_vout = count > 0;
                        ui.set_has_video(st.has_vout);
                        update_video_layout(&ui, &st);
                    }
                    PlayerEvent::VolumeChanged(v) => {
                        let pct = (v * 100.0).clamp(0.0, 125.0);
                        ui.set_volume(pct);
                        st.fsc.set_volume(pct);
                    }
                    PlayerEvent::Muted => {
                        ui.set_is_muted(true);
                        st.fsc.set_is_muted(true);
                    }
                    PlayerEvent::Unmuted => {
                        ui.set_is_muted(false);
                        st.fsc.set_is_muted(false);
                    }
                    PlayerEvent::PausableChanged(_)
                    | PlayerEvent::TitleChanged(_)
                    | PlayerEvent::ChapterChanged(_) => {}
                }
            }

            while let Ok(hev) = host_rx.try_recv() {
                match hev {
                    HostEvent::DoubleClick => toggle_fullscreen(&ui, &mut st),
                    HostEvent::MouseMove { .. } => {
                        if st.host.is_fullscreen() {
                            st.last_mouse_move = Instant::now();
                            if !st.fsc_visible {
                                st.fsc_visible = true;
                                update_video_layout(&ui, &st);
                            }
                        }
                    }
                    HostEvent::KeyDown { vk } => match vk {
                        0x20 => st.player.pause(),
                        0x46 => toggle_fullscreen(&ui, &mut st),
                        0x1B => {
                            if st.host.is_fullscreen() {
                                toggle_fullscreen(&ui, &mut st);
                            }
                        }
                        0x4D => st.player.toggle_mute(),
                        _ => {}
                    },
                    HostEvent::MouseWheel { delta } => {
                        let cur = st.player.get_volume();
                        let step = if delta > 0 { 5 } else { -5 };
                        let _ = st.player.set_volume((cur + step).clamp(0, 125));
                    }
                    HostEvent::Click | HostEvent::RightClick { .. } => {}
                }
            }
        })
    };

    // Light event-drain + FSC auto-hide timer (prototype only; Stage 3 replaces with pure wake-up + oneshot hide timer).
    let drain_for_timer = Rc::clone(&drain_fn);
    let state_for_timer = Rc::clone(&state);
    let ui_weak_timer = ui.as_weak();
    let _ = raw_events_seen;
    let _ = drain_queued;
    ui_timer.start(TimerMode::Repeated, Duration::from_millis(50), move || {
        drain_for_timer();
        if let Some(ui) = ui_weak_timer.upgrade() {
            let mut st = state_for_timer.borrow_mut();
            if st.host.is_fullscreen()
                && st.fsc_visible
                && st.last_mouse_move.elapsed() >= Duration::from_millis(1000)
            {
                st.fsc_visible = false;
                update_video_layout(&ui, &st);
            }
        }
    });

    // Wire main window callbacks
    {
        let st_rc = Rc::clone(&state);
        let ui_w = ui.as_weak();
        ui.on_open_clicked(move || {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter("Media", &["mp4", "mkv", "avi", "mov", "webm", "mp3", "flac", "wav"])
                .add_filter("All", &["*"])
                .pick_file()
                && let Some(ui) = ui_w.upgrade()
            {
                let mut st = st_rc.borrow_mut();
                open_media(&ui, &mut st, &path);
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        ui.on_play_pause_clicked(move || st_rc.borrow().player.pause());
    }
    {
        let st_rc = Rc::clone(&state);
        ui.on_stop_clicked(move || st_rc.borrow().player.stop());
    }
    {
        let st_rc = Rc::clone(&state);
        ui.on_seek_changed(move |pos| st_rc.borrow().player.set_position(pos));
    }
    {
        let st_rc = Rc::clone(&state);
        ui.on_volume_changed(move |vol| {
            let _ = st_rc.borrow().player.set_volume(vol.round() as i32);
        });
    }
    {
        let st_rc = Rc::clone(&state);
        ui.on_mute_clicked(move || st_rc.borrow().player.toggle_mute());
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_w = ui.as_weak();
        ui.on_fullscreen_clicked(move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut st = st_rc.borrow_mut();
                toggle_fullscreen(&ui, &mut st);
            }
        });
    }
    {
        let st_rc = Rc::clone(&state);
        let ui_w = ui.as_weak();
        ui.on_layout_changed(move || {
            // Win32 SetWindowPos inside toggle_fullscreen/update_video_layout dispatches WM_SIZE
            // synchronously; skip re-entrant layout notifications since the caller updates bounds afterward.
            if let (Some(ui), Ok(st)) = (ui_w.upgrade(), st_rc.try_borrow()) {
                update_video_layout(&ui, &st);
            }
        });
    }

    // Wire Fullscreen Controller callbacks
    {
        let fsc_handle = state.borrow().fsc.as_weak();
        if let Some(fsc) = fsc_handle.upgrade() {
            let st_rc = Rc::clone(&state);
            fsc.on_play_pause_clicked(move || st_rc.borrow().player.pause());
            let st_rc = Rc::clone(&state);
            fsc.on_stop_clicked(move || st_rc.borrow().player.stop());
            let st_rc = Rc::clone(&state);
            fsc.on_seek_changed(move |pos| st_rc.borrow().player.set_position(pos));
            let st_rc = Rc::clone(&state);
            fsc.on_volume_changed(move |vol| {
                let _ = st_rc.borrow().player.set_volume(vol.round() as i32);
            });
            let st_rc = Rc::clone(&state);
            fsc.on_mute_clicked(move || st_rc.borrow().player.toggle_mute());
            let st_rc = Rc::clone(&state);
            let ui_w = ui.as_weak();
            fsc.on_exit_fullscreen_clicked(move || {
                if let Some(ui) = ui_w.upgrade() {
                    let mut st = st_rc.borrow_mut();
                    toggle_fullscreen(&ui, &mut st);
                }
            });
        }
    }

    update_video_layout(ui, &state.borrow());

    if let Some(ref media_path) = args.media {
        open_media(ui, &mut state.borrow_mut(), media_path);
    }

    if args.start_fs {
        let st_rc = Rc::clone(&state);
        let ui_w = ui.as_weak();
        fs_timer.start(TimerMode::SingleShot, Duration::from_millis(800), move || {
            if let Some(ui) = ui_w.upgrade() {
                let mut st = st_rc.borrow_mut();
                if !st.host.is_fullscreen() {
                    toggle_fullscreen(&ui, &mut st);
                }
            }
        });
    }

    if let Some((ms, pos)) = args.seek_at_ms {
        let st_rc = Rc::clone(&state);
        seek_timer.start(TimerMode::SingleShot, Duration::from_millis(ms), move || {
            let st = st_rc.borrow();
            st.player.set_position(pos);
            println!("SEEK_ISSUED={pos:.2} NEW_TIME_MS={}", st.player.get_time_ms());
        });
    }

    if let Some(exit_ms) = args.smoke_exit_ms {
        let st_rc = Rc::clone(&state);
        exit_timer.start(TimerMode::SingleShot, Duration::from_millis(exit_ms), move || {
            let st = st_rc.borrow();
            println!(
                "SMOKE_SUMMARY events={} errors={} ended={} has_vout={} video_size={:?} time_ms={} len_ms={} is_fs={} fsc_visible={}",
                st.event_count,
                st.error_count,
                st.ended,
                st.player.has_vout(),
                st.player.get_video_size(),
                st.player.get_time_ms(),
                st.player.get_length_ms(),
                st.host.is_fullscreen(),
                st.fsc_visible
            );
            let _ = slint::quit_event_loop();
        });
    }
    Ok(())
}

fn main() -> Result<()> {
    let start_instant = Instant::now();
    let args = Rc::new(parse_args());

    let instance = VlcInstance::new(&["--no-video-title-show", "--quiet"])?;
    let player = MediaPlayer::new(&instance)?;

    let ui = ProtoWindow::new()?;
    let fsc = FullscreenController::new()?;
    ui.show()?;
    println!(
        "STARTUP_MS={} LIBVLC_VERSION={}",
        start_instant.elapsed().as_millis(),
        VlcInstance::version()
    );

    // winit 0.30 creates the native HWND only after `ui.run()` processes `resumed()`.
    // Poll briefly via a Timer until `window_handle()` is available, then stop it.
    let init_timer = Rc::new(Timer::default());
    let ui_timer = Rc::new(Timer::default());
    let fs_timer = Rc::new(Timer::default());
    let seek_timer = Rc::new(Timer::default());
    let exit_timer = Rc::new(Timer::default());

    let pending = Rc::new(RefCell::new(Some((instance, player, fsc))));
    let attempts = Rc::new(std::cell::Cell::new(0u32));
    let ui_w = ui.as_weak();
    let init_timer_c = Rc::clone(&init_timer);
    let ui_timer_c = Rc::clone(&ui_timer);
    let fs_timer_c = Rc::clone(&fs_timer);
    let seek_timer_c = Rc::clone(&seek_timer);
    let exit_timer_c = Rc::clone(&exit_timer);
    let args_c = Rc::clone(&args);

    init_timer.start(TimerMode::Repeated, Duration::from_millis(5), move || {
        let Some(ui) = ui_w.upgrade() else {
            init_timer_c.stop();
            return;
        };
        let ui_weak_host = ui.as_weak();
        match VideoHost::new(&ui.window().window_handle(), move || {
            let ui_weak = ui_weak_host.clone();
            let _ = slint::invoke_from_event_loop(move || {
                let _ = ui_weak.upgrade();
            });
        }) {
            Ok((host, host_rx)) => {
                init_timer_c.stop();
                println!("HWND_READY_MS={}", start_instant.elapsed().as_millis());
                if let Some((instance, player, fsc)) = pending.borrow_mut().take()
                    && let Err(e) = wire_runtime(
                        &ui,
                        host,
                        host_rx,
                        player,
                        instance,
                        fsc,
                        &args_c,
                        &ui_timer_c,
                        &fs_timer_c,
                        &seek_timer_c,
                        &exit_timer_c,
                    )
                {
                    eprintln!("wire_runtime failed: {e}");
                    let _ = slint::quit_event_loop();
                }
            }
            Err(e) => {
                let n = attempts.get() + 1;
                attempts.set(n);
                if n >= 100 {
                    init_timer_c.stop();
                    eprintln!("VideoHost::new failed after {n} attempts: {e}");
                    let _ = slint::quit_event_loop();
                }
            }
        }
    });

    ui.run()?;
    Ok(())
}
