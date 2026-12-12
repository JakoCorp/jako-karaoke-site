//! Errors returned while taking a still frame.

use thiserror::Error;

/// Errors returned by [`still_frame`](crate::still_frame).
#[derive(Debug, Error)]
pub enum VideoError {
    /// `ffmpeg` could not be started, usually because it is not installed.
    #[error("could not run ffmpeg: {0}")]
    Unavailable(#[source] std::io::Error),
    /// Writing the video to a temporary file or reading the output failed.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// `ffmpeg` could not read a frame from the video.
    #[error("could not read video: {0}")]
    Decode(String),
    /// `ffmpeg` did not finish within the time limit.
    #[error("ffmpeg timed out")]
    TimedOut,
}
