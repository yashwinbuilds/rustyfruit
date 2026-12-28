use std::cell::RefCell;
use std::rc::Rc;

use libvlc_safe::{
    Equalizer, Media, MetaKey, TrackKindInfo, VlcInstance, Vlm, open_default_apps_settings,
    register_file_associations,
};
use rustplay_core::all_options::builtin_core_options;
use rustplay_core::format::format_time_ms;
use rustplay_core::hotkeys::default_hotkeys;
use rustplay_core::i18n::Language;
use rustplay_core::mrl::{
    CaptureOpenRequest, DiscKind, DiscOpenRequest, build_capture_mrl_and_options,
    build_disc_mrl_and_options, build_open_more_options,
};
use rustplay_core::playback::{Bookmark, ContinuePlaybackMode};
use rustplay_core::settings::{AppSettings, ThemeMode, ToolbarLayout};
use rustplay_core::sout::{
    StreamTarget, TranscodeProfile, build_convert_sout, build_stream_sout,
};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app_state::AppState;
use crate::{
    AllOptRow, BookmarkRow, DialogWindow, EqBand, FilterToggle, HotkeyRow, MainWindow, SimpleRow,
};

const ALL_MAIN_TB: &[(&str, &str)] = &[
    ("open", "Open"),
    ("play_pause", "Play / Pause"),
    ("prev", "Previous"),
    ("stop", "Stop"),
    ("next", "Next"),
    ("fullscreen", "Fullscreen"),
    ("playlist", "Playlist"),
    ("ab_loop", "A→B Loop"),
    ("snapshot", "Snapshot"),
    ("record", "Record"),
];

const ALL_FSC_TB: &[(&str, &str)] = &[
    ("play_pause", "Play / Pause"),
    ("prev", "Previous"),
    ("stop", "Stop"),
    ("next", "Next"),
    ("exit_fullscreen", "Exit Fullscreen"),
];

const VIDEO_FILTER_KEYS: &[(&str, &str)] = &[
    ("sharpen", "Sharpen"),
    ("gradfun", "Gradfun"),
    ("grain", "Film Grain"),
    ("sepia", "Sepia"),
    ("invert", "Invert Colors"),
    ("posterize", "Posterize"),
    ("cartoon", "Cartoon"),
    ("mirror", "Mirror"),
    ("psychedelic", "Psychedelic"),
    ("ripple", "Ripple"),
    ("wave", "Wave"),
    ("anaglyph", "Anaglyph 3D"),
    ("motiondetect", "Motion Detect"),
    ("gaussianblur", "Gaussian Blur"),
    ("motionblur", "Motion Blur"),
    ("antiflicker", "Anti-flicker"),
    ("hqdn3d", "HQDN3D Denoise"),
    ("colorthres", "Color Threshold"),
    ("extract", "Extract RGB"),
    ("gradient", "Gradient"),
    ("transform", "Transform (90°/Flip)"),
    ("rotate", "Rotate"),
    ("puzzle", "Puzzle"),
    ("magnify", "Magnify / Interactive Zoom"),
    ("clone", "Clone Video"),
    ("wall", "Video Wall"),
    ("erase", "Erase Logo"),
];

fn set_video_filter(st: &mut AppState, key: &str, on: bool) {
    let fx = &mut st.settings.video_fx;
    match key {
        "sharpen" => fx.sharpen_enabled = on,
        "gradfun" => fx.gradfun_enabled = on,
        "grain" => fx.grain_enabled = on,
        "sepia" => fx.sepia_enabled = on,
        "invert" => fx.invert_enabled = on,
        "posterize" => fx.posterize_enabled = on,
        "cartoon" => fx.cartoon_enabled = on,
        "mirror" => fx.mirror_enabled = on,
        "psychedelic" => fx.psychedelic_enabled = on,
        "ripple" => fx.ripple_enabled = on,
        "wave" => fx.wave_enabled = on,
        "anaglyph" => fx.anaglyph_enabled = on,
        "motiondetect" => fx.motiondetect_enabled = on,
        "gaussianblur" => fx.gaussianblur_enabled = on,
        "motionblur" => fx.motionblur_enabled = on,
        "antiflicker" => fx.antiflicker_enabled = on,
        "hqdn3d" => fx.hqdn3d_enabled = on,
        "colorthres" => fx.colorthres_enabled = on,
        "extract" => fx.extract_enabled = on,
        "gradient" => fx.gradient_enabled = on,
        "transform" => fx.transform_enabled = on,
        "rotate" => fx.rotate_enabled = on,
        "puzzle" => fx.puzzle_enabled = on,
        "magnify" => fx.magnify_enabled = on,
        "clone" => fx.clone_enabled = on,
        "wall" => fx.wall_enabled = on,
        "erase" => fx.erase_enabled = on,
        _ => {}
    }
}

fn get_video_filter(st: &AppState, key: &str) -> bool {
    let fx = &st.settings.video_fx;
    match key {
        "sharpen" => fx.sharpen_enabled,
        "gradfun" => fx.gradfun_enabled,
        "grain" => fx.grain_enabled,
        "sepia" => fx.sepia_enabled,
        "invert" => fx.invert_enabled,
        "posterize" => fx.posterize_enabled,
        "cartoon" => fx.cartoon_enabled,
        "mirror" => fx.mirror_enabled,
        "psychedelic" => fx.psychedelic_enabled,
        "ripple" => fx.ripple_enabled,
        "wave" => fx.wave_enabled,
        "anaglyph" => fx.anaglyph_enabled,
        "motiondetect" => fx.motiondetect_enabled,
        "gaussianblur" => fx.gaussianblur_enabled,
        "motionblur" => fx.motionblur_enabled,
        "antiflicker" => fx.antiflicker_enabled,
        "hqdn3d" => fx.hqdn3d_enabled,
        "colorthres" => fx.colorthres_enabled,
        "extract" => fx.extract_enabled,
        "gradient" => fx.gradient_enabled,
        "transform" => fx.transform_enabled,
        "rotate" => fx.rotate_enabled,
        "puzzle" => fx.puzzle_enabled,
        "magnify" => fx.magnify_enabled,
        "clone" => fx.clone_enabled,
        "wall" => fx.wall_enabled,
        "erase" => fx.erase_enabled,
        _ => false,
    }
}

