pub mod error;
pub mod instance;
pub mod media;
pub mod player;
#[cfg(windows)]
pub mod win32_host;

pub use error::VlcError;
pub use instance::VlcInstance;
pub use media::Media;
pub use player::{MediaPlayer, PlayerEvent};
#[cfg(windows)]
pub use win32_host::{HostEvent, VideoHost};
