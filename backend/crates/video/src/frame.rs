//! Running `ffmpeg` to take a still frame.

use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use crate::error::VideoError;

/// Longest a single `ffmpeg` run may take.
const TIMEOUT: Duration = Duration::from_secs(60);

/// Returns whether `ffmpeg` can be run.
pub async fn is_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|status| status.success())
}

/// Returns a representative frame of a video as PNG bytes, as displayed and scaled down to fit
/// within `max_edge` on both sides. Black or faded openings are skipped.
///
/// # Errors
///
/// Returns [`VideoError::Unavailable`] when `ffmpeg` cannot be run, [`VideoError::Decode`] when
/// it cannot read a frame, and [`VideoError::TimedOut`] when it takes too long.
pub async fn still_frame(video: &[u8], max_edge: u32) -> Result<Vec<u8>, VideoError> {
    // Many MP4 files can only be read with seeking.
    let file = tempfile::NamedTempFile::new()?;
    tokio::fs::write(file.path(), video).await?;

    // The thumbnail filter buffers many frames, so scaling first and one thread save memory.
    let filter = format!(
        "scale=w='min(iw,{max_edge})':h='min(ih,{max_edge})':force_original_aspect_ratio=decrease,\
         thumbnail"
    );
    let child = Command::new("ffmpeg")
        .args(["-v", "error", "-threads", "1", "-i"])
        .arg(file.path())
        .args(["-vf", &filter, "-frames:v", "1"])
        .args(["-f", "image2pipe", "-c:v", "png", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(VideoError::Unavailable)?;
    let output = tokio::time::timeout(TIMEOUT, child.wait_with_output())
        .await
        .map_err(|_| VideoError::TimedOut)??;

    if !output.status.success() || output.stdout.is_empty() {
        let message = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(VideoError::Decode(if message.is_empty() {
            "no video frame".to_string()
        } else {
            message
        }));
    }
    Ok(output.stdout)
}