pub fn ensure_dialog(
    st: &mut AppState,
    ui_weak: &slint::Weak<MainWindow>,
    st_rc: &Rc<RefCell<AppState>>,
) {
    if st.dialog.is_some() {
        return;
    }
    let Ok(dlg) = DialogWindow::new() else {
        return;
    };
    let dark = matches!(st.settings.theme, ThemeMode::Dark);
    dlg.invoke_sync_palette(dark);
    libvlc_safe::VideoHost::set_window_titlebar_dark(&dlg.window().window_handle(), dark);

    let dw = dlg.as_weak();
    let sr = Rc::clone(st_rc);
    dlg.on_close_requested(move || {
        if let Ok(st) = sr.try_borrow() {
            st.instance.set_log_verbose_wake(false);
        }
        if let Some(d) = dw.upgrade() {
            let _ = d.hide();
        }
    });

    // --- Open Media ---
    let dw = dlg.as_weak();
    dlg.on_open_browse_file(move || {
        if let Some(p) = rfd::FileDialog::new().pick_file()
            && let Some(d) = dw.upgrade()
        {
            d.set_open_file_path(p.to_string_lossy().as_ref().into());
        }
    });
    let dw = dlg.as_weak();
    dlg.on_open_browse_sub(move || {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Subtitles", &["srt", "ass", "ssa", "sub", "vtt"])
            .pick_file()
            && let Some(d) = dw.upgrade()
        {
            d.set_open_sub_path(p.to_string_lossy().as_ref().into());
        }
    });
    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    let dw = dlg.as_weak();
    dlg.on_open_submit(move |tab, enqueue| {
        let (Some(u), Some(d)) = (uw.upgrade(), dw.upgrade()) else { return };
        let mut s = sr.borrow_mut();
        let more = build_open_more_options(
            d.get_open_caching_ms().max(0) as u32,
            d.get_open_start_s().parse().unwrap_or(0.0),
            d.get_open_stop_s().parse().unwrap_or(0.0),
            d.get_open_extra_opts().as_str(),
        );
        match tab {
            0 => {
                let p = d.get_open_file_path().to_string();
                let sub = d.get_open_sub_path().to_string();
                if !sub.trim().is_empty() {
                    s.pending_sub = Some(std::path::PathBuf::from(sub.trim()));
                }
                if !p.trim().is_empty() {
                    s.open_path(&u, std::path::Path::new(p.trim()), enqueue);
                }
            }
            1 => {
                let kind = match d.get_open_disc_kind() {
                    1 => DiscKind::Bluray,
                    2 => DiscKind::AudioCd,
                    3 => DiscKind::Vcd,
                    _ => DiscKind::Dvd,
                };
                let (mrl, mut opts) = build_disc_mrl_and_options(&DiscOpenRequest {
                    kind,
                    device: d.get_open_disc_device().to_string(),
                    no_menus: d.get_open_disc_no_menus(),
                    title: d.get_open_disc_title().parse().ok(),
                    chapter: d.get_open_disc_chapter().parse().ok(),
                    audio_track: None,
                    sub_track: None,
                });
                opts.extend(more);
                s.open_mrl(&u, &mrl, &opts, enqueue);
            }
            2 => {
                let url = d.get_open_net_url().to_string();
                if !url.trim().is_empty() {
                    s.settings.window.net_mrls.retain(|m| m != url.trim());
                    s.settings.window.net_mrls.insert(0, url.trim().to_owned());
                    s.settings.window.net_mrls.truncate(15);
                    s.open_mrl(&u, url.trim(), &more, enqueue);
                }
            }
            3 => {
                let (mrl, mut opts) = build_capture_mrl_and_options(&CaptureOpenRequest {
                    desktop: d.get_open_cap_desktop(),
                    video_device: d.get_open_cap_vdev().to_string(),
                    audio_device: d.get_open_cap_adev().to_string(),
                    video_size: d.get_open_cap_size().to_string(),
                    screen_fps: d.get_open_cap_fps() as f32,
                });
                opts.extend(more);
                s.open_mrl(&u, &mrl, &opts, enqueue);
            }
            _ => {}
        }
        let _ = d.hide();
    });

    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    let dw = dlg.as_weak();
    dlg.on_open_url_submit(move |enqueue| {
        let (Some(u), Some(d)) = (uw.upgrade(), dw.upgrade()) else { return };
        let url = d.get_open_net_url().to_string();
        if !url.trim().is_empty() {
            let mut s = sr.borrow_mut();
            let p = std::path::Path::new(url.trim());
            if p.exists() {
                s.open_path(&u, p, enqueue);
            } else {
                s.open_mrl(&u, url.trim(), &[], enqueue);
            }
        }
        let _ = d.hide();
    });

    // --- Go to Time ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_goto_apply(move || {
        if let Some(d) = dw.upgrade() {
            let ms = ((d.get_goto_h() as i64) * 3600 + (d.get_goto_m() as i64) * 60 + d.get_goto_s() as i64) * 1000;
            sr.borrow().player.set_time_ms(ms);
            let _ = d.hide();
        }
    });

    // --- Bookmarks ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_bm_create(move || {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        let ms = s.player.get_time_ms().max(0);
        let name = {
            let n = d.get_bm_new_name().to_string();
            if n.trim().is_empty() { format!("Bookmark @ {}", format_time_ms(ms)) } else { n }
        };
        let key = s.active_mrl.clone();
        s.userdata.bookmarks.entry(key).or_default().push(Bookmark::new(name, ms));
        s.persist_all();
        populate_bookmarks(&s, &d);
    });
    let sr = Rc::clone(st_rc);
    dlg.on_bm_jump(move |idx| {
        let s = sr.borrow();
        if let Some(bm) = s.userdata.bookmarks.get(&s.active_mrl).and_then(|l| l.get(idx as usize)) {
            s.player.set_time_ms(bm.time_ms);
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_bm_delete(move |idx| {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        let key = s.active_mrl.clone();
        if let Some(list) = s.userdata.bookmarks.get_mut(&key)
            && (idx as usize) < list.len()
        {
            list.remove(idx as usize);
            s.persist_all();
        }
        populate_bookmarks(&s, &d);
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_bm_clear(move || {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        let key = s.active_mrl.clone();
        s.userdata.bookmarks.remove(&key);
        s.persist_all();
        populate_bookmarks(&s, &d);
    });

    // --- Effects (EQ, Audio FX, Video Adjust/Overlays/27 Filters, Sync) ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_fx_eq_changed(move || {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        s.settings.audio_fx.eq_enabled = d.get_fx_eq_enabled();
        s.settings.audio_fx.eq_preamp = d.get_fx_eq_preamp();
        s.settings.audio_fx.eq_two_pass = d.get_fx_eq_2pass();
        if s.settings.audio_fx.eq_enabled {
            if let Ok(eq) = Equalizer::new() {
                eq.set_preamp(s.settings.audio_fx.eq_preamp);
                for (i, &db) in s.settings.audio_fx.eq_bands.iter().enumerate() {
                    eq.set_band_amp(i as u32, db);
                }
                s.player.set_equalizer(Some(&eq));
                s.equalizer = Some(eq);
            }
        } else {
            s.player.set_equalizer(None);
            s.equalizer = None;
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_fx_eq_preset_selected(move |idx| {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        if let Ok(eq) = Equalizer::from_preset(idx.max(0) as u32) {
            s.settings.audio_fx.eq_preset_index = idx;
            s.settings.audio_fx.eq_preamp = eq.preamp();
            d.set_fx_eq_preamp(eq.preamp());
            for (i, band) in s.settings.audio_fx.eq_bands.iter_mut().enumerate() {
                *band = eq.band_amp(i as u32);
            }
            if s.settings.audio_fx.eq_enabled {
                s.player.set_equalizer(Some(&eq));
            }
            s.equalizer = Some(eq);
            populate_eq_bands(&s, &d);
        }
    });
    let sr = Rc::clone(st_rc);
    dlg.on_fx_eq_band_changed(move |bi, val| {
        let mut s = sr.borrow_mut();
        if (bi as usize) < 10 {
            s.settings.audio_fx.eq_bands[bi as usize] = val;
            if let Some(ref eq) = s.equalizer {
                eq.set_band_amp(bi as u32, val);
                if s.settings.audio_fx.eq_enabled {
                    s.player.set_equalizer(Some(eq));
                }
            }
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_fx_adjust_changed(move || {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        s.settings.video_fx.adjust_enabled = d.get_fx_adjust_en();
        s.settings.video_fx.brightness = d.get_fx_brightness();
        s.settings.video_fx.contrast = d.get_fx_contrast();
        s.settings.video_fx.hue = d.get_fx_hue().round() as i32;
        s.settings.video_fx.saturation = d.get_fx_saturation();
        s.settings.video_fx.gamma = d.get_fx_gamma();
        s.apply_video_adjust();
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_fx_overlay_changed(move || {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        s.settings.video_fx.marquee_enabled = d.get_fx_marquee_en();
        s.settings.video_fx.marquee_text = d.get_fx_marquee_text().to_string();
        s.settings.video_fx.logo_enabled = d.get_fx_logo_en();
        s.settings.video_fx.logo_file = d.get_fx_logo_file().to_string();
        s.apply_marquee_and_logo();
    });
    let dw = dlg.as_weak();
    dlg.on_fx_browse_logo(move || {
        if let Some(p) = rfd::FileDialog::new()
            .add_filter("Images", &["png", "jpg", "jpeg"])
            .pick_file()
            && let Some(d) = dw.upgrade()
        {
            d.set_fx_logo_file(p.to_string_lossy().as_ref().into());
        }
    });
    let sr = Rc::clone(st_rc);
    dlg.on_fx_video_filter_toggled(move |key, on| {
        set_video_filter(&mut sr.borrow_mut(), key.as_str(), on);
    });
    let sr = Rc::clone(st_rc);
    dlg.on_fx_audio_delay_apply(move |ms| {
        sr.borrow().player.set_audio_delay_us(ms as i64 * 1000);
    });
    let sr = Rc::clone(st_rc);
    dlg.on_fx_sub_delay_apply(move |ms| {
        sr.borrow().player.set_spu_delay_us(ms as i64 * 1000);
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_fx_sync_action(move |act| {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        let cur = s.player.get_time_ms();
        match act.as_str() {
            "mark_audio" => {
                s.sync_bm.mark_audio(cur);
                d.set_fx_sync_status(format!("Audio marked at {}", format_time_ms(cur)).into());
            }
            "mark_sub" => {
                s.sync_bm.mark_sub(cur);
                d.set_fx_sync_status(format!("Subtitle marked at {}", format_time_ms(cur)).into());
            }
            "apply" => {
                if let Some(delta) = s.sync_bm.compute_sub_delay_delta_ms() {
                    let next = s.player.spu_delay_us() + delta * 1000;
                    s.player.set_spu_delay_us(next);
                    d.set_fx_sub_delay_ms((next / 1000) as i32);
                    d.set_fx_sync_status(format!("Applied {delta:+} ms offset").into());
                } else {
                    d.set_fx_sync_status("Mark both audio and subtitle first".into());
                }
            }
            _ => {
                s.sync_bm.reset();
                s.player.set_spu_delay_us(0);
                s.player.set_audio_delay_us(0);
                d.set_fx_audio_delay_ms(0);
                d.set_fx_sub_delay_ms(0);
                d.set_fx_sync_status("Sync reset".into());
            }
        }
    });
    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    let dw = dlg.as_weak();
    dlg.on_fx_apply_reload(move || {
        let (Some(u), Some(d)) = (uw.upgrade(), dw.upgrade()) else { return };
        let mut s = sr.borrow_mut();
        s.settings.audio_fx.compressor_enabled = d.get_fx_comp_en();
        s.settings.audio_fx.spatializer_enabled = d.get_fx_spat_en();
        s.settings.audio_fx.stereo_widen_enabled = d.get_fx_widen_en();
        s.settings.audio_fx.norm_enabled = d.get_fx_norm_en();
        s.settings.audio_fx.pitch_enabled = d.get_fx_pitch_en();
        s.settings.audio_fx.pitch_semitones = d.get_fx_pitch_semi();
        s.settings.sub_text_scale = d.get_fx_sub_scale();
        s.settings.sub_margin = d.get_fx_sub_margin();
        s.settings.audio_visual = d.get_fx_audio_visual().to_string();
        s.persist_all();
        s.reload_current_with_fx(&u, &[]);
        d.set_status_banner("Applied filters via reload at current timestamp.".into());
    });

    // --- Media Info ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_info_save_meta(move || {
        let Some(d) = dw.upgrade() else { return };
        let s = sr.borrow();
        if let Some(m) = s.player.current_media() {
            let _ = m.set_meta(MetaKey::Title, d.get_info_title().as_str());
            let _ = m.set_meta(MetaKey::Artist, d.get_info_artist().as_str());
            let _ = m.set_meta(MetaKey::Album, d.get_info_album().as_str());
            let _ = m.set_meta(MetaKey::Genre, d.get_info_genre().as_str());
            let _ = m.set_meta(MetaKey::Date, d.get_info_date().as_str());
            let _ = m.set_meta(MetaKey::Description, d.get_info_comment().as_str());
            let ok = m.save_meta();
            d.set_status_banner(if ok { "Metadata saved." } else { "Format does not support saving metadata." }.into());
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_info_refresh_stats(move || {
        if let Some(d) = dw.upgrade() {
            populate_mediainfo(&sr.borrow(), &d);
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_info_fingerprint(move || {
        let Some(d) = dw.upgrade() else { return };
        let s = sr.borrow();
        if s.active_mrl.is_empty() {
            d.set_info_fp_status("No active media to fingerprint.".into());
            return;
        }
        if let Ok(m) = Media::from_location(&s.instance, &s.active_mrl) {
            let _ = m.add_option(":sout=#chromaprint");
            let _ = m.add_option(":sout-chromaprint-duration=90");
            if s.settings.acoustid_api_key.trim().is_empty() {
                d.set_info_fp_status("Chromaprint pipeline prepared (:sout=#chromaprint). Add your AcoustID API key in Preferences -> Audio to enable remote AcoustID metadata lookup.".into());
            } else {
                d.set_info_fp_status("Chromaprint configured with user AcoustID key (see Messages log for plugin output).".into());
            }
        }
    });

    // --- Messages / Modules (Q-005 & Q-006 safe!) ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_msg_clear(move || {
        let Some(d) = dw.upgrade() else { return };
        sr.borrow_mut().logs.clear();
        d.set_msg_log_text("".into());
    });
    let dw = dlg.as_weak();
    dlg.on_msg_copy(move || {
        if let Some(d) = dw.upgrade() {
            let ok = AppState::copy_text(d.get_msg_log_text().as_str());
            d.set_status_banner(if ok { "Copied logs to clipboard." } else { "Clipboard busy." }.into());
        }
    });
    let dw = dlg.as_weak();
    dlg.on_msg_save(move || {
        if let Some(d) = dw.upgrade()
            && let Some(p) = rfd::FileDialog::new().add_filter("Text", &["txt"]).set_file_name("rustplay-log.txt").save_file()
        {
            let res = std::fs::write(&p, d.get_msg_log_text().as_str());
            d.set_status_banner(match res {
                Ok(()) => format!("Saved log to {}", p.display()),
                Err(e) => format!("Save failed: {e}"),
            }.into());
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_msg_filter_changed(move |flt| {
        if let Some(d) = dw.upgrade() {
            let txt = sr.borrow().format_filtered_logs(flt.as_str(), d.get_msg_verbosity());
            d.set_msg_log_text(txt.into());
        }
    });

    // --- Convert / Stream / Profiles / VLM ---
    let dw = dlg.as_weak();
    dlg.on_conv_browse_src(move || {
        if let Some(p) = rfd::FileDialog::new().pick_file()
            && let Some(d) = dw.upgrade()
        {
            d.set_conv_src(p.to_string_lossy().as_ref().into());
        }
    });
    let dw = dlg.as_weak();
    dlg.on_conv_browse_dst(move || {
        if let Some(p) = rfd::FileDialog::new().save_file()
            && let Some(d) = dw.upgrade()
        {
            d.set_conv_dst(p.to_string_lossy().as_ref().into());
        }
    });
    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    let dw = dlg.as_weak();
    dlg.on_conv_start(move || {
        let (Some(u), Some(d)) = (uw.upgrade(), dw.upgrade()) else { return };
        let mut s = sr.borrow_mut();
        let profiles = s.all_profiles();
        let Some(prof) = profiles.get(d.get_conv_profile_idx().max(0) as usize) else { return };
        let opts = build_convert_sout(
            prof,
            d.get_conv_dst().as_str(),
            d.get_conv_display(),
            d.get_conv_deinterlace(),
            d.get_conv_dump_raw(),
        );
        let src = d.get_conv_src().to_string();
        if !src.trim().is_empty() {
            let p = std::path::Path::new(src.trim());
            let mrl = if p.exists() { rustplay_core::format::path_to_file_uri(p) } else { src };
            s.open_mrl(&u, &mrl, &opts, false);
            d.set_status_banner("Conversion started.".into());
        }
    });
    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    let dw = dlg.as_weak();
    dlg.on_stream_start(move || {
        let (Some(u), Some(d)) = (uw.upgrade(), dw.upgrade()) else { return };
        let mut s = sr.borrow_mut();
        let profiles = s.all_profiles();
        let prof = profiles.get(d.get_conv_profile_idx().max(0) as usize);
        let port = d.get_stream_port().clamp(1, 65535) as u16;
        let host = d.get_stream_host().to_string();
        let path = d.get_stream_path().to_string();
        let target = match d.get_stream_proto() {
            1 => StreamTarget::Rtsp { port, path },
            2 => StreamTarget::Udp { host, port },
            3 => StreamTarget::RtpTs { host, port },
            4 => StreamTarget::Mmsh { port },
            5 => StreamTarget::Rist { host, port },
            6 => StreamTarget::File { path: host },
            _ => StreamTarget::Http { port, path },
        };
        let opts = build_stream_sout(prof, &[target], d.get_stream_display(), d.get_stream_all());
        d.set_stream_preview(opts.join(" ").into());
        let src = d.get_stream_src().to_string();
        if !src.trim().is_empty() {
            s.open_mrl(&u, src.trim(), &opts, false);
            d.set_status_banner("Stream started.".into());
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_prof_save(move || {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        let name = d.get_prof_name().to_string();
        if name.trim().is_empty() { return; }
        let p = TranscodeProfile {
            name: name.trim().to_owned(),
            mux: d.get_prof_mux().to_string(),
            video_enable: !d.get_prof_vcodec().is_empty(),
            video_codec: d.get_prof_vcodec().to_string(),
            video_bitrate: d.get_prof_vb().max(0) as u32,
            video_width: 0,
            video_height: 0,
            video_framerate: 0,
            audio_enable: !d.get_prof_acodec().is_empty(),
            audio_codec: d.get_prof_acodec().to_string(),
            audio_bitrate: d.get_prof_ab().max(0) as u32,
            audio_channels: 2,
            audio_samplerate: 44100,
            subtitle_enable: false,
            subtitle_codec: String::new(),
            custom_video: String::new(),
        };
        s.settings.custom_profiles.retain(|x| x.name != p.name);
        s.settings.custom_profiles.push(p);
        s.persist_all();
        populate_profiles(&s, &d);
        d.set_status_banner("Custom profile saved.".into());
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_prof_delete(move || {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        let name = d.get_prof_name().to_string();
        s.settings.custom_profiles.retain(|x| x.name != name);
        s.persist_all();
        populate_profiles(&s, &d);
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_vlm_action(move |act| {
        let Some(d) = dw.upgrade() else { return };
        let s = sr.borrow();
        let name = d.get_vlm_name().to_string();
        let res = match act.as_str() {
            "add" => {
                if d.get_vlm_vod() {
                    Vlm::add_vod(&s.instance, &name, d.get_vlm_input().as_str(), &[], true, None)
                } else {
                    Vlm::add_broadcast(&s.instance, &name, d.get_vlm_input().as_str(), d.get_vlm_output().as_str(), &[], true, d.get_vlm_loop())
                }
            }
            "play" => Vlm::play(&s.instance, &name),
            "pause" => Vlm::pause(&s.instance, &name),
            "stop" => Vlm::stop(&s.instance, &name),
            "del" => Vlm::del_media(&s.instance, &name),
            "show" => {
                let info = Vlm::show(&s.instance, &name).unwrap_or_else(|| "Not found".into());
                d.set_vlm_status(info.into());
                return;
            }
            _ => Ok(()),
        };
        d.set_vlm_status(match res {
            Ok(()) => format!("VLM '{act}' succeeded on '{name}'"),
            Err(e) => format!("VLM '{act}' failed: {e}"),
        }.into());
    });

    // --- Podcasts / Toolbar / Program SID ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_pod_add(move || {
        let Some(d) = dw.upgrade() else { return };
        let u = d.get_pod_new_url().to_string();
        if !u.trim().is_empty() {
            let mut s = sr.borrow_mut();
            s.settings.podcast_urls.push(u.trim().to_owned());
            s.persist_all();
            let list: Vec<slint::SharedString> = s.settings.podcast_urls.iter().map(|x| x.into()).collect();
            d.set_pod_urls(ModelRc::new(VecModel::from(list)));
            d.set_pod_new_url("".into());
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_pod_remove(move |idx| {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        if (idx as usize) < s.settings.podcast_urls.len() {
            s.settings.podcast_urls.remove(idx as usize);
            s.persist_all();
            let list: Vec<slint::SharedString> = s.settings.podcast_urls.iter().map(|x| x.into()).collect();
            d.set_pod_urls(ModelRc::new(VecModel::from(list)));
        }
    });
    let sr = Rc::clone(st_rc);
    dlg.on_tb_toggle(move |bar, key, on| {
        let mut s = sr.borrow_mut();
        let target = if bar == "fsc" { &mut s.settings.toolbar.fsc_buttons } else { &mut s.settings.toolbar.main_buttons };
        if on {
            if !target.iter().any(|x| x == key.as_str()) { target.push(key.to_string()); }
        } else {
            target.retain(|x| x != key.as_str());
        }
        s.persist_all();
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_tb_reset(move || {
        if let Some(d) = dw.upgrade() {
            let mut s = sr.borrow_mut();
            s.settings.toolbar = ToolbarLayout::default();
            s.persist_all();
            populate_toolbar(&s, &d);
        }
    });
    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    let dw = dlg.as_weak();
    dlg.on_prog_sid_apply(move || {
        let (Some(u), Some(d)) = (uw.upgrade(), dw.upgrade()) else { return };
        let mut s = sr.borrow_mut();
        let sid = d.get_prog_sid_value().max(0) as u32;
        s.current_program_sid = if sid == 0 { None } else { Some(sid) };
        s.reload_current_with_fx(&u, &[]);
        let _ = d.hide();
    });

    // --- Preferences ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_pref_hotkey_set(move |action, bind| {
        let mut s = sr.borrow_mut();
        if let Some(h) = s.settings.hotkeys.iter_mut().find(|h| h.action == action.as_str()) {
            h.binding = bind.to_string();
        }
        if let Some(d) = dw.upgrade() {
            let conflicts = rustplay_core::hotkeys::detect_conflicts(&s.settings.hotkeys);
            if let Some((k, a, b)) = conflicts.first() {
                d.set_status_banner(format!("Hotkey conflict on {k}: {a} vs {b}").into());
            } else {
                d.set_status_banner("".into());
            }
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_pref_opt_set(move |k, v| {
        let mut s = sr.borrow_mut();
        let key = k.trim().trim_start_matches('-').to_owned();
        if !key.is_empty() {
            if v.is_empty() {
                s.settings.extra_vlc_options.remove(&key);
            } else {
                s.settings.extra_vlc_options.insert(key, v.to_string());
            }
            if let Some(d) = dw.upgrade() {
                populate_all_opts(&s, &d);
            }
        }
    });
    let dw = dlg.as_weak();
    dlg.on_pref_browse_snap(move || {
        if let Some(p) = rfd::FileDialog::new().pick_folder()
            && let Some(d) = dw.upgrade()
        {
            d.set_pref_snap_dir(p.to_string_lossy().as_ref().into());
        }
    });
    let dw = dlg.as_weak();
    dlg.on_pref_browse_record(move || {
        if let Some(p) = rfd::FileDialog::new().pick_folder()
            && let Some(d) = dw.upgrade()
        {
            d.set_pref_record_dir(p.to_string_lossy().as_ref().into());
        }
    });
    let dw = dlg.as_weak();
    dlg.on_pref_register_assoc(move || {
        if let Some(d) = dw.upgrade()
            && let Ok(exe) = std::env::current_exe()
        {
            const EXTS: &[&str] = &[
                "mp4", "m4v", "mkv", "avi", "mov", "wmv", "flv", "webm", "mpg", "mpeg",
                "ts", "m2ts", "mts", "3gp", "ogv", "vob",
                "mp3", "m4a", "aac", "flac", "wav", "ogg", "opus", "wma",
                "m3u", "m3u8", "xspf", "pls",
            ];
            match register_file_associations(&exe, EXTS) {
                Ok(n) => d.set_status_banner(format!("Registered {n} HKCU RustPlay.* file associations.").into()),
                Err(e) => d.set_status_banner(format!("Association failed: {e}").into()),
            }
        }
    });
    dlg.on_pref_open_default_apps(open_default_apps_settings);
    let sr = Rc::clone(st_rc);
    let uw = ui_weak.clone();
    let dw = dlg.as_weak();
    dlg.on_pref_save(move || {
        let (Some(u), Some(d)) = (uw.upgrade(), dw.upgrade()) else { return };
        let mut s = sr.borrow_mut();
        s.settings.theme = if d.get_pref_dark() { ThemeMode::Dark } else { ThemeMode::Light };
        if let Some(lang) = Language::all().get(d.get_pref_lang_idx().max(0) as usize) {
            s.settings.language = *lang;
        }
        s.settings.auto_resize_video = d.get_pref_auto_resize();
        s.settings.show_fsc = d.get_pref_show_fsc();
        s.settings.systray_enabled = d.get_pref_systray();
        s.settings.close_to_tray = d.get_pref_close_to_tray();
        s.settings.pause_minimized = d.get_pref_pause_min();
        s.settings.one_instance = d.get_pref_one_instance();
        s.settings.playlist_enqueue = d.get_pref_playlist_enqueue();
        s.settings.recent_enabled = d.get_pref_recent_enabled();
        s.settings.recent_filter_regex = d.get_pref_recent_filter().to_string();
        s.settings.continue_mode = match d.get_pref_continue_mode() {
            0 => ContinuePlaybackMode::Never,
            2 => ContinuePlaybackMode::Always,
            _ => ContinuePlaybackMode::Ask,
        };
        s.settings.max_volume = d.get_pref_max_vol().clamp(60, 300);
        s.settings.remember_volume = d.get_pref_remember_vol();
        s.settings.metadata_network_access = d.get_pref_meta_net();
        s.settings.aout_module = d.get_pref_aout().to_string();
        s.settings.spdif = d.get_pref_spdif();
        s.settings.audio_time_stretch = d.get_pref_time_stretch();
        s.settings.audio_language = d.get_pref_audio_lang().to_string();
        s.settings.lastfm_enabled = d.get_pref_lastfm_en();
        s.settings.lastfm_username = d.get_pref_lastfm_user().to_string();
        s.settings.lastfm_password = d.get_pref_lastfm_pass().to_string();
        s.settings.acoustid_api_key = d.get_pref_acoustid_key().to_string();
        s.settings.vout_module = d.get_pref_vout().to_string();
        s.settings.start_fullscreen = d.get_pref_start_fs();
        s.settings.snapshot_dir = d.get_pref_snap_dir().to_string();
        s.settings.snapshot_prefix = d.get_pref_snap_prefix().to_string();
        s.settings.snapshot_format = d.get_pref_snap_fmt().to_string();
        s.settings.osd_enabled = d.get_pref_osd();
        s.settings.spu_enabled = d.get_pref_spu();
        s.settings.sub_language = d.get_pref_sub_lang().to_string();
        s.settings.sub_encoding = d.get_pref_sub_enc().to_string();
        s.settings.sub_font = d.get_pref_sub_font().to_string();
        s.settings.sub_font_size = d.get_pref_sub_size();
        s.settings.default_dvd_device = d.get_pref_dvd_dev().to_string();
        s.settings.record_dir = d.get_pref_record_dir().to_string();
        s.settings.http_proxy = d.get_pref_proxy().to_string();
        s.settings.rtsp_tcp = d.get_pref_rtsp_tcp();
        s.settings.avcodec_hw = d.get_pref_hw().to_string();
        s.settings.low_end_mode = d.get_pref_low_end();
        s.settings.file_caching_ms = d.get_pref_file_cache().max(0) as u32;
        s.settings.network_caching_ms = d.get_pref_net_cache().max(0) as u32;
        s.settings.disable_volume_keys = d.get_pref_disable_vol_keys();
        s.apply_i18n_and_theme(&u);
        s.restart_instance(&u);
        let _ = d.hide();
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_pref_reset(move || {
        if let Some(d) = dw.upgrade() {
            let mut s = sr.borrow_mut();
            s.settings = AppSettings::default();
            s.persist_all();
            populate_prefs(&s, &d);
            d.set_status_banner("Preferences reset to defaults.".into());
        }
    });

    // --- First-run privacy & libVLC Dialog ---
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_firstrun_accept(move || {
        if let Some(d) = dw.upgrade() {
            let mut s = sr.borrow_mut();
            s.settings.first_run_done = true;
            s.settings.metadata_network_access = d.get_firstrun_meta_net();
            s.persist_all();
            let _ = d.hide();
        }
    });
    let sr = Rc::clone(st_rc);
    let dw = dlg.as_weak();
    dlg.on_vlc_dlg_submit(move |action| {
        let Some(d) = dw.upgrade() else { return };
        let mut s = sr.borrow_mut();
        let id = s.pending_vlc_dialog_id;
        if id != 0 {
            if action == 0 {
                VlcInstance::dialog_dismiss(id);
            } else if s.pending_vlc_dialog_kind == "login" {
                let _ = VlcInstance::dialog_post_login(id, d.get_vlc_dlg_user().as_str(), d.get_vlc_dlg_pass().as_str(), d.get_vlc_dlg_store());
            } else {
                let _ = VlcInstance::dialog_post_action(id, action);
            }
            s.pending_vlc_dialog_id = 0;
        }
        let _ = d.hide();
    });

    st.dialog = Some(dlg);
}

pub fn open_dialog(
    st: &mut AppState,
    ui_weak: &slint::Weak<MainWindow>,
    st_rc: &Rc<RefCell<AppState>>,
    kind: &str,
    title: &str,
) {
    ensure_dialog(st, ui_weak, st_rc);
    let dark = matches!(st.settings.theme, ThemeMode::Dark);
    let Some(ref d) = st.dialog else { return };
    d.invoke_sync_palette(dark);
    d.set_active_dialog(kind.into());
    d.set_dialog_title(format!("{title} — RustPlay").into());
    d.set_status_banner("".into());
    libvlc_safe::VideoHost::set_window_titlebar_dark(&d.window().window_handle(), dark);
    st.instance.set_log_verbose_wake(kind == "messages");
    match kind {
        "open" => {
            let drives = AppState::optical_drives();
            if let Some(first) = drives.first() {
                d.set_open_disc_device(first.into());
            }
            d.set_optical_drives(ModelRc::new(VecModel::from(
                drives.into_iter().map(|s| s.into()).collect::<Vec<slint::SharedString>>(),
            )));
            d.set_open_caching_ms(st.settings.file_caching_ms as i32);
        }
        "goto_time" => {
            let secs = (st.player.get_time_ms().max(0)) / 1000;
            d.set_goto_h((secs / 3600) as i32);
            d.set_goto_m(((secs % 3600) / 60) as i32);
            d.set_goto_s((secs % 60) as i32);
        }
        "bookmarks" => populate_bookmarks(st, d),
        "effects" => populate_effects(st, d),
        "mediainfo" => populate_mediainfo(st, d),
        "messages" => {
            d.set_msg_log_text(st.format_filtered_logs("", d.get_msg_verbosity()).into());
            let rows: Vec<SimpleRow> = st
                .list_modules_rows()
                .into_iter()
                .map(|(c1, c2, c3)| SimpleRow { col1: c1.into(), col2: c2.into(), col3: c3.into() })
                .collect();
            d.set_modules_rows(ModelRc::new(VecModel::from(rows)));
        }
        "convert" | "stream" | "profile_editor" => {
            populate_profiles(st, d);
            d.set_conv_src(st.active_mrl.clone().into());
            d.set_stream_src(st.active_mrl.clone().into());
        }
        "podcasts" => {
            let list: Vec<slint::SharedString> = st.settings.podcast_urls.iter().map(|x| x.into()).collect();
            d.set_pod_urls(ModelRc::new(VecModel::from(list)));
        }
        "toolbar_editor" => populate_toolbar(st, d),
        "prefs" => populate_prefs(st, d),
        "firstrun" => d.set_firstrun_meta_net(st.settings.metadata_network_access),
        "help" => {
            d.set_help_version_text(
                format!(
                    "RustPlay 0.1.0  |  libVLC {}  |  {} ({})",
                    VlcInstance::version(),
                    VlcInstance::compiler(),
                    VlcInstance::changeset()
                )
                .into(),
            );
        }
        _ => {}
    }
    let _ = d.show();
    libvlc_safe::VideoHost::set_window_titlebar_dark(&d.window().window_handle(), dark);
    let _ = st.host.attach_owned_dialog(&d.window().window_handle());
}

fn populate_bookmarks(st: &AppState, d: &DialogWindow) {
    let rows: Vec<BookmarkRow> = st
        .userdata
        .bookmarks
        .get(&st.active_mrl)
        .map(|l| {
            l.iter()
                .map(|b| BookmarkRow {
                    name: b.name.clone().into(),
                    time_text: format_time_ms(b.time_ms).into(),
                    bytes_text: b.bytes_display.clone().into(),
                    time_ms: b.time_ms as i32,
                })
                .collect()
        })
        .unwrap_or_default();
    d.set_bookmarks(ModelRc::new(VecModel::from(rows)));
}

fn populate_eq_bands(st: &AppState, d: &DialogWindow) {
    let count = Equalizer::band_count().min(10);
    let bands: Vec<EqBand> = (0..count)
        .map(|i| EqBand {
            freq_label: format!("{:.0} Hz", Equalizer::band_frequency(i)).into(),
            value: st.settings.audio_fx.eq_bands[i as usize],
        })
        .collect();
    d.set_fx_eq_bands(ModelRc::new(VecModel::from(bands)));
}

fn populate_effects(st: &AppState, d: &DialogWindow) {
    let pcount = Equalizer::preset_count();
    let names: Vec<slint::SharedString> = (0..pcount)
        .filter_map(Equalizer::preset_name)
        .map(|n| n.into())
        .collect();
    d.set_fx_eq_preset_names(ModelRc::new(VecModel::from(names)));
    d.set_fx_eq_enabled(st.settings.audio_fx.eq_enabled);
    d.set_fx_eq_preset(st.settings.audio_fx.eq_preset_index);
    d.set_fx_eq_preamp(st.settings.audio_fx.eq_preamp);
    d.set_fx_eq_2pass(st.settings.audio_fx.eq_two_pass);
    populate_eq_bands(st, d);
    d.set_fx_comp_en(st.settings.audio_fx.compressor_enabled);
    d.set_fx_spat_en(st.settings.audio_fx.spatializer_enabled);
    d.set_fx_widen_en(st.settings.audio_fx.stereo_widen_enabled);
    d.set_fx_norm_en(st.settings.audio_fx.norm_enabled);
    d.set_fx_pitch_en(st.settings.audio_fx.pitch_enabled);
    d.set_fx_pitch_semi(st.settings.audio_fx.pitch_semitones);
    d.set_fx_adjust_en(st.settings.video_fx.adjust_enabled);
    d.set_fx_brightness(st.settings.video_fx.brightness);
    d.set_fx_contrast(st.settings.video_fx.contrast);
    d.set_fx_hue(st.settings.video_fx.hue as f32);
    d.set_fx_saturation(st.settings.video_fx.saturation);
    d.set_fx_gamma(st.settings.video_fx.gamma);
    d.set_fx_marquee_en(st.settings.video_fx.marquee_enabled);
    d.set_fx_marquee_text(st.settings.video_fx.marquee_text.clone().into());
    d.set_fx_logo_en(st.settings.video_fx.logo_enabled);
    d.set_fx_logo_file(st.settings.video_fx.logo_file.clone().into());
    let vf: Vec<FilterToggle> = VIDEO_FILTER_KEYS
        .iter()
        .map(|&(k, lbl)| FilterToggle {
            key: k.into(),
            label: lbl.into(),
            enabled: get_video_filter(st, k),
        })
        .collect();
    d.set_fx_video_filters(ModelRc::new(VecModel::from(vf)));
    d.set_fx_audio_delay_ms((st.player.audio_delay_us() / 1000) as i32);
    d.set_fx_sub_delay_ms((st.player.spu_delay_us() / 1000) as i32);
    d.set_fx_sub_scale(st.settings.sub_text_scale);
    d.set_fx_sub_margin(st.settings.sub_margin);
    d.set_fx_audio_visual(st.settings.audio_visual.clone().into());
}

fn populate_mediainfo(st: &AppState, d: &DialogWindow) {
    d.set_info_location(st.active_mrl.clone().into());
    if let Some(m) = st.player.current_media() {
        let _ = m.parse_async(st.settings.metadata_network_access, st.settings.metadata_network_access, 2000);
        d.set_info_title(m.meta(MetaKey::Title).unwrap_or_default().into());
        d.set_info_artist(m.meta(MetaKey::Artist).unwrap_or_default().into());
        d.set_info_album(m.meta(MetaKey::Album).unwrap_or_default().into());
        d.set_info_genre(m.meta(MetaKey::Genre).unwrap_or_default().into());
        d.set_info_date(m.meta(MetaKey::Date).unwrap_or_default().into());
        d.set_info_comment(m.meta(MetaKey::Description).unwrap_or_default().into());
        let codecs: Vec<SimpleRow> = m
            .tracks()
            .into_iter()
            .map(|t| {
                let extra = match t.detail {
                    TrackKindInfo::Audio { channels, rate } => format!("Audio | {channels} ch | {rate} Hz"),
                    TrackKindInfo::Video { width, height, fps_num, fps_den, .. } => {
                        let fps = if fps_den > 0 { format!("{:.2} fps", fps_num as f32 / fps_den as f32) } else { "".into() };
                        format!("Video | {width}x{height} {fps}")
                    }
                    TrackKindInfo::Subtitle { encoding } => format!("Subtitle | {encoding}"),
                    TrackKindInfo::Unknown => "Unknown".into(),
                };
                SimpleRow {
                    col1: format!("Stream {}: {} ({})", t.id, t.codec_name, t.fourcc).into(),
                    col2: extra.into(),
                    col3: format!("lang={} {} bps", t.language, t.bitrate).into(),
                }
            })
            .collect();
        d.set_info_codecs(ModelRc::new(VecModel::from(codecs)));
        if let Some(s) = m.stats() {
            d.set_info_stats_text(
                format!(
                    "Input read: {} bytes  ({:.1} kb/s)\nDemux read: {} bytes  ({:.1} kb/s)  corrupted={} discontinuity={}\nDecoded video: {}  displayed={} lost={}\nDecoded audio: {}  played={} lost={}\nStream sent: {} packets, {} bytes ({:.1} kb/s)",
                    s.read_bytes, s.input_bitrate * 8000.0,
                    s.demux_read_bytes, s.demux_bitrate * 8000.0, s.demux_corrupted, s.demux_discontinuity,
                    s.decoded_video, s.displayed_pictures, s.lost_pictures,
                    s.decoded_audio, s.played_abuffers, s.lost_abuffers,
                    s.sent_packets, s.sent_bytes, s.send_bitrate * 8000.0
                )
                .into(),
            );
        } else {
            d.set_info_stats_text("No active playback statistics.".into());
        }
    }
}

fn populate_profiles(st: &AppState, d: &DialogWindow) {
    let names: Vec<slint::SharedString> = st.all_profiles().into_iter().map(|p| p.name.into()).collect();
    d.set_profile_names(ModelRc::new(VecModel::from(names)));
}

fn populate_toolbar(st: &AppState, d: &DialogWindow) {
    let m: Vec<FilterToggle> = ALL_MAIN_TB
        .iter()
        .map(|&(k, lbl)| FilterToggle {
            key: k.into(),
            label: lbl.into(),
            enabled: st.settings.toolbar.main_buttons.iter().any(|x| x == k),
        })
        .collect();
    let f: Vec<FilterToggle> = ALL_FSC_TB
        .iter()
        .map(|&(k, lbl)| FilterToggle {
            key: k.into(),
            label: lbl.into(),
            enabled: st.settings.toolbar.fsc_buttons.iter().any(|x| x == k),
        })
        .collect();
    d.set_tb_main_items(ModelRc::new(VecModel::from(m)));
    d.set_tb_fsc_items(ModelRc::new(VecModel::from(f)));
}

fn populate_prefs(st: &AppState, d: &DialogWindow) {
    let langs: Vec<slint::SharedString> = Language::all().iter().map(|l| l.display_name().into()).collect();
    d.set_pref_lang_names(ModelRc::new(VecModel::from(langs)));
    d.set_pref_lang_idx(Language::all().iter().position(|&l| l == st.settings.language).unwrap_or(0) as i32);
    d.set_pref_dark(matches!(st.settings.theme, ThemeMode::Dark));
    d.set_pref_auto_resize(st.settings.auto_resize_video);
    d.set_pref_show_fsc(st.settings.show_fsc);
    d.set_pref_systray(st.settings.systray_enabled);
    d.set_pref_close_to_tray(st.settings.close_to_tray);
    d.set_pref_pause_min(st.settings.pause_minimized);
    d.set_pref_one_instance(st.settings.one_instance);
    d.set_pref_playlist_enqueue(st.settings.playlist_enqueue);
    d.set_pref_recent_enabled(st.settings.recent_enabled);
    d.set_pref_recent_filter(st.settings.recent_filter_regex.clone().into());
    d.set_pref_continue_mode(match st.settings.continue_mode {
        ContinuePlaybackMode::Never => 0,
        ContinuePlaybackMode::Ask => 1,
        ContinuePlaybackMode::Always => 2,
    });
    d.set_pref_max_vol(st.settings.max_volume);
    d.set_pref_remember_vol(st.settings.remember_volume);
    d.set_pref_meta_net(st.settings.metadata_network_access);
    d.set_pref_aout(st.settings.aout_module.clone().into());
    d.set_pref_spdif(st.settings.spdif);
    d.set_pref_time_stretch(st.settings.audio_time_stretch);
    d.set_pref_audio_lang(st.settings.audio_language.clone().into());
    d.set_pref_lastfm_en(st.settings.lastfm_enabled);
    d.set_pref_lastfm_user(st.settings.lastfm_username.clone().into());
    d.set_pref_lastfm_pass(st.settings.lastfm_password.clone().into());
    d.set_pref_acoustid_key(st.settings.acoustid_api_key.clone().into());
    d.set_pref_vout(st.settings.vout_module.clone().into());
    d.set_pref_start_fs(st.settings.start_fullscreen);
    d.set_pref_snap_dir(st.settings.snapshot_dir.clone().into());
    d.set_pref_snap_prefix(st.settings.snapshot_prefix.clone().into());
    d.set_pref_snap_fmt(st.settings.snapshot_format.clone().into());
    d.set_pref_osd(st.settings.osd_enabled);
    d.set_pref_spu(st.settings.spu_enabled);
    d.set_pref_sub_lang(st.settings.sub_language.clone().into());
    d.set_pref_sub_enc(st.settings.sub_encoding.clone().into());
    d.set_pref_sub_font(st.settings.sub_font.clone().into());
    d.set_pref_sub_size(st.settings.sub_font_size);
    d.set_pref_dvd_dev(st.settings.default_dvd_device.clone().into());
    d.set_pref_record_dir(st.settings.record_dir.clone().into());
    d.set_pref_proxy(st.settings.http_proxy.clone().into());
    d.set_pref_rtsp_tcp(st.settings.rtsp_tcp);
    d.set_pref_hw(st.settings.avcodec_hw.clone().into());
    d.set_pref_low_end(st.settings.low_end_mode);
    d.set_pref_file_cache(st.settings.file_caching_ms as i32);
    d.set_pref_net_cache(st.settings.network_caching_ms as i32);
    d.set_pref_disable_vol_keys(st.settings.disable_volume_keys);

    let hk_src = if st.settings.hotkeys.is_empty() { default_hotkeys() } else { st.settings.hotkeys.clone() };
    let hk_rows: Vec<HotkeyRow> = hk_src
        .into_iter()
        .map(|h| HotkeyRow {
            action: h.action.into(),
            description: h.description.into(),
            binding: h.binding.into(),
        })
        .collect();
    d.set_pref_hotkeys(ModelRc::new(VecModel::from(hk_rows)));
    populate_all_opts(st, d);
}

fn populate_all_opts(st: &AppState, d: &DialogWindow) {
    let rows: Vec<AllOptRow> = builtin_core_options()
        .into_iter()
        .map(|o| {
            let val = st.settings.extra_vlc_options.get(&o.name).cloned().unwrap_or_default();
            AllOptRow {
                category: o.category.into(),
                name: o.name.into(),
                kind: o.kind.into(),
                default_val: o.default_value.into(),
                value: val.into(),
                description: o.description.into(),
            }
        })
        .collect();
    d.set_pref_all_opts(ModelRc::new(VecModel::from(rows)));
}
