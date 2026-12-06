use std::path::Path;
use std::process::Command;

use video::{VideoError, is_available, still_frame};

/// Encodes a one second 64x48 test pattern, rotated for display by `rotation` degrees.
fn test_video(directory: &Path, rotation: u32) -> Vec<u8> {
    let path = directory.join(format!("rotated_{rotation}.mp4"));
    let status = Command::new("ffmpeg")
        .args(["-v", "error", "-display_rotation", &rotation.to_string()])
        .args(["-f", "lavfi", "-i", "testsrc=size=64x48:rate=10", "-t", "1"])
        .args(["-pix_fmt", "yuv420p", "-y"])
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success());
    std::fs::read(path).unwrap()
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[1..4], b"PNG");
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (width, height)
}

#[tokio::test]
async fn still_frame_is_png_as_displayed_within_max_edge() {
    assert!(is_available().await);
    let directory = tempfile::tempdir().unwrap();
    let upright = test_video(directory.path(), 0);
    let rotated = test_video(directory.path(), 90);

    let cases = [
        (&upright, 1600, (64, 48)),
        (&rotated, 1600, (48, 64)),
        (&rotated, 32, (24, 32)),
    ];
    for (video, max_edge, expected) in cases {
        let frame = still_frame(video, max_edge).await.unwrap();
        assert_eq!(png_size(&frame), expected, "max edge {max_edge}");
    }
}

#[tokio::test]
async fn still_frame_rejects_non_video() {
    let result = still_frame(b"not a video", 1600).await;
    assert!(matches!(result, Err(VideoError::Decode(_))));
}
