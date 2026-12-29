//! Local, muted loop-video smoke test:
//! `cargo run -p player --example loop_video -- <local-file.mp4> [seconds]`
//! Defaults to one hour. It prints the frames received each second and then releases the renderer.

use std::error::Error;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use player::LoopPlayer;

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "usage: loop_video <local-file.mp4> [seconds]",
        )
    })?;
    let seconds = args.next().map(|value| value.parse::<u64>()).transpose()?.unwrap_or(3600);
    let deadline = Instant::now()
        .checked_add(Duration::from_secs(seconds))
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "duration is too large"))?;

    let player = LoopPlayer::new()?;
    let frames_seen = Arc::new(AtomicU64::new(0));
    let frame_size = Arc::new(Mutex::new(None));

    let count = frames_seen.clone();
    let size = frame_size.clone();
    let frames = player.video_frames(
        None,
        move |frame| {
            count.fetch_add(1, Ordering::Relaxed);
            *size.lock().unwrap() = Some((frame.width, frame.height));
        },
        |_| {},
    );

    frames.show(Some((720, 720)));
    player.load_file(&path)?;
    println!("Playing {path} muted, looping locally at a 720×720 target.");

    while Instant::now() < deadline {
        thread::sleep(Duration::from_secs(1));
        let fps = frames_seen.swap(0, Ordering::Relaxed);
        let size = *frame_size.lock().unwrap();
        println!("frames in last second: {fps}; last frame: {size:?}");
    }

    frames.show(None);
    thread::sleep(Duration::from_secs(6));
    player.stop()?;
    println!("Loop test finished; video rendering was hidden and released.");
    Ok(())
}
