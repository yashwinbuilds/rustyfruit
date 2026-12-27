pub mod discoverer;
pub mod error;
pub mod instance;
pub mod media;
pub mod player;
pub mod vlm;
#[cfg(windows)]
pub mod win32_host;
#[cfg(windows)]
pub mod win32_platform;

pub use discoverer::{
    MediaDiscoverer, RendererDiscoverer, RendererEvent, RendererItem, media_library_items,
    renderer_item_from_held_ptr,
};
pub use error::VlcError;
pub use instance::{
    DialogEvent, DialogQuestionType, DiscovererInfo, LogEntry, LogLevel, ModuleDescription,
    RendererDiscovererInfo, VlcInstance,
};
pub use media::{Media, MediaStats, MediaTrackInfo, MetaKey, SubitemInfo, TrackKindInfo};
pub use player::{
    AdjustOption, AudioDeviceEntry, ChapterEntry, Equalizer, LogoOption, MarqueeOption,
    MediaPlayer, NavigateMode, PlayerEvent, TitleEntry, TrackEntry,
};
pub use vlm::Vlm;
#[cfg(windows)]
pub use win32_host::{
    HostEvent, THUMB_BTN_NEXT, THUMB_BTN_PLAY_PAUSE, THUMB_BTN_PREV, VideoHost,
};
#[cfg(windows)]
pub use win32_platform::{
    IpcServer, TaskbarThumbs, TrayIcon, add_to_recent_docs, clipboard_get_text, clipboard_set_text,
    ipc_send_to_existing, list_optical_drives, open_default_apps_settings,
    register_file_associations,
};
