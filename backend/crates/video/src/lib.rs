//! Still frames of video files, taken with the `ffmpeg` command line tool.

mod error;
mod frame;

pub use error::VideoError;
pub use frame::{is_available, still_frame};
