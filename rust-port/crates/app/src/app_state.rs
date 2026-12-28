use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use crossbeam_channel::Receiver;
use libvlc_safe::{
    AdjustOption, DialogEvent, Equalizer, HostEvent, IpcServer, LogEntry, LogLevel, LogoOption,
    MarqueeOption, Media, MediaDiscoverer, MediaPlayer, MetaKey, NavigateMode, PlayerEvent,
    RendererDiscoverer, RendererEvent, RendererItem, TaskbarThumbs, TrayIcon, VideoHost,
    VlcInstance, add_to_recent_docs, clipboard_get_text, clipboard_set_text, list_optical_drives,
    media_library_items, renderer_item_from_held_ptr,
};
use rustplay_core::format::{
    build_snapshot_filename, clamp_jump, format_time_label, format_time_ms, format_window_title,
    path_to_file_uri, step_rate, step_volume,
};
use rustplay_core::hotkeys::{find_action_for_key, vk_to_key_name};
use rustplay_core::i18n::strings;
use rustplay_core::mrl::{is_playlist_ext, is_subtitle_ext};
use rustplay_core::playback::{
    AbLoop, AbLoopStep, Bookmark, ContinuePlaybackMode, SyncBookmarks, should_save_resume_position,
};
use rustplay_core::playlist::{Playlist, PlaylistItem, RepeatMode, parse_m3u, scan_folder};
use rustplay_core::settings::{
    AppSettings, ThemeMode, build_libvlc_args, build_media_fx_options,
};
use rustplay_core::sout::{build_record_sout, builtin_profiles};
use rustplay_storage::{AppStore, UserData};
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};

use crate::menus::build_menu_entries;
use crate::{
    DialogWindow, FullscreenController, MainWindow, MenuEntry, MenuPopup, PlaylistRow, SpeedPopup,
};

pub const LOG_CAP: usize = 500;

pub struct AppState {
    // Drop order strictly enforced: player -> discoverers -> host -> tray/thumbs/ipc -> instance.
    pub player: MediaPlayer,
    pub renderer_discoverers: Vec<RendererDiscoverer>,
    pub media_discoverer: Option<MediaDiscoverer>,
    pub host: VideoHost,
    pub _tray: Option<TrayIcon>,
    pub thumbs: Option<TaskbarThumbs>,
    pub _ipc: Option<IpcServer>,
    pub instance: VlcInstance,

    // Lazy child Slint windows (0 RAM until opened!)
    pub fsc: Option<FullscreenController>,
    pub menu_popup: Option<MenuPopup>,
    pub speed_popup: Option<SpeedPopup>,
    pub dialog: Option<DialogWindow>,

    // Event receivers
    pub vlc_rx: Receiver<PlayerEvent>,
    pub host_rx: Receiver<HostEvent>,
    pub log_rx: Receiver<LogEntry>,
    pub dialog_rx: Receiver<DialogEvent>,
    pub ipc_rx: Receiver<String>,
    pub renderer_rx: Option<Receiver<RendererEvent>>,
    pub wake_cb: Arc<dyn Fn() + Send + Sync>,

    // Domain state
    pub store: AppStore,
    pub settings: AppSettings,
    pub userdata: UserData,
    pub playlist: Playlist,
    pub ab_loop: AbLoop,
    pub sync_bm: SyncBookmarks,
    pub active_mrl: String,
    pub current_title: String,
    pub length_ms: i64,
    pub time_ms: i64,
    pub position: f32,
    pub has_vout: bool,
    pub show_remaining: bool,
    pub fsc_visible: bool,
    pub current_scale: f32,
    pub current_aspect: String,
    pub current_crop: String,
    pub current_deinterlace: String,
    pub current_program_sid: Option<u32>,
    pub is_recording: bool,
    pub snap_seq: u32,
    pub pending_resume_ms: i64,
    pub pending_vlc_dialog_id: usize,
    pub pending_vlc_dialog_kind: String,
    pub discovered_renderers: Vec<(String, RendererItem)>,
    pub active_renderer_name: Option<String>,
    pub logs: VecDeque<LogEntry>,
    pub opened_menu: String,
    pub speed_popup_open: bool,
    pub fsc_hide_timer: Timer,
    pub fsc_pos_timer: Timer,
    pub popup_pos_timer: Timer,
    pub speed_pos_timer: Timer,
    pub resume_hide_timer: Timer,
    pub pending_popup: Option<(f32, f32, f32, f32)>,
    pub pending_speed_popup: Option<(f32, f32, f32, f32)>,
    pub pending_sub: Option<PathBuf>,
    pub auto_resized_for_mrl: String,
    pub event_count: u64,
    pub error_count: u64,
    pub ended: bool,
    pub had_media_activity: bool,
    pub last_displayed_sec: i64,
    pub last_ui_pos: f32,
    pub last_buf_pct: i32,
    pub text_input_focused: bool,
    pub equalizer: Option<Equalizer>,
}

impl AppState {
    pub fn apply_i18n_and_theme(&self, ui: &MainWindow) {
        let dark = matches!(self.settings.theme, ThemeMode::Dark);
        ui.invoke_sync_palette(dark);
        self.host.set_titlebar_dark(dark);
        let s = strings(self.settings.language);
        ui.set_lbl_media(s.menu_media.into());
        ui.set_lbl_playback(s.menu_playback.into());
        ui.set_lbl_audio(s.menu_audio.into());
        ui.set_lbl_video(s.menu_video.into());
        ui.set_lbl_subtitle(s.menu_subtitle.into());
        ui.set_lbl_tools(s.menu_tools.into());
        ui.set_lbl_view(s.menu_view.into());
        ui.set_lbl_help(s.menu_help.into());
        ui.set_max_volume(self.settings.max_volume as f32);
        ui.set_minimal_view(self.settings.window.minimal_view);
        ui.set_status_bar_visible(self.settings.window.status_bar_visible);
        ui.set_adv_controls_visible(self.settings.window.adv_controls_visible);
        ui.set_playlist_visible(self.settings.window.playlist_visible);
        if let Some(ref fsc) = self.fsc {
            fsc.invoke_sync_palette(dark);
            fsc.set_max_volume(self.settings.max_volume as f32);
            fsc.set_full_width(self.settings.window.fsc_full_width);
        }
        if let Some(ref dlg) = self.dialog {
            dlg.invoke_sync_palette(dark);
            VideoHost::set_window_titlebar_dark(&dlg.window().window_handle(), dark);
        }
        if let Some(ref mp) = self.menu_popup {
            mp.invoke_sync_palette(dark);
        }
        if let Some(ref sp) = self.speed_popup {
            sp.invoke_sync_palette(dark);
        }
        self.host.set_always_on_top(self.settings.window.always_on_top);
    }

    pub fn update_video_layout(&self, ui: &MainWindow) {
        let fs = self.host.is_fullscreen();
        let (cw, ch) = self.host.parent_client_size();
        // Use Slint's effective window scale factor (respects SLINT_SCALE_FACTOR as well as OS DPI).
        let scale = ui.window().scale_factor().max(0.5);
        let min_v = self.settings.window.minimal_view;
        let top_logical = if fs || min_v {
            0.0
        } else {
            26.0 + if ui.get_resume_banner_visible() { 32.0 } else { 0.0 }
        };
        let bot_logical = if fs || min_v {
            0.0
        } else {
            74.0 + if self.settings.window.adv_controls_visible { 34.0 } else { 0.0 }
                + if self.settings.window.status_bar_visible { 22.0 } else { 0.0 }
        };
        let right_logical = if !fs && !min_v && self.settings.window.playlist_visible {
            288.0
        } else {
            0.0
        };
        let x = 0;
        let y = (top_logical * scale).round() as i32;
        let w = (cw - (right_logical * scale).round() as i32).max(1);
        let h = (ch - y - (bot_logical * scale).round() as i32).max(1);
        let show = self.has_vout && !self.host.is_wallpaper();
        self.host.set_bounds(x, y, w, h, show);

        if let Some(ref fsc) = self.fsc {
            let fsc_w = (680.0 * scale).round() as i32;
            let fsc_h = (70.0 * scale).round() as i32;
            let margin = (24.0 * scale).round() as i32;
            let visible = fs && self.fsc_visible && self.settings.show_fsc;
            let _ = self.host.position_overlay(
                &fsc.window().window_handle(),
                fsc_w,
                fsc_h,
                margin,
                self.settings.window.fsc_full_width,
                visible,
            );
        }
    }

    pub fn persist_all(&self) {
        let _ = self.store.save_settings(&self.settings);
        let _ = self.store.save_userdata(&self.userdata);
    }

    pub fn save_resume_if_applicable(&mut self) {
        if !self.active_mrl.is_empty()
            && should_save_resume_position(self.position, self.length_ms)
        {
            self.userdata
                .recents
                .set_resume_ms(&self.active_mrl, self.time_ms);
        }
    }

    pub fn update_window_title(&self, ui: &MainWindow) {
        let fallback = self
            .playlist
            .current()
            .map(|i| i.display_title())
            .filter(|s| !s.is_empty());
        let title = format_window_title(
            &self.settings.input_title_format,
            if self.current_title.is_empty() { None } else { Some(&self.current_title) },
            self.playlist.current().map(|i| i.artist.as_str()),
            self.playlist.current().map(|i| i.album.as_str()),
            fallback,
        );
        ui.set_window_title(title.clone().into());
        self.host.set_window_title(&title);
    }

    pub fn refresh_playlist_ui(&self, ui: &MainWindow) {
        let filter = ui.get_pl_search().to_string();
        let rows: Vec<PlaylistRow> = self
            .playlist
            .filtered_indices(&filter)
            .into_iter()
            .map(|idx| {
                let it = &self.playlist.items[idx];
                PlaylistRow {
                    index: idx as i32,
                    title: it.display_title().into(),
                    artist: it.artist.clone().into(),
                    duration: if it.duration_ms > 0 {
                        format_time_ms(it.duration_ms).into()
                    } else {
                        "".into()
                    },
                    is_current: self.playlist.current_index == Some(idx),
                }
            })
            .collect();
        ui.set_pl_rows(ModelRc::new(VecModel::from(rows)));
        if let Some(ref th) = self.thumbs {
            th.update(self.playlist.items.len() > 1, self.player.is_playing());
        }
    }

    pub fn refresh_chapters(&self, ui: &MainWindow) {
        if self.length_ms <= 0 {
            ui.set_chapter_positions(ModelRc::default());
            if let Some(ref fsc) = self.fsc {
                fsc.set_chapter_positions(ModelRc::default());
            }
            return;
        }
        let t = self.player.title().max(0);
        let pts: Vec<f32> = self
            .player
            .full_chapters(t)
            .into_iter()
            .map(|c| (c.time_offset_ms as f32 / self.length_ms as f32).clamp(0.0, 1.0))
            .collect();
        ui.set_chapter_positions(ModelRc::new(VecModel::from(pts.clone())));
        if let Some(ref fsc) = self.fsc {
            fsc.set_chapter_positions(ModelRc::new(VecModel::from(pts)));
        }
    }

    pub fn open_path(&mut self, ui: &MainWindow, path: &Path, enqueue: bool) {
        if path.is_dir() {
            let rec = self.settings.recursive_mode == "expand";
            let items = scan_folder(path, rec, &self.settings.ignore_filetypes, false);
            if items.is_empty() {
                ui.set_status_text("No playable media files found in folder".into());
                return;
            }
            if !enqueue {
                self.playlist.clear();
            }
            let start = self.playlist.items.len();
            for it in items {
                self.playlist.add(it);
            }
            self.refresh_playlist_ui(ui);
            if !enqueue {
                self.play_index(ui, start, &[], 0);
            }
            return;
        }
        if is_subtitle_ext(path) {
            let uri = path_to_file_uri(path);
            if let Err(e) = self.player.add_subtitle_slave(&uri, true) {
                ui.set_status_text(format!("Subtitle load failed: {e}").into());
            } else {
                ui.set_status_text(format!("Added subtitle: {}", path.file_name().unwrap_or_default().to_string_lossy()).into());
            }
            return;
        }
        if is_playlist_ext(path)
            && let Ok(text) = std::fs::read_to_string(path)
        {
            let entries = parse_m3u(&text, path.parent());
            if !entries.is_empty() {
                let start_idx = self.playlist.items.len();
                for it in entries {
                    self.playlist.add(it);
                }
                self.refresh_playlist_ui(ui);
                if !enqueue {
                    self.play_index(ui, start_idx, &[], 0);
                }
                return;
            }
        }
        let uri = path_to_file_uri(path);
        let title = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let Some(dir) = path.parent() {
            self.settings.window.last_dir = dir.to_string_lossy().into_owned();
        }
        add_to_recent_docs(path);
        let item = PlaylistItem {
            mrl: uri,
            title,
            ..PlaylistItem::default()
        };
        if enqueue {
            self.playlist.add(item);
            self.refresh_playlist_ui(ui);
        } else {
            let idx = self.playlist.replace_single(item);
            self.refresh_playlist_ui(ui);
            self.play_index(ui, idx, &[], 0);
        }
    }

    pub fn open_mrl(&mut self, ui: &MainWindow, mrl: &str, extra_opts: &[String], enqueue: bool) {
        let title = mrl.rsplit(['/', '\\']).next().unwrap_or(mrl).to_owned();
        let item = PlaylistItem {
            mrl: mrl.to_owned(),
            title,
            options: extra_opts.to_vec(),
            ..PlaylistItem::default()
        };
        if enqueue {
            self.playlist.add(item);
            self.refresh_playlist_ui(ui);
        } else {
            let idx = self.playlist.replace_single(item);
            self.refresh_playlist_ui(ui);
            self.play_index(ui, idx, extra_opts, 0);
        }
    }

    pub fn play_index(&mut self, ui: &MainWindow, idx: usize, extra_opts: &[String], start_ms: i64) {
        let Some(item) = self.playlist.items.get(idx).cloned() else {
            return;
        };
        self.save_resume_if_applicable();
        self.playlist.current_index = Some(idx);
        self.active_mrl = item.mrl.clone();
        self.current_title = item.title.clone();
        self.auto_resized_for_mrl.clear();
        self.ab_loop.clear();
        ui.set_ab_label(self.ab_loop.label().into());
        self.ended = false;
        self.had_media_activity = false;
        self.last_displayed_sec = -1;
        self.last_ui_pos = -1.0;
        self.last_buf_pct = -1;
        ui.set_playback_ended(false);
        ui.set_playback_error(false);
        ui.set_error_detail("".into());
        ui.set_ended_title("".into());
        if let Some(ref fsc) = self.fsc {
            fsc.set_playback_ended(false);
        }

        let media_res = if let Some(path_str) = item.mrl.strip_prefix("file:///")
            && let Ok(url) = url::Url::parse(&item.mrl)
            && let Ok(local) = url.to_file_path()
        {
            let _ = path_str;
            Media::from_path(&self.instance, &local)
        } else {
            Media::from_location(&self.instance, &item.mrl)
        };
        let Ok(media) = media_res else {
            ui.set_status_text(format!("Failed to open {}", item.mrl).into());
            return;
        };

        for opt in build_media_fx_options(&self.settings, self.current_program_sid) {
            let _ = media.add_option(&opt);
        }
        for opt in &item.options {
            let _ = media.add_option(opt);
        }
        for opt in extra_opts {
            let _ = media.add_option(opt);
        }
        if start_ms > 500 {
            let _ = media.add_option(&format!(":start-time={:.3}", start_ms as f64 / 1000.0));
        }

        // Load cover art if available (F-002)
        ui.set_has_cover(false);
        if let Some(art_url) = media.meta(MetaKey::ArtworkUrl)
            && let Ok(u) = url::Url::parse(&art_url)
            && let Ok(p) = u.to_file_path()
            && let Ok(img) = image::open(&p)
        {
            let rgba = img.to_rgba8();
            let (w, h) = rgba.dimensions();
            let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
                rgba.as_raw(),
                w,
                h,
            );
            ui.set_cover_art(slint::Image::from_rgba8(buf));
            ui.set_has_cover(true);
        }

        self.player.set_media(&media);
        self.player.set_video_host(&self.host);
        if self.current_scale > 0.001 {
            self.player.set_scale(self.current_scale);
        }
        if let Err(e) = self.player.play() {
            ui.set_status_text(format!("Play failed: {e}").into());
            return;
        }
        if let Some(eq) = self.equalizer.as_ref() {
            self.player.set_equalizer(Some(eq));
        }
        if let Some(sub) = self.pending_sub.take() {
            let uri = path_to_file_uri(&sub);
            if let Err(e) = self.player.add_subtitle_slave(&uri, true) {
                ui.set_status_text(format!("Subtitle attach failed: {e}").into());
            }
        }
        if self.settings.recent_enabled {
            let saved_resume = self.userdata.recents.resume_ms(&self.active_mrl);
            self.userdata
                .recents
                .add(&self.active_mrl, &self.settings.recent_filter_regex);
            if saved_resume > 0 && start_ms == 0 {
                match self.settings.continue_mode {
                    ContinuePlaybackMode::Always => {
                        self.player.set_time_ms(saved_resume);
                    }
                    ContinuePlaybackMode::Ask => {
                        self.pending_resume_ms = saved_resume;
                        ui.set_resume_banner_text(
                            format!("Continue playback from {}?", format_time_ms(saved_resume)).into(),
                        );
                        ui.set_resume_banner_visible(true);
                        let ui_w = ui.as_weak();
                        self.resume_hide_timer.start(
                            TimerMode::SingleShot,
                            Duration::from_secs(6),
                            move || {
                                if let Some(u) = ui_w.upgrade() {
                                    u.set_resume_banner_visible(false);
                                }
                            },
                        );
                    }
                    ContinuePlaybackMode::Never => {}
                }
            }
        }
        if self.settings.video_fx.adjust_enabled {
            self.apply_video_adjust();
        }
        if self.settings.video_fx.marquee_enabled {
            self.apply_marquee_and_logo();
        }
        if self.settings.remember_volume {
            let _ = self.player.set_volume(self.settings.default_volume);
        }
        self.refresh_playlist_ui(ui);
        self.update_window_title(ui);
        ui.set_status_text(format!("Opening: {}", item.display_title()).into());
        self.update_video_layout(ui);
    }

    pub fn reload_current_with_fx(&mut self, ui: &MainWindow, extra_opts: &[String]) {
        if let Some(idx) = self.playlist.current_index {
            let cur_ms = self.player.get_time_ms().max(0);
            self.play_index(ui, idx, extra_opts, cur_ms);
        }
    }

    pub fn apply_video_adjust(&self) {
        let fx = &self.settings.video_fx;
        self.player.set_adjust_int(AdjustOption::Enable, i32::from(fx.adjust_enabled));
        if fx.adjust_enabled {
            self.player.set_adjust_float(AdjustOption::Contrast, fx.contrast);
            self.player.set_adjust_float(AdjustOption::Brightness, fx.brightness);
            self.player.set_adjust_int(AdjustOption::Hue, fx.hue);
            self.player.set_adjust_float(AdjustOption::Saturation, fx.saturation);
            self.player.set_adjust_float(AdjustOption::Gamma, fx.gamma);
        }
    }

    pub fn apply_marquee_and_logo(&self) {
        let fx = &self.settings.video_fx;
        self.player.set_marquee_int(MarqueeOption::Enable, i32::from(fx.marquee_enabled));
        if fx.marquee_enabled {
            let _ = self.player.set_marquee_string(MarqueeOption::Text, &fx.marquee_text);
            self.player.set_marquee_int(MarqueeOption::Position, fx.marquee_position);
            self.player.set_marquee_int(MarqueeOption::Opacity, fx.marquee_opacity);
        }
        self.player.set_logo_int(LogoOption::Enable, i32::from(fx.logo_enabled && !fx.logo_file.is_empty()));
        if fx.logo_enabled && !fx.logo_file.is_empty() {
            let _ = self.player.set_logo_string(LogoOption::File, &fx.logo_file);
            self.player.set_logo_int(LogoOption::Position, fx.logo_position);
            self.player.set_logo_int(LogoOption::Opacity, fx.logo_opacity);
        }
    }

    pub fn take_snapshot(&mut self, ui: &MainWindow) {
        let dir = if !self.settings.snapshot_dir.trim().is_empty() {
            PathBuf::from(self.settings.snapshot_dir.trim())
        } else {
            self.store.config_dir().join("snapshots")
        };
        let _ = std::fs::create_dir_all(&dir);
        self.snap_seq += 1;
        let out = build_snapshot_filename(
            &dir,
            &self.settings.snapshot_prefix,
            &self.settings.snapshot_format,
            self.settings.snapshot_sequential,
            self.snap_seq,
        );
        match self.player.take_snapshot(&out, 0, 0) {
            Ok(()) => ui.set_status_text(format!("Snapshot saved: {}", out.display()).into()),
            Err(e) => ui.set_status_text(format!("Snapshot failed: {e}").into()),
        }
    }

    pub fn toggle_recording(&mut self, ui: &MainWindow) {
        if self.playlist.current_index.is_none() {
            ui.set_status_text("Nothing playing to record".into());
            return;
        }
        if self.is_recording {
            self.is_recording = false;
            ui.set_is_recording(false);
            self.reload_current_with_fx(ui, &[]);
            ui.set_status_text("Recording stopped".into());
        } else {
            let dir = if !self.settings.record_dir.trim().is_empty() {
                PathBuf::from(self.settings.record_dir.trim())
            } else {
                self.store.config_dir().join("recordings")
            };
            let _ = std::fs::create_dir_all(&dir);
            let ts = chrono::Local::now().format("%Y%m%d-%H%M%S");
            let dst = dir.join(format!("rustplay-record-{ts}.ts"));
            let cur_ms = self.player.get_time_ms().max(0);
            let opts = build_record_sout(&dst.to_string_lossy(), "ts", cur_ms);
            self.is_recording = true;
            ui.set_is_recording(true);
            self.reload_current_with_fx(ui, &opts);
            ui.set_status_text(format!("Recording to {}", dst.display()).into());
        }
    }

    pub fn toggle_fullscreen(&mut self, ui: &MainWindow, ui_weak: &slint::Weak<MainWindow>, st_rc: &Rc<std::cell::RefCell<AppState>>) {
        let want = !self.host.is_fullscreen();
        if let Err(e) = self.host.set_fullscreen(want) {
            ui.set_status_text(format!("Fullscreen failed: {e}").into());
            return;
        }
        ui.set_is_fullscreen(want);
        if want {
            self.hide_menu(ui);
            self.hide_speed_popup(ui);
        }
        self.fsc_visible = want;
        if want {
            self.ensure_fsc(ui_weak, st_rc);
            if let Some(ref fsc) = self.fsc {
                let _ = fsc.show();
            }
            self.schedule_fsc_autohide(ui_weak, st_rc);
            self.schedule_fsc_reposition(ui_weak, st_rc);
        } else {
            self.fsc_hide_timer.stop();
            self.fsc_pos_timer.stop();
            let txt = format_time_label(self.time_ms, self.length_ms, self.show_remaining);
            ui.set_time_text(txt.into());
            ui.set_position(self.position);
            self.last_displayed_sec = self.time_ms / 1000;
            self.last_ui_pos = self.position;
        }
        self.update_video_layout(ui);
    }

    /// winit 0.30 creates a newly shown overlay HWND asynchronously on the next event-loop turn,
    /// so retry `position_overlay` briefly until the native HWND is realized.
    pub fn schedule_fsc_reposition(&self, ui_weak: &slint::Weak<MainWindow>, st_rc: &Rc<std::cell::RefCell<AppState>>) {
        let uw = ui_weak.clone();
        let sr = Rc::clone(st_rc);
        let tries = std::rc::Rc::new(std::cell::Cell::new(0u8));
        self.fsc_pos_timer
            .start(TimerMode::Repeated, Duration::from_millis(16), move || {
                let n = tries.get() + 1;
                tries.set(n);
                let (Some(u), Ok(st)) = (uw.upgrade(), sr.try_borrow()) else {
                    return;
                };
                if !st.host.is_fullscreen() || !st.fsc_visible || !st.settings.show_fsc || n > 20 {
                    st.fsc_pos_timer.stop();
                    return;
                }
                if let Some(ref fsc) = st.fsc {
                    let scale = u.window().scale_factor().max(0.5);
                    let ok = st
                        .host
                        .position_overlay(
                            &fsc.window().window_handle(),
                            (680.0 * scale).round() as i32,
                            (70.0 * scale).round() as i32,
                            (24.0 * scale).round() as i32,
                            st.settings.window.fsc_full_width,
                            true,
                        )
                        .is_ok();
                    if ok {
                        st.fsc_pos_timer.stop();
                    }
                }
            });
    }

    pub fn ensure_fsc(&mut self, ui_weak: &slint::Weak<MainWindow>, st_rc: &Rc<std::cell::RefCell<AppState>>) {
        if self.fsc.is_some() {
            return;
        }
        let Ok(fsc) = FullscreenController::new() else {
            return;
        };
        let dark = matches!(self.settings.theme, ThemeMode::Dark);
        fsc.invoke_sync_palette(dark);
        fsc.set_max_volume(self.settings.max_volume as f32);
        fsc.set_full_width(self.settings.window.fsc_full_width);
        fsc.set_is_playing(self.player.is_playing());
        fsc.set_playback_ended(self.ended);
        fsc.set_volume(self.player.get_volume().max(0) as f32);
        fsc.set_is_muted(self.player.get_mute());

        let sr = Rc::clone(st_rc);
        fsc.on_play_pause_clicked(move || sr.borrow().player.pause());
        let sr = Rc::clone(st_rc);
        let uw = ui_weak.clone();
        fsc.on_replay_clicked(move || {
            if let Some(u) = uw.upgrade() {
                sr.borrow_mut().action_replay(&u);
            }
        });
        let sr = Rc::clone(st_rc);
        let uw = ui_weak.clone();
        fsc.on_prev_clicked(move || {
            if let Some(u) = uw.upgrade() {
                sr.borrow_mut().action_prev(&u);
            }
        });
        let sr = Rc::clone(st_rc);
        let uw = ui_weak.clone();
        fsc.on_stop_clicked(move || {
            if let Some(u) = uw.upgrade() {
                sr.borrow_mut().action_stop(&u);
            }
        });
        let sr = Rc::clone(st_rc);
        let uw = ui_weak.clone();
        fsc.on_next_clicked(move || {
            if let Some(u) = uw.upgrade() {
                sr.borrow_mut().action_next(&u, true);
            }
        });
        let sr = Rc::clone(st_rc);
        fsc.on_seek_changed(move |p| sr.borrow().player.set_position(p));
        let sr = Rc::clone(st_rc);
        fsc.on_volume_changed(move |v| {
            let mut st = sr.borrow_mut();
            let vol = v.round() as i32;
            let _ = st.player.set_volume(vol);
            st.settings.default_volume = vol;
        });
        let sr = Rc::clone(st_rc);
        fsc.on_mute_clicked(move || sr.borrow().player.toggle_mute());
        let sr = Rc::clone(st_rc);
        let uw = ui_weak.clone();
        fsc.on_toggle_width_clicked(move || {
            if let Some(u) = uw.upgrade() {
                let mut st = sr.borrow_mut();
                st.settings.window.fsc_full_width = !st.settings.window.fsc_full_width;
                if let Some(ref f) = st.fsc {
                    f.set_full_width(st.settings.window.fsc_full_width);
                }
                st.update_video_layout(&u);
            }
        });
        let sr = Rc::clone(st_rc);
        let uw = ui_weak.clone();
        fsc.on_exit_fullscreen_clicked(move || {
            if let Some(u) = uw.upgrade() {
                let mut st = sr.borrow_mut();
                st.toggle_fullscreen(&u, &uw, &sr);
            }
        });
        self.fsc = Some(fsc);
    }

    pub fn schedule_fsc_autohide(&self, ui_weak: &slint::Weak<MainWindow>, st_rc: &Rc<std::cell::RefCell<AppState>>) {
        let timeout = u64::from(self.settings.mouse_hide_timeout_ms.max(250));
        let uw = ui_weak.clone();
        let sr = Rc::clone(st_rc);
        self.fsc_hide_timer
            .start(TimerMode::SingleShot, Duration::from_millis(timeout), move || {
                if let (Some(u), Ok(mut st)) = (uw.upgrade(), sr.try_borrow_mut())
                    && st.host.is_fullscreen()
                    && st.fsc_visible
                {
                    st.fsc_visible = false;
                    st.update_video_layout(&u);
                }
            });
    }

    pub fn action_play_pause(&mut self, ui: &MainWindow) {
        if self.playlist.items.is_empty() {
            self.pick_and_open_file(ui, false);
        } else if self.player.is_playing() {
            self.player.set_pause(true);
        } else if self.ended {
            if let Some(idx) = self.playlist.current_index {
                self.play_index(ui, idx, &[], 0);
            }
        } else {
            let _ = self.player.play();
        }
    }

    pub fn sync_repeat_ui(&self, ui: &MainWindow) {
        ui.set_loop_label(self.playlist.repeat.label().into());
        ui.set_repeat_mode(match self.playlist.repeat {
            RepeatMode::Off => 0,
            RepeatMode::All => 1,
            RepeatMode::One => 2,
        });
    }

    pub fn update_video_info_ui(&self, ui: &MainWindow) {
        if !self.has_vout {
            ui.set_video_info_text("".into());
            return;
        }
        let mut parts = Vec::new();
        if let Some((vw, vh)) = self.player.get_video_size()
            && vw > 0
            && vh > 0
        {
            parts.push(format!("{vw}×{vh}"));
        }
        if !self.current_aspect.is_empty() {
            parts.push(self.current_aspect.clone());
        }
        ui.set_video_info_text(parts.join(" • ").into());
    }

    pub fn zoom_label(scale: f32) -> String {
        if scale.abs() < 0.001 {
            "Fit".to_owned()
        } else if (scale - 0.25).abs() < 0.01 {
            "1:4".to_owned()
        } else if (scale - 0.5).abs() < 0.01 {
            "1:2".to_owned()
        } else if (scale - 1.0).abs() < 0.01 {
            "1:1".to_owned()
        } else {
            let s = format!("{scale:.2}");
            format!("{}×", s.trim_end_matches('0').trim_end_matches('.'))
        }
    }

    pub fn effective_scale(&self, ui: &MainWindow) -> f32 {
        if self.current_scale > 0.01 {
            return self.current_scale;
        }
        if let Some((vw, vh)) = self.player.get_video_size()
            && vw > 0
            && vh > 0
        {
            let (cw, ch) = self.host.parent_client_size();
            let s = ui.window().scale_factor().max(0.5);
            let right_px = if self.settings.window.playlist_visible && !self.host.is_fullscreen() {
                288.0 * s
            } else {
                0.0
            };
            let chrome_h = if self.host.is_fullscreen() || self.settings.window.minimal_view {
                0.0
            } else {
                (26.0 + 74.0 + 22.0) * s
            };
            let avail_w = (cw as f32 - right_px).max(1.0);
            let avail_h = (ch as f32 - chrome_h).max(1.0);
            return (avail_w / vw as f32).min(avail_h / vh as f32).clamp(0.1, 10.0);
        }
        1.0
    }

    pub fn set_zoom(&mut self, ui: &MainWindow, factor: f32) {
        let f = if factor <= 0.001 {
            0.0
        } else {
            factor.clamp(0.1, 10.0)
        };
        self.current_scale = f;
        self.player.set_scale(f);
        let label = Self::zoom_label(f);
        ui.set_zoom_text(label.clone().into());
        ui.set_zoom_active(f > 0.001);
        ui.set_status_text(
            if f <= 0.001 {
                "Zoom: Auto Fit".to_owned()
            } else {
                format!("Zoom: {label}")
            }
            .into(),
        );
    }

    pub fn cycle_zoom(&mut self, ui: &MainWindow, forward: bool) {
        const STEPS: &[f32] = &[0.0, 0.5, 1.0, 1.25, 1.5, 2.0, 3.0];
        let cur_idx = STEPS
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                (*a - self.current_scale)
                    .abs()
                    .total_cmp(&(*b - self.current_scale).abs())
            })
            .map(|(i, _)| i)
            .unwrap_or(0);
        let next_idx = if forward {
            (cur_idx + 1) % STEPS.len()
        } else {
            (cur_idx + STEPS.len() - 1) % STEPS.len()
        };
        self.set_zoom(ui, STEPS[next_idx]);
    }

    pub fn action_replay(&mut self, ui: &MainWindow) {
        if let Some(idx) = self.playlist.current_index {
            self.play_index(ui, idx, &[], 0);
        } else if !self.playlist.items.is_empty() {
            self.play_index(ui, 0, &[], 0);
        }
    }

    pub fn action_stop(&mut self, ui: &MainWindow) {
        self.ended = false;
        self.had_media_activity = false;
        self.last_displayed_sec = -1;
        self.last_ui_pos = -1.0;
        self.last_buf_pct = -1;
        ui.set_playback_ended(false);
        ui.set_playback_error(false);
        ui.set_error_detail("".into());
        ui.set_ended_title("".into());
        if let Some(ref fsc) = self.fsc {
            fsc.set_playback_ended(false);
        }
        self.player.stop();
        if self.has_vout {
            self.has_vout = false;
            ui.set_has_video(false);
            self.update_video_layout(ui);
        }
        ui.set_status_text("Stopped".into());
    }

    pub fn action_prev(&mut self, ui: &MainWindow) {
        if let Some(idx) = self.playlist.advance_prev() {
            self.play_index(ui, idx, &[], 0);
        }
    }

    pub fn action_next(&mut self, ui: &MainWindow, manual: bool) -> bool {
        if let Some(idx) = self.playlist.advance_next(manual) {
            self.play_index(ui, idx, &[], 0);
            true
        } else {
            if !manual && self.settings.play_and_exit {
                self.persist_all();
                let _ = slint::quit_event_loop();
            }
            false
        }
    }

    pub fn pick_and_open_file(&mut self, ui: &MainWindow, multiple: bool) {
        let mut d = rfd::FileDialog::new()
            .add_filter(
                "Media Files",
                &[
                    "mp4", "mkv", "avi", "mov", "webm", "flv", "wmv", "ts", "m2ts", "mpg", "mpeg",
                    "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "wma", "m3u", "m3u8", "xspf",
                    "pls",
                ],
            )
            .add_filter("All Files", &["*"]);
        if !self.settings.window.last_dir.is_empty() {
            d = d.set_directory(&self.settings.window.last_dir);
        }
        if multiple {
            if let Some(paths) = d.pick_files() {
                for (i, p) in paths.iter().enumerate() {
                    self.open_path(ui, p, i > 0);
                }
            }
        } else if let Some(p) = d.pick_file() {
            self.open_path(ui, &p, false);
        }
    }

    pub fn hide_menu(&mut self, ui: &MainWindow) {
        self.opened_menu.clear();
        self.pending_popup = None;
        self.popup_pos_timer.stop();
        ui.set_opened_menu("".into());
        if let Some(ref mp) = self.menu_popup {
            let _ = self
                .host
                .position_popup(&mp.window().window_handle(), 0, 0, 270, 100, false);
        }
    }

    pub fn show_menu(
        &mut self,
        ui: &MainWindow,
        menu_name: &str,
        logical_x: f32,
        logical_y: f32,
        st_rc: &Rc<std::cell::RefCell<AppState>>,
        ui_weak: &slint::Weak<MainWindow>,
    ) {
        if self.opened_menu == menu_name && menu_name != "context" {
            self.hide_menu(ui);
            return;
        }
        self.hide_speed_popup(ui);
        let entries: Vec<MenuEntry> = build_menu_entries(self, menu_name);
        if entries.is_empty() {
            return;
        }
        if self.menu_popup.is_none()
            && let Ok(mp) = MenuPopup::new()
        {
            let dark = matches!(self.settings.theme, ThemeMode::Dark);
            mp.invoke_sync_palette(dark);
            let sr = Rc::clone(st_rc);
            let uw = ui_weak.clone();
            mp.on_item_clicked(move |id| {
                if let Some(u) = uw.upgrade() {
                    let mut st = sr.borrow_mut();
                    st.hide_menu(&u);
                    st.handle_menu_action(&u, &uw, &sr, id.as_str());
                }
            });
            let sr = Rc::clone(st_rc);
            let uw = ui_weak.clone();
            mp.on_dismiss_requested(move || {
                if let Some(u) = uw.upgrade() {
                    sr.borrow_mut().hide_menu(&u);
                }
            });
            self.menu_popup = Some(mp);
        }
        let est_h: f32 = entries
            .iter()
            .map(|e| if e.separator { 9.0 } else { 27.0 })
            .sum::<f32>()
            + 12.0;
        let est_h = est_h.clamp(48.0, 520.0);
        let scale = ui.window().scale_factor().max(0.5);
        self.opened_menu = menu_name.to_owned();
        ui.set_opened_menu(menu_name.into());
        if let Some(ref mp) = self.menu_popup {
            mp.set_popup_height(est_h);
            mp.set_entries(ModelRc::new(VecModel::from(entries)));
            mp.window()
                .set_size(slint::LogicalSize::new(270.0, est_h));
            let _ = mp.show();
            let px = (logical_x * scale).round() as i32;
            let py = (logical_y * scale).round() as i32;
            let pw = (270.0 * scale).round() as i32;
            let ph = (est_h * scale).round() as i32;
            if self
                .host
                .position_popup(&mp.window().window_handle(), px, py, pw, ph, true)
                .is_err()
            {
                // First open: winit creates the popup HWND asynchronously on the next tick.
                self.pending_popup = Some((logical_x, logical_y, 270.0, est_h));
                let uw = ui_weak.clone();
                let sr = Rc::clone(st_rc);
                let tries = std::rc::Rc::new(std::cell::Cell::new(0u8));
                self.popup_pos_timer
                    .start(TimerMode::Repeated, Duration::from_millis(16), move || {
                        let n = tries.get() + 1;
                        tries.set(n);
                        let (Some(u), Ok(mut st)) = (uw.upgrade(), sr.try_borrow_mut()) else {
                            return;
                        };
                        let Some((lx, ly, lw, lh)) = st.pending_popup else {
                            st.popup_pos_timer.stop();
                            return;
                        };
                        if n > 25 {
                            st.popup_pos_timer.stop();
                            return;
                        }
                        if let Some(ref mp) = st.menu_popup {
                            let s = u.window().scale_factor().max(0.5);
                            if st
                                .host
                                .position_popup(
                                    &mp.window().window_handle(),
                                    (lx * s).round() as i32,
                                    (ly * s).round() as i32,
                                    (lw * s).round() as i32,
                                    (lh * s).round() as i32,
                                    true,
                                )
                                .is_ok()
                            {
                                st.pending_popup = None;
                                st.popup_pos_timer.stop();
                            }
                        }
                    });
            }
        }
    }

    pub fn hide_speed_popup(&mut self, ui: &MainWindow) {
        self.speed_popup_open = false;
        self.pending_speed_popup = None;
        self.speed_pos_timer.stop();
        ui.set_speed_popup_open(false);
        if let Some(ref sp) = self.speed_popup {
            let _ = self
                .host
                .position_popup(&sp.window().window_handle(), 0, 0, 316, 118, false);
        }
    }

    pub fn toggle_speed_popup(
        &mut self,
        ui: &MainWindow,
        anchor_x: f32,
        st_rc: &Rc<std::cell::RefCell<AppState>>,
        ui_weak: &slint::Weak<MainWindow>,
    ) {
        if self.speed_popup_open {
            self.hide_speed_popup(ui);
            return;
        }
        self.hide_menu(ui);
        if self.speed_popup.is_none()
            && let Ok(sp) = SpeedPopup::new()
        {
            let dark = matches!(self.settings.theme, ThemeMode::Dark);
            sp.invoke_sync_palette(dark);
            let sr = Rc::clone(st_rc);
            let uw = ui_weak.clone();
            sp.on_rate_changed(move |r| {
                if let Some(u) = uw.upgrade() {
                    sr.borrow().set_playback_rate(&u, r);
                }
            });
            let sr = Rc::clone(st_rc);
            let uw = ui_weak.clone();
            sp.on_step_requested(move |delta| {
                if let Some(u) = uw.upgrade() {
                    let st = sr.borrow();
                    let next = (st.player.rate() + delta).clamp(0.25, 4.0);
                    st.set_playback_rate(&u, (next * 20.0).round() / 20.0);
                }
            });
            let sr = Rc::clone(st_rc);
            let uw = ui_weak.clone();
            sp.on_reset_requested(move || {
                if let Some(u) = uw.upgrade() {
                    sr.borrow().set_playback_rate(&u, 1.0);
                }
            });
            let sr = Rc::clone(st_rc);
            let uw = ui_weak.clone();
            sp.on_dismiss_requested(move || {
                if let Some(u) = uw.upgrade() {
                    sr.borrow_mut().hide_speed_popup(&u);
                }
            });
            self.speed_popup = Some(sp);
        }

        let scale = ui.window().scale_factor().max(0.5);
        let (cw, ch) = self.host.parent_client_size();
        let win_w = cw as f32 / scale;
        let win_h = ch as f32 / scale;
        let pop_w = 316.0_f32;
        let pop_h = 118.0_f32;
        let bot_h = 74.0 + if self.settings.window.status_bar_visible { 22.0 } else { 0.0 };
        let lx = (anchor_x + 12.0 - pop_w * 0.5).clamp(8.0, (win_w - pop_w - 8.0).max(8.0));
        let ly = (win_h - bot_h - pop_h - 6.0).max(8.0);
        let cur = self.player.rate().clamp(0.25, 4.0);
        self.speed_popup_open = true;
        ui.set_speed_popup_open(true);
        if let Some(ref sp) = self.speed_popup {
            sp.set_rate(cur);
            sp.set_rate_text(format!("{cur:.2}×").into());
            sp.window().set_size(slint::LogicalSize::new(pop_w, pop_h));
            let _ = sp.show();
            let px = (lx * scale).round() as i32;
            let py = (ly * scale).round() as i32;
            let pw = (pop_w * scale).round() as i32;
            let ph = (pop_h * scale).round() as i32;
            if self
                .host
                .position_popup(&sp.window().window_handle(), px, py, pw, ph, true)
                .is_err()
            {
                self.pending_speed_popup = Some((lx, ly, pop_w, pop_h));
                let uw = ui_weak.clone();
                let sr = Rc::clone(st_rc);
                let tries = std::rc::Rc::new(std::cell::Cell::new(0u8));
                self.speed_pos_timer
                    .start(TimerMode::Repeated, Duration::from_millis(16), move || {
                        let n = tries.get() + 1;
                        tries.set(n);
                        let (Some(u), Ok(mut st)) = (uw.upgrade(), sr.try_borrow_mut()) else {
                            return;
                        };
                        let Some((lx, ly, lw, lh)) = st.pending_speed_popup else {
                            st.speed_pos_timer.stop();
                            return;
                        };
                        if n > 25 {
                            st.speed_pos_timer.stop();
                            return;
                        }
                        if let Some(ref sp) = st.speed_popup {
                            let s = u.window().scale_factor().max(0.5);
                            if st
                                .host
                                .position_popup(
                                    &sp.window().window_handle(),
                                    (lx * s).round() as i32,
                                    (ly * s).round() as i32,
                                    (lw * s).round() as i32,
                                    (lh * s).round() as i32,
                                    true,
                                )
                                .is_ok()
                            {
                                st.pending_speed_popup = None;
                                st.speed_pos_timer.stop();
                            }
                        }
                    });
            }
        }
    }

    pub fn set_playback_rate(&self, ui: &MainWindow, rate: f32) {
        let clamped = rate.clamp(0.25, 4.0);
        let _ = self.player.set_rate(clamped);
        let txt = format!("{clamped:.2}×");
        ui.set_speed_text(txt.clone().into());
        if let Some(ref sp) = self.speed_popup {
            sp.set_rate(clamped);
            sp.set_rate_text(txt.into());
        }
    }

    pub fn cycle_max_volume(&mut self, ui: &MainWindow) {
        let next = if self.settings.max_volume < 200 {
            200
        } else if self.settings.max_volume < 300 {
            300
        } else {
            125
        };
        self.settings.max_volume = next;
        ui.set_max_volume(next as f32);
        if let Some(ref fsc) = self.fsc {
            fsc.set_max_volume(next as f32);
        }
        let cur = self.player.get_volume().max(0);
        if cur > next {
            let _ = self.player.set_volume(next);
            self.settings.default_volume = next;
            ui.set_volume(next as f32);
            if let Some(ref fsc) = self.fsc {
                fsc.set_volume(next as f32);
            }
        }
        ui.set_status_text(format!("Max volume boost: {next}%").into());
        self.persist_all();
    }

    pub fn scan_renderers(&mut self, ui: &MainWindow) {
        self.renderer_discoverers.clear();
        self.discovered_renderers.clear();
        let list = self.instance.renderer_discoverers();
        if list.is_empty() {
            ui.set_status_text("No renderer discoverers available".into());
            return;
        }
        let mut started = 0usize;
        for info in list {
            if let Ok((rd, rx)) = RendererDiscoverer::start(&self.instance, &info.name, {
                let w = Arc::clone(&self.wake_cb);
                move || w()
            }) {
                self.renderer_discoverers.push(rd);
                self.renderer_rx = Some(rx);
                started += 1;
            }
        }
        ui.set_status_text(format!("Scanning renderers ({started} discoverer(s))...").into());
    }

    pub fn handle_menu_action(
        &mut self,
        ui: &MainWindow,
        ui_weak: &slint::Weak<MainWindow>,
        st_rc: &Rc<std::cell::RefCell<AppState>>,
        id: &str,
    ) {
        if let Some(rest) = id.strip_prefix("recent.") {
            if let Ok(idx) = rest.parse::<usize>()
                && let Some(r) = self.userdata.recents.items.get(idx).cloned()
            {
                self.open_mrl(ui, &r.mrl, &[], false);
            }
            return;
        }
        if let Some(rest) = id.strip_prefix("plplay.") {
            if let Ok(idx) = rest.parse::<usize>() {
                self.play_index(ui, idx, &[], 0);
            }
            return;
        }
        if let Some(rest) = id.strip_prefix("atrack.") {
            if let Ok(tid) = rest.parse::<i32>() {
                self.player.set_audio_track(tid);
            }
            return;
        }
        if let Some(rest) = id.strip_prefix("vtrack.") {
            if let Ok(tid) = rest.parse::<i32>() {
                self.player.set_video_track(tid);
            }
            return;
        }
        if let Some(rest) = id.strip_prefix("strack.") {
            if let Ok(tid) = rest.parse::<i32>() {
                self.player.set_spu_track(tid);
            }
            return;
        }
        if let Some(rest) = id.strip_prefix("adev.") {
            if let Ok(idx) = rest.parse::<usize>()
                && let Some(dev) = self.player.audio_devices().get(idx)
            {
                let _ = self.player.set_audio_device(None, &dev.device_id);
            }
            return;
        }
        if let Some(rest) = id.strip_prefix("achan.") {
            if let Ok(ch) = rest.parse::<i32>() {
                self.player.set_audio_channel(ch);
            }
            return;
        }
        if let Some(vis) = id.strip_prefix("avis.") {
            self.settings.audio_visual = vis.to_owned();
            self.reload_current_with_fx(ui, &[]);
            return;
        }
        if let Some(z) = id.strip_prefix("zoom.") {
            if z == "in" {
                let next = (self.effective_scale(ui) * 1.25).min(10.0);
                self.set_zoom(ui, next);
            } else if z == "out" {
                let next = (self.effective_scale(ui) / 1.25).max(0.1);
                self.set_zoom(ui, next);
            } else if let Ok(f) = z.parse::<f32>() {
                self.set_zoom(ui, f);
            }
            return;
        }
        if let Some(ar) = id.strip_prefix("ar.") {
            self.current_aspect = if ar == "default" { String::new() } else { ar.to_owned() };
            let _ = self
                .player
                .set_aspect_ratio(if ar == "default" { None } else { Some(ar) });
            self.update_video_info_ui(ui);
            return;
        }
        if let Some(cr) = id.strip_prefix("crop.") {
            self.current_crop = if cr == "default" { String::new() } else { cr.to_owned() };
            let _ = self
                .player
                .set_crop_geometry(if cr == "default" { None } else { Some(cr) });
            return;
        }
        if let Some(dm) = id.strip_prefix("deint.") {
            self.current_deinterlace = if dm == "off" { String::new() } else { dm.to_owned() };
            let _ = self
                .player
                .set_deinterlace(if dm == "off" { None } else { Some(dm) });
            return;
        }
        if let Some(ti) = id.strip_prefix("title.") {
            if let Ok(idx) = ti.parse::<i32>() {
                self.player.set_title(idx);
                self.refresh_chapters(ui);
            }
            return;
        }
        if let Some(ci) = id.strip_prefix("chapter.") {
            if let Ok(idx) = ci.parse::<i32>() {
                self.player.set_chapter(idx);
            }
            return;
        }
        if let Some(ri) = id.strip_prefix("render.") {
            if ri == "local" {
                let _ = self.player.set_renderer(None);
                self.active_renderer_name = None;
                ui.set_status_text("Renderer: <Local>".into());
            } else if ri == "scan" {
                self.scan_renderers(ui);
            } else if let Ok(idx) = ri.parse::<usize>()
                && let Some((name, item)) = self.discovered_renderers.get(idx).cloned()
            {
                let _ = self.player.set_renderer(Some(&item));
                self.active_renderer_name = Some(name.clone());
                ui.set_status_text(format!("Casting to {name}").into());
            }
            return;
        }

        match id {
            "media.open_file" => self.pick_and_open_file(ui, false),
            "media.open_multi" => self.pick_and_open_file(ui, true),
            "media.open_folder" => {
                if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                    let rec = self.settings.recursive_mode == "expand";
                    let items = scan_folder(&dir, rec, &self.settings.ignore_filetypes, false);
                    let start = self.playlist.items.len();
                    for it in items {
                        self.playlist.add(it);
                    }
                    self.refresh_playlist_ui(ui);
                    if self.playlist.items.len() > start {
                        self.play_index(ui, start, &[], 0);
                    }
                }
            }
            "media.open_disc" | "media.open_net" | "media.open_cap" => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "open", "Open Media");
            }
            "media.open_clip" => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "open_url", "Open Location from Clipboard");
                if let Some(txt) = clipboard_get_text()
                    && let Some(cand) = rustplay_core::mrl::clipboard_candidate(&txt)
                    && let Some(ref d) = self.dialog
                {
                    d.set_open_net_url(cand.into());
                }
            }
            "media.clear_recent" => {
                self.userdata.recents.clear();
                self.persist_all();
            }
            "media.save_playlist" => self.export_playlist_dialog(ui),
            "media.convert" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "convert", "Convert / Save"),
            "media.stream" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "stream", "Stream"),
            "media.quit_end" => {
                self.settings.play_and_exit = !self.settings.play_and_exit;
                self.persist_all();
            }
            "media.close_tray" => {
                self.settings.close_to_tray = !self.settings.close_to_tray;
                self.persist_all();
            }
            "media.quit" => {
                self.save_resume_if_applicable();
                self.persist_all();
                let _ = slint::quit_event_loop();
            }
            "pb.play_pause" => self.action_play_pause(ui),
            "pb.stop" => self.action_stop(ui),
            "pb.prev" => self.action_prev(ui),
            "pb.next" => { let _ = self.action_next(ui, true); },
            "pb.record" => self.toggle_recording(ui),
            "pb.faster" => self.adjust_speed(ui, true, false),
            "pb.slower" => self.adjust_speed(ui, false, false),
            "pb.faster_fine" => self.adjust_speed(ui, true, true),
            "pb.slower_fine" => self.adjust_speed(ui, false, true),
            "pb.normal" => self.set_playback_rate(ui, 1.0),
            "pb.jump_fwd" => self.jump_by_ms(10_000),
            "pb.jump_back" => self.jump_by_ms(-10_000),
            "pb.goto" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "goto_time", "Go to Time"),
            "pb.frame" => self.player.next_frame(),
            "pb.ab_loop" => self.press_ab_loop(ui),
            "pb.program_sid" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "program_sid", "Program SID"),
            "pb.dvd_menu" => self.player.navigate(NavigateMode::Popup),
            "pb.bookmarks" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "bookmarks", "Bookmarks"),
            "ch.prev" => self.player.prev_chapter(),
            "ch.next" => self.player.next_chapter(),
            "audio.vol_up" => self.step_vol(1),
            "audio.vol_down" => self.step_vol(-1),
            "audio.mute" => self.player.toggle_mute(),
            "video.fs" | "view.fs" => self.toggle_fullscreen(ui, ui_weak, st_rc),
            "video.wallpaper" => {
                let want = !self.host.is_wallpaper();
                match self.host.set_wallpaper_mode(want) {
                    Ok(()) => {
                        ui.set_status_text(if want { "Wallpaper mode enabled" } else { "Wallpaper mode disabled" }.into());
                        self.update_video_layout(ui);
                    }
                    Err(e) => ui.set_status_text(format!("Wallpaper failed: {e}").into()),
                }
            }
            "video.ontop" | "view.ontop" => {
                self.settings.window.always_on_top = !self.settings.window.always_on_top;
                self.host.set_always_on_top(self.settings.window.always_on_top);
                self.persist_all();
            }
            "video.snapshot" => self.take_snapshot(ui),
            "sub.add" => {
                if let Some(p) = rfd::FileDialog::new()
                    .add_filter("Subtitles", &["srt", "ass", "ssa", "sub", "idx", "vtt"])
                    .pick_file()
                {
                    self.open_path(ui, &p, false);
                }
            }
            "sub.scale_up" => {
                self.settings.sub_text_scale = (self.settings.sub_text_scale + 10).clamp(10, 500);
                self.reload_current_with_fx(ui, &[]);
            }
            "sub.scale_down" => {
                self.settings.sub_text_scale = (self.settings.sub_text_scale - 10).clamp(10, 500);
                self.reload_current_with_fx(ui, &[]);
            }
            "sub.scale_reset" => {
                self.settings.sub_text_scale = 100;
                self.reload_current_with_fx(ui, &[]);
            }
            "sub.teletext" => {
                let cur = self.player.teletext();
                self.player.set_teletext(if cur > 0 { 0 } else { 100 });
            }
            "tools.effects" | "tools.sync" => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "effects", "Effects and Filters");
            }
            "tools.mediainfo" | "tools.codecs" => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "mediainfo", "Media Information");
            }
            "tools.vlm" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "vlm", "VLM Configuration"),
            "tools.profiles" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "profile_editor", "Profile Editor"),
            "tools.podcasts" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "podcasts", "Podcast Configuration"),
            "tools.messages" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "messages", "Messages & Modules"),
            "tools.toolbar" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "toolbar_editor", "Toolbars Editor"),
            "tools.prefs" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "prefs", "Preferences"),
            "view.playlist" => {
                self.settings.window.playlist_visible = !self.settings.window.playlist_visible;
                if !self.settings.window.playlist_visible {
                    self.text_input_focused = false;
                }
                ui.set_playlist_visible(self.settings.window.playlist_visible);
                self.update_video_layout(ui);
                self.persist_all();
            }
            "view.minimal" => {
                self.settings.window.minimal_view = !self.settings.window.minimal_view;
                ui.set_minimal_view(self.settings.window.minimal_view);
                self.update_video_layout(ui);
                self.persist_all();
            }
            "view.adv" => {
                self.settings.window.adv_controls_visible = !self.settings.window.adv_controls_visible;
                ui.set_adv_controls_visible(self.settings.window.adv_controls_visible);
                self.update_video_layout(ui);
                self.persist_all();
            }
            "view.status" => {
                self.settings.window.status_bar_visible = !self.settings.window.status_bar_visible;
                ui.set_status_bar_visible(self.settings.window.status_bar_visible);
                self.update_video_layout(ui);
                self.persist_all();
            }
            "view.theme" => {
                self.settings.theme = match self.settings.theme {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                self.apply_i18n_and_theme(ui);
                self.persist_all();
            }
            "help.open" | "help.about" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "help", "About RustPlay"),
            "help.privacy" => crate::dialogs::open_dialog(self, ui_weak, st_rc, "firstrun", "Privacy Policy"),
            _ => {}
        }
    }

    pub fn adjust_speed(&self, ui: &MainWindow, faster: bool, fine: bool) {
        let next = step_rate(self.player.rate(), faster, fine);
        self.set_playback_rate(ui, next);
    }

    pub fn jump_by_ms(&self, delta_ms: i64) {
        let target = clamp_jump(self.player.get_time_ms(), self.length_ms, delta_ms);
        self.player.set_time_ms(target);
    }

    pub fn step_vol(&mut self, steps: i32) {
        let next = step_volume(self.player.get_volume().max(0), steps, self.settings.max_volume);
        let _ = self.player.set_volume(next);
        self.settings.default_volume = next;
    }

    pub fn press_ab_loop(&mut self, ui: &MainWindow) {
        let cur = self.player.get_time_ms().max(0);
        match self.ab_loop.press(cur, false) {
            AbLoopStep::SetA(a) => {
                ui.set_status_text(format!("A→B loop: A set at {}", format_time_ms(a)).into());
            }
            AbLoopStep::SetBAndLoop { a_ms, b_ms } => {
                self.player.set_time_ms(a_ms);
                ui.set_status_text(format!("A→B loop active: {} → {}", format_time_ms(a_ms), format_time_ms(b_ms)).into());
            }
            AbLoopStep::Cleared => {
                ui.set_status_text("A→B loop cleared".into());
            }
        }
        ui.set_ab_label(self.ab_loop.label().into());
    }

    pub fn export_playlist_dialog(&mut self, ui: &MainWindow) {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("XSPF", &["xspf"])
            .add_filter("M3U8", &["m3u8"])
            .add_filter("M3U", &["m3u"])
            .add_filter("HTML", &["html"])
            .set_file_name("playlist.xspf")
            .save_file()
        {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("xspf").to_ascii_lowercase();
            let body = match ext.as_str() {
                "m3u" | "m3u8" => self.playlist.export_m3u(),
                "html" | "htm" => self.playlist.export_html(),
                _ => self.playlist.export_xspf(),
            };
            match std::fs::write(&p, body) {
                Ok(()) => {
                    self.settings.window.last_playlist_ext = ext;
                    ui.set_status_text(format!("Saved playlist: {}", p.display()).into());
                }
                Err(e) => ui.set_status_text(format!("Playlist save failed: {e}").into()),
            }
        }
    }

    pub fn load_playlist_source(&mut self, ui: &MainWindow, src: i32) {
        ui.set_pl_source(src);
        match src {
            0 => self.refresh_playlist_ui(ui),
            1 => {
                let items = media_library_items(&self.instance);
                self.playlist.clear();
                for it in items {
                    self.playlist.add(PlaylistItem {
                        mrl: it.mrl,
                        title: it.title,
                        duration_ms: it.duration_ms,
                        ..PlaylistItem::default()
                    });
                }
                self.refresh_playlist_ui(ui);
            }
            2 => {
                let mut found = Vec::new();
                for cat in [0u32, 1, 2, 3] {
                    for d in self.instance.media_discoverers(cat) {
                        if let Ok(md) = MediaDiscoverer::start(&self.instance, &d.name) {
                            found.extend(md.items());
                            self.media_discoverer = Some(md);
                        }
                    }
                }
                self.playlist.clear();
                for it in found {
                    self.playlist.add(PlaylistItem {
                        mrl: it.mrl,
                        title: it.title,
                        duration_ms: it.duration_ms,
                        ..PlaylistItem::default()
                    });
                }
                self.refresh_playlist_ui(ui);
            }
            _ => {}
        }
    }

    pub fn dispatch_hotkey(
        &mut self,
        ui: &MainWindow,
        ui_weak: &slint::Weak<MainWindow>,
        st_rc: &Rc<std::cell::RefCell<AppState>>,
        vk: u16,
        mods: (bool, bool, bool),
    ) {
        let (ctrl, shift, alt) = mods;
        let Some(kname) = vk_to_key_name(vk) else {
            return;
        };
        let is_fn_or_esc = kname == "Esc"
            || (kname.starts_with('F')
                && kname.len() > 1
                && kname[1..].chars().all(|c| c.is_ascii_digit()));
        if self.text_input_focused && !ctrl && !alt && !is_fn_or_esc {
            return;
        }
        if ctrl && let Some(digit) = kname.chars().next().filter(|c| ('1'..='9').contains(c)) && kname.len() == 1 && !alt && !shift {
            let idx = (digit as u8 - b'1') as usize;
            if let Some(r) = self.userdata.recents.items.get(idx).cloned() {
                self.open_mrl(ui, &r.mrl, &[], false);
                return;
            }
        }
        let Some(action) = find_action_for_key(&self.settings.hotkeys, ctrl, alt, shift, &kname) else {
            // Standard UI shortcuts matching menus.cpp
            if ctrl && !alt && !shift {
                match kname.as_str() {
                    "O" => self.handle_menu_action(ui, ui_weak, st_rc, "media.open_file"),
                    "N" => self.handle_menu_action(ui, ui_weak, st_rc, "media.open_net"),
                    "D" => self.handle_menu_action(ui, ui_weak, st_rc, "media.open_disc"),
                    "C" => self.handle_menu_action(ui, ui_weak, st_rc, "media.open_cap"),
                    "F" => self.handle_menu_action(ui, ui_weak, st_rc, "media.open_folder"),
                    "V" => self.handle_menu_action(ui, ui_weak, st_rc, "media.open_clip"),
                    "Y" => self.handle_menu_action(ui, ui_weak, st_rc, "media.save_playlist"),
                    "R" => self.handle_menu_action(ui, ui_weak, st_rc, "media.convert"),
                    "S" => self.handle_menu_action(ui, ui_weak, st_rc, "media.stream"),
                    "P" => self.handle_menu_action(ui, ui_weak, st_rc, "tools.prefs"),
                    "E" => self.handle_menu_action(ui, ui_weak, st_rc, "tools.effects"),
                    "I" | "J" => self.handle_menu_action(ui, ui_weak, st_rc, "tools.mediainfo"),
                    "M" => self.handle_menu_action(ui, ui_weak, st_rc, "tools.messages"),
                    "L" => self.handle_menu_action(ui, ui_weak, st_rc, "view.playlist"),
                    "H" => self.handle_menu_action(ui, ui_weak, st_rc, "view.minimal"),
                    "T" => self.handle_menu_action(ui, ui_weak, st_rc, "pb.goto"),
                    "B" => self.handle_menu_action(ui, ui_weak, st_rc, "pb.bookmarks"),
                    _ => {}
                }
            } else if kname == "F11" {
                self.toggle_fullscreen(ui, ui_weak, st_rc);
            }
            return;
        };

        if let Some(n) = action.strip_prefix("key-set-bookmark").and_then(|s| s.parse::<usize>().ok()) {
            let list = self.userdata.bookmarks.entry(self.active_mrl.clone()).or_default();
            let bm = Bookmark::new(format!("Bookmark {n}"), self.player.get_time_ms());
            if list.len() < n { list.push(bm); } else { list[n - 1] = bm; }
            self.persist_all();
            ui.set_status_text(format!("Bookmark {n} set").into());
            return;
        }
        if let Some(n) = action.strip_prefix("key-play-bookmark").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(bm) = self.userdata.bookmarks.get(&self.active_mrl).and_then(|l| l.get(n - 1)) {
                self.player.set_time_ms(bm.time_ms);
            }
            return;
        }

        match action.as_str() {
            "key-toggle-fullscreen" => self.toggle_fullscreen(ui, ui_weak, st_rc),
            "key-leave-fullscreen" => {
                if self.host.is_fullscreen() { self.toggle_fullscreen(ui, ui_weak, st_rc); }
            }
            "key-play-pause" => self.action_play_pause(ui),
            "key-play" => { let _ = self.player.play(); }
            "key-pause" => self.player.set_pause(true),
            "key-stop" => self.action_stop(ui),
            "key-next" => { let _ = self.action_next(ui, true); },
            "key-prev" => self.action_prev(ui),
            "key-faster" => self.adjust_speed(ui, true, false),
            "key-slower" => self.adjust_speed(ui, false, false),
            "key-rate-normal" => self.set_playback_rate(ui, 1.0),
            "key-rate-faster-fine" => self.adjust_speed(ui, true, true),
            "key-rate-slower-fine" => self.adjust_speed(ui, false, true),
            "key-jump-extrashort" => self.jump_by_ms(-3_000),
            "key-jump+extrashort" => self.jump_by_ms(3_000),
            "key-jump-short" => self.jump_by_ms(-10_000),
            "key-jump+short" => self.jump_by_ms(10_000),
            "key-jump-medium" => self.jump_by_ms(-60_000),
            "key-jump+medium" => self.jump_by_ms(60_000),
            "key-jump-long" => self.jump_by_ms(-300_000),
            "key-jump+long" => self.jump_by_ms(300_000),
            "key-frame-next" => self.player.next_frame(),
            "key-nav-activate" => self.player.navigate(NavigateMode::Activate),
            "key-nav-up" => self.player.navigate(NavigateMode::Up),
            "key-nav-down" => self.player.navigate(NavigateMode::Down),
            "key-nav-left" => self.player.navigate(NavigateMode::Left),
            "key-nav-right" => self.player.navigate(NavigateMode::Right),
            "key-disc-menu" => self.player.navigate(NavigateMode::Popup),
            "key-chapter-prev" => self.player.prev_chapter(),
            "key-chapter-next" => self.player.next_chapter(),
            "key-vol-up" => self.step_vol(1),
            "key-vol-down" => self.step_vol(-1),
            "key-vol-mute" => self.player.toggle_mute(),
            "key-quit" => self.handle_menu_action(ui, ui_weak, st_rc, "media.quit"),
            "key-snapshot" => self.take_snapshot(ui),
            "key-record" => self.toggle_recording(ui),
            "key-ab-loop" => self.press_ab_loop(ui),
            "key-wallpaper" => self.handle_menu_action(ui, ui_weak, st_rc, "video.wallpaper"),
            "key-random" => {
                self.playlist.random = !self.playlist.random;
                ui.set_is_random(self.playlist.random);
            }
            "key-loop" => {
                self.playlist.repeat = self.playlist.repeat.cycle();
                self.sync_repeat_ui(ui);
            }
            "key-clear-playlist" => {
                self.playlist.clear();
                self.refresh_playlist_ui(ui);
            }
            "key-audiodelay-up" => { let d = self.player.audio_delay_us() + 50_000; self.player.set_audio_delay_us(d); }
            "key-audiodelay-down" => { let d = self.player.audio_delay_us() - 50_000; self.player.set_audio_delay_us(d); }
            "key-subdelay-up" => { let d = self.player.spu_delay_us() + 50_000; self.player.set_spu_delay_us(d); }
            "key-subdelay-down" => { let d = self.player.spu_delay_us() - 50_000; self.player.set_spu_delay_us(d); }
            "key-subsync-markaudio" => self.sync_bm.mark_audio(self.player.get_time_ms()),
            "key-subsync-marksub" => self.sync_bm.mark_sub(self.player.get_time_ms()),
            "key-subsync-apply" => {
                if let Some(delta_ms) = self.sync_bm.compute_sub_delay_delta_ms() {
                    let cur = self.player.spu_delay_us();
                    self.player.set_spu_delay_us(cur + delta_ms * 1000);
                }
            }
            "key-subsync-reset" => { self.sync_bm.reset(); self.player.set_spu_delay_us(0); }
            "key-subtitle-text-scale-normal" => { self.settings.sub_text_scale = 100; self.reload_current_with_fx(ui, &[]); }
            "key-intf-show" => {
                if self.host.is_fullscreen() {
                    self.fsc_visible = !self.fsc_visible;
                    self.update_video_layout(ui);
                }
            }
            "key-intf-boss" => {
                self.player.set_pause(true);
                self.host.hide_parent();
            }
            "key-intf-popup-menu" => self.show_menu(ui, "context", 120.0, 120.0, st_rc, ui_weak),
            "key-viewpoint-fov-in" => { self.player.update_viewpoint(0.0, 0.0, 0.0, -5.0, false); }
            "key-viewpoint-fov-out" => { self.player.update_viewpoint(0.0, 0.0, 0.0, 5.0, false); }
            "key-zoom" => self.cycle_zoom(ui, true),
            "key-unzoom" => self.cycle_zoom(ui, false),
            "key-zoom-quarter" => self.set_zoom(ui, 0.25),
            "key-zoom-half" => self.set_zoom(ui, 0.5),
            "key-zoom-original" => self.set_zoom(ui, 1.0),
            "key-zoom-double" => self.set_zoom(ui, 2.0),
            "key-toggle-autoscale" => self.set_zoom(ui, 0.0),
            "key-incr-scalefactor" => {
                let next = (self.effective_scale(ui) * 1.25).min(10.0);
                self.set_zoom(ui, next);
            }
            "key-decr-scalefactor" => {
                let next = (self.effective_scale(ui) / 1.25).max(0.1);
                self.set_zoom(ui, next);
            }
            "key-audio-track" => {
                let tracks = self.player.audio_tracks();
                if let Some(pos) = tracks.iter().position(|t| t.id == self.player.audio_track()) {
                    let next = &tracks[(pos + 1) % tracks.len()];
                    self.player.set_audio_track(next.id);
                }
            }
            "key-subtitle-track" => {
                let tracks = self.player.spu_tracks();
                if let Some(pos) = tracks.iter().position(|t| t.id == self.player.spu_track()) {
                    let next = &tracks[(pos + 1) % tracks.len()];
                    self.player.set_spu_track(next.id);
                }
            }
            "key-subtitle-revtrack" => {
                let tracks = self.player.spu_tracks();
                if let Some(pos) = tracks.iter().position(|t| t.id == self.player.spu_track()) {
                    let prev = &tracks[(pos + tracks.len() - 1) % tracks.len()];
                    self.player.set_spu_track(prev.id);
                }
            }
            "key-subtitle-toggle" => {
                let cur = self.player.spu_track();
                if cur >= 0 { self.player.set_spu_track(-1); } else if let Some(t) = self.player.spu_tracks().into_iter().find(|t| t.id >= 0) { self.player.set_spu_track(t.id); }
            }
            "key-deinterlace" => {
                let next = if self.current_deinterlace.is_empty() { "auto" } else { "" };
                self.current_deinterlace = next.to_owned();
                let _ = self.player.set_deinterlace(if next.is_empty() { None } else { Some(next) });
            }
            "key-aspect-ratio" => {
                const RATIOS: &[&str] = &["", "16:9", "4:3", "1:1", "16:10", "2.21:1", "2.35:1", "2.39:1", "5:4"];
                let i = RATIOS.iter().position(|&r| r == self.current_aspect).unwrap_or(0);
                let next = RATIOS[(i + 1) % RATIOS.len()];
                self.current_aspect = next.to_owned();
                let _ = self.player.set_aspect_ratio(if next.is_empty() { None } else { Some(next) });
                self.update_video_info_ui(ui);
                ui.set_status_text(
                    if next.is_empty() { "Aspect ratio: Default".to_owned() } else { format!("Aspect ratio: {next}") }.into(),
                );
            }
            "key-crop" => {
                const CROPS: &[&str] = &["", "16:9", "4:3", "1:1", "16:10", "2.35:1", "2.39:1", "5:4"];
                let i = CROPS.iter().position(|&r| r == self.current_crop).unwrap_or(0);
                let next = CROPS[(i + 1) % CROPS.len()];
                self.current_crop = next.to_owned();
                let _ = self.player.set_crop_geometry(if next.is_empty() { None } else { Some(next) });
            }
            "key-program-sid-next" | "key-program-sid-prev" => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "program_sid", "Program SID");
            }
            _ => {}
        }
    }

    pub fn drain_all(&mut self, ui: &MainWindow, ui_weak: &slint::Weak<MainWindow>, st_rc: &Rc<std::cell::RefCell<AppState>>) {
        while let Ok(ev) = self.vlc_rx.try_recv() {
            self.event_count += 1;
            match ev {
                PlayerEvent::Opening => {
                    ui.set_status_text("Opening...".into());
                    ui.set_status_kind(2);
                    self.ended = false;
                    ui.set_playback_ended(false);
                    ui.set_playback_error(false);
                    ui.set_error_detail("".into());
                    if let Some(ref fsc) = self.fsc {
                        fsc.set_playback_ended(false);
                    }
                }
                PlayerEvent::Buffering(pct) => {
                    if pct < 99.9 {
                        let pct_i = pct.round() as i32;
                        if pct_i != self.last_buf_pct && !self.host.is_minimized() {
                            self.last_buf_pct = pct_i;
                            ui.set_status_text(format!("Buffering {pct_i}%").into());
                            ui.set_status_kind(2);
                        }
                    } else if self.last_buf_pct != -1 {
                        self.last_buf_pct = -1;
                        if self.player.is_playing() {
                            ui.set_status_text("Playing".into());
                            ui.set_status_kind(1);
                        }
                    }
                }
                PlayerEvent::Playing => {
                    self.ended = false;
                    ui.set_playback_ended(false);
                    ui.set_playback_error(false);
                    ui.set_error_detail("".into());
                    ui.set_is_playing(true);
                    ui.set_status_kind(1);
                    if let Some(ref fsc) = self.fsc {
                        fsc.set_is_playing(true);
                        fsc.set_playback_ended(false);
                    }
                    ui.set_status_text("Playing".into());
                    if let Some(ref th) = self.thumbs { th.update(self.playlist.items.len() > 1, true); }
                    self.refresh_chapters(ui);
                }
                PlayerEvent::Paused => {
                    ui.set_is_playing(false);
                    ui.set_status_kind(2);
                    if let Some(ref fsc) = self.fsc { fsc.set_is_playing(false); }
                    ui.set_status_text("Paused".into());
                    if let Some(ref th) = self.thumbs { th.update(self.playlist.items.len() > 1, false); }
                }
                PlayerEvent::Stopped => {
                    if !self.ended {
                        self.save_resume_if_applicable();
                        ui.set_playback_ended(false);
                        ui.set_ended_title("".into());
                        ui.set_status_text("Stopped".into());
                        ui.set_status_kind(0);
                        if let Some(ref fsc) = self.fsc {
                            fsc.set_playback_ended(false);
                        }
                    }
                    ui.set_is_playing(false);
                    ui.set_position(0.0);
                    ui.set_has_video(false);
                    ui.set_video_info_text("".into());
                    ui.set_time_text("00:00 / 00:00".into());
                    if let Some(ref fsc) = self.fsc {
                        fsc.set_is_playing(false);
                        fsc.set_position(0.0);
                        fsc.set_time_text("00:00 / 00:00".into());
                    }
                    self.has_vout = false;
                    self.time_ms = 0;
                    self.position = 0.0;
                    self.update_video_layout(ui);
                }
                PlayerEvent::EndReached => {
                    self.ended = true;
                    ui.set_is_playing(false);
                    if let Some(ref fsc) = self.fsc { fsc.set_is_playing(false); }
                    if !self.action_next(ui, false) {
                        if !self.had_media_activity && self.length_ms <= 0 {
                            self.error_count += 1;
                            self.has_vout = false;
                            let detail = self
                                .playlist
                                .current()
                                .map(|i| format!("{} appears corrupt, empty, or unsupported.", i.display_title()))
                                .unwrap_or_else(|| "The file appears corrupt, empty, or unsupported.".to_owned());
                            ui.set_has_video(false);
                            ui.set_video_info_text("".into());
                            ui.set_playback_ended(false);
                            ui.set_playback_error(true);
                            ui.set_error_detail(detail.into());
                            ui.set_status_text("Playback error (corrupt or unsupported media)".into());
                            ui.set_status_kind(3);
                            self.update_video_layout(ui);
                            continue;
                        }
                        if !self.active_mrl.is_empty() {
                            self.userdata.recents.set_resume_ms(&self.active_mrl, 0);
                        }
                        let title = self
                            .playlist
                            .current()
                            .map(|i| i.display_title())
                            .unwrap_or(self.current_title.as_str())
                            .to_owned();
                        self.has_vout = false;
                        ui.set_has_video(false);
                        ui.set_video_info_text("".into());
                        ui.set_playback_ended(true);
                        ui.set_ended_title(title.into());
                        ui.set_status_text("Finished — click Replay to watch again".into());
                        ui.set_status_kind(0);
                        if let Some(ref fsc) = self.fsc {
                            fsc.set_playback_ended(true);
                        }
                        if self.host.is_fullscreen() {
                            self.fsc_hide_timer.stop();
                            self.fsc_visible = true;
                        }
                        self.update_video_layout(ui);
                    }
                }
                PlayerEvent::EncounteredError => {
                    self.error_count += 1;
                    self.has_vout = false;
                    ui.set_is_playing(false);
                    ui.set_has_video(false);
                    ui.set_playback_ended(false);
                    ui.set_playback_error(true);
                    ui.set_error_detail("The file appears corrupt, empty, or unsupported.".into());
                    ui.set_status_kind(3);
                    if let Some(ref fsc) = self.fsc { fsc.set_is_playing(false); }
                    ui.set_status_text("Playback error (corrupt or unsupported media)".into());
                    self.update_video_layout(ui);
                }
                PlayerEvent::TimeChanged(ms) => {
                    self.time_ms = ms;
                    if ms > 0 {
                        self.had_media_activity = true;
                    }
                    if let Some(jump_a) = self.ab_loop.should_jump_to_a(ms) {
                        self.player.set_time_ms(jump_a);
                    }
                    let sec = ms / 1000;
                    let fs = self.host.is_fullscreen();
                    let hidden = self.host.is_minimized() || (fs && !self.fsc_visible);
                    if !hidden && sec != self.last_displayed_sec {
                        self.last_displayed_sec = sec;
                        let txt = format_time_label(ms, self.length_ms, self.show_remaining);
                        if fs {
                            if let Some(ref fsc) = self.fsc { fsc.set_time_text(txt.into()); }
                        } else {
                            ui.set_time_text(txt.into());
                        }
                    }
                }
                PlayerEvent::PositionChanged(pos) => {
                    self.position = pos;
                    let fs = self.host.is_fullscreen();
                    let hidden = self.host.is_minimized() || (fs && !self.fsc_visible);
                    if !hidden && (pos - self.last_ui_pos).abs() >= 0.0008 {
                        self.last_ui_pos = pos;
                        if fs {
                            if let Some(ref fsc) = self.fsc { fsc.set_position(pos); }
                        } else {
                            ui.set_position(pos);
                        }
                    }
                }
                PlayerEvent::LengthChanged(len) => {
                    self.length_ms = len;
                    if len > 0 {
                        self.had_media_activity = true;
                    }
                    let txt = format_time_label(self.time_ms, len, self.show_remaining);
                    ui.set_time_text(txt.clone().into());
                    if let Some(ref fsc) = self.fsc { fsc.set_time_text(txt.into()); }
                    if let Some(cur) = self.playlist.current_mut() {
                        cur.duration_ms = len;
                    }
                    self.refresh_playlist_ui(ui);
                    self.refresh_chapters(ui);
                }
                PlayerEvent::SeekableChanged(ok) => {
                    ui.set_is_seekable(ok);
                    if let Some(ref fsc) = self.fsc { fsc.set_is_seekable(ok); }
                }
                PlayerEvent::VoutChanged(count) => {
                    self.has_vout = count > 0;
                    if self.has_vout {
                        self.had_media_activity = true;
                    }
                    ui.set_has_video(self.has_vout);
                    self.update_video_info_ui(ui);
                    if self.has_vout
                        && self.settings.auto_resize_video
                        && !self.host.is_fullscreen()
                        && !self.host.is_maximized()
                        && !self.host.is_minimized()
                        && self.auto_resized_for_mrl != self.active_mrl
                        && let Some((vw, vh)) = self.player.get_video_size()
                        && vw > 0
                        && vh > 0
                    {
                        self.auto_resized_for_mrl = self.active_mrl.clone();
                        let scale = ui.window().scale_factor().max(0.5);
                        let chrome_h = ((26.0 + 74.0 + 22.0) * scale).round() as i32;
                        let chrome_w = if self.settings.window.playlist_visible { (288.0 * scale).round() as i32 } else { 0 };
                        let min_w = (760.0 * scale).round() as i32;
                        let max_w = (1440.0 * scale).round() as i32;
                        let min_h = (460.0 * scale).round() as i32;
                        let max_h = (900.0 * scale).round() as i32;
                        let target_w = (vw as i32).clamp(min_w, max_w) + chrome_w;
                        let target_h = (vh as i32).clamp(min_h, max_h) + chrome_h;
                        self.host.set_client_size(target_w, target_h);
                    }
                    self.update_video_layout(ui);
                }
                PlayerEvent::VolumeChanged(v) => {
                    let pct = (v * 100.0).clamp(0.0, self.settings.max_volume as f32);
                    ui.set_volume(pct);
                    if let Some(ref fsc) = self.fsc { fsc.set_volume(pct); }
                }
                PlayerEvent::Muted => {
                    ui.set_is_muted(true);
                    if let Some(ref fsc) = self.fsc { fsc.set_is_muted(true); }
                }
                PlayerEvent::Unmuted => {
                    ui.set_is_muted(false);
                    if let Some(ref fsc) = self.fsc { fsc.set_is_muted(false); }
                }
                PlayerEvent::TitleChanged(_) | PlayerEvent::ChapterChanged(_) => self.refresh_chapters(ui),
                PlayerEvent::PausableChanged(_)
                | PlayerEvent::EsAdded { .. }
                | PlayerEvent::EsDeleted { .. }
                | PlayerEvent::EsSelected { .. } => {}
            }
        }

        while let Ok(hev) = self.host_rx.try_recv() {
            match hev {
                HostEvent::Click => {
                    self.hide_menu(ui);
                    self.hide_speed_popup(ui);
                }
                HostEvent::DoubleClick => self.toggle_fullscreen(ui, ui_weak, st_rc),
                HostEvent::RightClick { x, y } => {
                    let scale = ui.window().scale_factor().max(0.5);
                    self.show_menu(ui, "context", x as f32 / scale, y as f32 / scale, st_rc, ui_weak);
                }
                HostEvent::MouseMove { .. } => {
                    if self.host.is_fullscreen() {
                        if !self.fsc_visible {
                            self.fsc_visible = true;
                            let txt = format_time_label(self.time_ms, self.length_ms, self.show_remaining);
                            if let Some(ref fsc) = self.fsc {
                                fsc.set_time_text(txt.into());
                                fsc.set_position(self.position);
                            }
                            self.last_displayed_sec = self.time_ms / 1000;
                            self.last_ui_pos = self.position;
                            self.update_video_layout(ui);
                        }
                        self.schedule_fsc_autohide(ui_weak, st_rc);
                    }
                }
                HostEvent::MouseWheel { delta, ctrl } => {
                    if ctrl {
                        let d = if delta > 0 { 10 } else { -10 };
                        self.settings.sub_text_scale = (self.settings.sub_text_scale + d).clamp(10, 500);
                        self.reload_current_with_fx(ui, &[]);
                    } else {
                        self.step_vol(if delta > 0 { 1 } else { -1 });
                    }
                }
                HostEvent::KeyDown { vk, ctrl, shift, alt } => {
                    self.dispatch_hotkey(ui, ui_weak, st_rc, vk, (ctrl, shift, alt));
                }
                HostEvent::AppCommand { cmd } => match cmd {
                    8 => if !self.settings.disable_volume_keys { self.player.toggle_mute(); },
                    9 => if !self.settings.disable_volume_keys { self.step_vol(-1); },
                    10 => if !self.settings.disable_volume_keys { self.step_vol(1); },
                    11 => { let _ = self.action_next(ui, true); },
                    12 => self.action_prev(ui),
                    13 => self.action_stop(ui),
                    14 => self.action_play_pause(ui),
                    27 => crate::dialogs::open_dialog(self, ui_weak, st_rc, "help", "Help"),
                    30 => self.pick_and_open_file(ui, false),
                    _ => {}
                },
                HostEvent::FilesDropped(paths) => {
                    for (i, p) in paths.iter().enumerate() {
                        self.open_path(ui, p, i > 0);
                    }
                }
                HostEvent::ThumbButton(id) => match id {
                    libvlc_safe::THUMB_BTN_PREV => self.action_prev(ui),
                    libvlc_safe::THUMB_BTN_PLAY_PAUSE => self.action_play_pause(ui),
                    libvlc_safe::THUMB_BTN_NEXT => { let _ = self.action_next(ui, true); },
                    _ => {}
                },
                HostEvent::TrayLeftClick | HostEvent::TrayDoubleClick => {
                    self.host.restore_and_focus();
                }
                HostEvent::TrayRightClick => {
                    self.host.restore_and_focus();
                    self.show_menu(ui, "context", 120.0, 120.0, st_rc, ui_weak);
                }
            }
        }

        while let Ok(entry) = self.log_rx.try_recv() {
            if self.logs.len() >= LOG_CAP {
                self.logs.pop_front();
            }
            self.logs.push_back(entry);
        }

        while let Ok(dev) = self.dialog_rx.try_recv() {
            self.handle_vlc_dialog_event(ui_weak, st_rc, dev);
        }

        while let Ok(msg) = self.ipc_rx.try_recv() {
            self.host.restore_and_focus();
            for line in msg.lines() {
                let p = PathBuf::from(line.trim());
                if p.exists() {
                    self.open_path(ui, &p, self.settings.playlist_enqueue);
                } else if line.contains("://") {
                    self.open_mrl(ui, line.trim(), &[], self.settings.playlist_enqueue);
                }
            }
        }

        if let Some(ref rx) = self.renderer_rx.clone() {
            while let Ok(rev) = rx.try_recv() {
                match rev {
                    RendererEvent::Added { name, raw_ptr, .. } => {
                        if let Some(item) = renderer_item_from_held_ptr(raw_ptr) {
                            self.discovered_renderers.retain(|(n, _)| n != &name);
                            self.discovered_renderers.push((name.clone(), item));
                            ui.set_status_text(format!("Found renderer: {name}").into());
                        }
                    }
                    RendererEvent::Deleted { name, .. } => {
                        self.discovered_renderers.retain(|(n, _)| n != &name);
                    }
                }
            }
        }
    }

    fn handle_vlc_dialog_event(
        &mut self,
        ui_weak: &slint::Weak<MainWindow>,
        st_rc: &Rc<std::cell::RefCell<AppState>>,
        ev: DialogEvent,
    ) {
        match ev {
            DialogEvent::Error { title, text } => {
                self.error_count += 1;
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "vlc_dialog", &title);
                if let Some(ref d) = self.dialog {
                    d.set_vlc_dlg_kind("error".into());
                    d.set_vlc_dlg_title(title.into());
                    d.set_vlc_dlg_text(text.into());
                    d.set_vlc_dlg_cancel("OK".into());
                    d.set_vlc_dlg_a1("".into());
                    d.set_vlc_dlg_a2("".into());
                }
                self.pending_vlc_dialog_id = 0;
                self.pending_vlc_dialog_kind = "error".to_owned();
            }
            DialogEvent::Login { id, title, text, default_username, .. } => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "vlc_dialog", &title);
                if let Some(ref d) = self.dialog {
                    d.set_vlc_dlg_kind("login".into());
                    d.set_vlc_dlg_title(title.into());
                    d.set_vlc_dlg_text(text.into());
                    d.set_vlc_dlg_user(default_username.into());
                    d.set_vlc_dlg_pass("".into());
                    d.set_vlc_dlg_cancel("Cancel".into());
                    d.set_vlc_dlg_a1("Login".into());
                    d.set_vlc_dlg_a2("".into());
                }
                self.pending_vlc_dialog_id = id;
                self.pending_vlc_dialog_kind = "login".to_owned();
            }
            DialogEvent::Question { id, title, text, cancel_label, action1_label, action2_label, .. } => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "vlc_dialog", &title);
                if let Some(ref d) = self.dialog {
                    d.set_vlc_dlg_kind("question".into());
                    d.set_vlc_dlg_title(title.into());
                    d.set_vlc_dlg_text(text.into());
                    d.set_vlc_dlg_cancel(cancel_label.into());
                    d.set_vlc_dlg_a1(action1_label.unwrap_or_default().into());
                    d.set_vlc_dlg_a2(action2_label.unwrap_or_default().into());
                }
                self.pending_vlc_dialog_id = id;
                self.pending_vlc_dialog_kind = "question".to_owned();
            }
            DialogEvent::Progress { id, title, text, position, cancel_label, .. } => {
                crate::dialogs::open_dialog(self, ui_weak, st_rc, "vlc_dialog", &title);
                if let Some(ref d) = self.dialog {
                    d.set_vlc_dlg_kind("progress".into());
                    d.set_vlc_dlg_title(title.into());
                    d.set_vlc_dlg_text(text.into());
                    d.set_vlc_dlg_progress(position);
                    d.set_vlc_dlg_cancel(cancel_label.unwrap_or_default().into());
                    d.set_vlc_dlg_a1("".into());
                    d.set_vlc_dlg_a2("".into());
                }
                self.pending_vlc_dialog_id = id;
                self.pending_vlc_dialog_kind = "progress".to_owned();
            }
            DialogEvent::UpdateProgress { position, text, .. } => {
                if let Some(ref d) = self.dialog {
                    d.set_vlc_dlg_progress(position);
                    d.set_vlc_dlg_text(text.into());
                }
            }
            DialogEvent::Cancel { id } => {
                VlcInstance::dialog_dismiss(id);
                if self.pending_vlc_dialog_id == id {
                    self.pending_vlc_dialog_id = 0;
                    if let Some(ref d) = self.dialog {
                        let _ = d.hide();
                    }
                }
            }
        }
    }

    pub fn format_filtered_logs(&self, filter: &str, max_level: i32) -> String {
        let q = filter.trim().to_lowercase();
        let mut out = String::new();
        for e in &self.logs {
            let lv = match e.level {
                LogLevel::Error => 0,
                LogLevel::Warning => 1,
                LogLevel::Notice => 2,
                LogLevel::Debug => 3,
            };
            if lv > max_level {
                continue;
            }
            if !q.is_empty()
                && !e.message.to_lowercase().contains(&q)
                && !e.module.to_lowercase().contains(&q)
            {
                continue;
            }
            let tag = match e.level {
                LogLevel::Error => "ERR",
                LogLevel::Warning => "WRN",
                LogLevel::Notice => "NTC",
                LogLevel::Debug => "DBG",
            };
            out.push_str(&format!("[{tag}] {}: {}\n", e.module, e.message));
        }
        out
    }

    pub fn all_profiles(&self) -> Vec<rustplay_core::sout::TranscodeProfile> {
        let mut v = builtin_profiles();
        v.extend(self.settings.custom_profiles.clone());
        v
    }

    pub fn restart_instance(&mut self, ui: &MainWindow) {
        self.save_resume_if_applicable();
        self.persist_all();
        self.player.stop();
        self.player.clear_hwnd();
        let args = build_libvlc_args(&self.settings);
        let Ok(new_inst) = VlcInstance::new(&args) else {
            ui.set_status_text("Failed to restart libVLC with new options".into());
            return;
        };
        let _ = new_inst.set_app_id("org.rustplay.player", "0.1.0", "");
        let _ = new_inst.set_user_agent("RustPlay/0.1.0", "RustPlay/0.1.0");
        let log_rx = new_inst.set_log_callback(512, {
            let w = Arc::clone(&self.wake_cb);
            move || w()
        });
        let dlg_rx = new_inst.set_dialog_callbacks(64, {
            let w = Arc::clone(&self.wake_cb);
            move || w()
        });
        let Ok(mut new_player) = MediaPlayer::new(&new_inst) else {
            ui.set_status_text("Failed to create MediaPlayer after restart".into());
            return;
        };
        let Ok(vlc_rx) = new_player.attach_events(512, {
            let w = Arc::clone(&self.wake_cb);
            move || w()
        }) else {
            return;
        };
        self.renderer_discoverers.clear();
        self.media_discoverer = None;
        self.player = new_player;
        self.instance = new_inst;
        self.vlc_rx = vlc_rx;
        self.log_rx = log_rx;
        self.dialog_rx = dlg_rx;
        self.reload_current_with_fx(ui, &[]);
        ui.set_status_text("Engine restarted with updated preferences".into());
    }

    pub fn list_modules_rows(&self) -> Vec<(String, String, String)> {
        let mut rows = Vec::new();
        for m in self.instance.audio_filters() {
            rows.push(("audio_filter".into(), m.name, m.long_name));
        }
        for m in self.instance.video_filters() {
            rows.push(("video_filter".into(), m.name, m.long_name));
        }
        for cat in [0u32, 1, 2, 3] {
            for d in self.instance.media_discoverers(cat) {
                rows.push(("media_disc".into(), d.name, d.long_name));
            }
        }
        for r in self.instance.renderer_discoverers() {
            rows.push(("renderer_disc".into(), r.name, r.long_name));
        }
        rows
    }

    pub fn copy_text(text: &str) -> bool {
        clipboard_set_text(text)
    }

    pub fn optical_drives() -> Vec<String> {
        list_optical_drives()
    }
}
