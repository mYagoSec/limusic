//! Local, muted loop-video smoke/benchmark:
//! cargo run -p player --example loop_video -- <local-file.mp4> [seconds]
//!   [--renderer auto|gl|software] [--hwdec auto-safe|off]
//! Defaults to one hour, automatic rendering and MPV's auto-safe hardware decoder.
//! V1 matrix: renderer gl/software x hwdec auto-safe/off ("on" is an alias).
//! Strict render modes never silently fall back.

use std::error::Error;
use std::io::{self, ErrorKind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use player::{FrameRenderMode, LoopHwdec, LoopPlayer};

const USAGE: &str = concat!(
    "usage: loop_video <local-file.mp4> [seconds] [--renderer auto|gl|software] ",
    "[--hwdec auto-safe|off]"
);
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(30);

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message.into())
}

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        return Err(invalid(USAGE).into());
    };
    if path == "--help" || path == "-h" {
        println!("{USAGE}");
        return Ok(());
    }

    let mut seconds = 3600_u64;
    let mut seconds_seen = false;
    let mut render_mode = FrameRenderMode::Auto;
    let mut hwdec = LoopHwdec::AutoSafe;

    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--renderer" => {
                let value = args
                    .next()
                    .ok_or_else(|| invalid("--renderer requires auto, gl or software"))?;
                render_mode = match value.as_str() {
                    "auto" => FrameRenderMode::Auto,
                    "gl" | "opengl" => FrameRenderMode::OpenGl,
                    "software" | "sw" => FrameRenderMode::Software,
                    _ => {
                        return Err(invalid(format!(
                            "unknown renderer '{value}' (expected auto, gl or software)"
                        ))
                        .into());
                    }
                };
            }
            "--hwdec" => {
                let value = args
                    .next()
                    .ok_or_else(|| invalid("--hwdec requires auto-safe or off"))?;
                hwdec = match value.as_str() {
                    "on" | "auto-safe" => LoopHwdec::AutoSafe,
                    "off" => LoopHwdec::Disabled,
                    _ => {
                        return Err(invalid(format!(
                            "unknown --hwdec value '{value}' (expected auto-safe or off)"
                        ))
                        .into());
                    }
                };
            }
            value if value.starts_with('-') => {
                return Err(invalid(format!("unknown option '{value}'. {USAGE}")).into());
            }
            value if !seconds_seen => {
                seconds = value.parse::<u64>()?;
                seconds_seen = true;
            }
            value => return Err(invalid(format!("unexpected argument '{value}'. {USAGE}")).into()),
        }
    }

    if seconds == 0 {
        return Err(invalid("duration must be greater than zero").into());
    }
    let sample_duration = Duration::from_secs(seconds);
    if Instant::now().checked_add(sample_duration).is_none() {
        return Err(invalid("duration is too large").into());
    }

    let player = LoopPlayer::with_hwdec(hwdec)?;
    let frames_seen = Arc::new(AtomicU64::new(0));
    let frame_size = Arc::new(Mutex::new(None));

    let count = frames_seen.clone();
    let size = frame_size.clone();
    let frames = player.video_frames_with_mode(
        render_mode,
        None,
        move |frame| {
            count.fetch_add(1, Ordering::Relaxed);
            *size.lock().unwrap() = Some((frame.width, frame.height));
        },
        |_| {},
    );

    frames.show(Some((720, 720)));
    if let Err(error) = player.load_file(&path) {
        frames.show(None);
        thread::sleep(Duration::from_secs(6));
        let _ = player.stop();
        return Err(error.into());
    }
    println!(
        "Playing {path} muted, looping locally at 720x720; renderer={render_mode:?}, hwdec={}.",
        hwdec.label()
    );
    println!(
        "Waiting up to {:.0}s for the first rendered frame before measuring.",
        FIRST_FRAME_TIMEOUT.as_secs_f64()
    );

    let first_frame_deadline = Instant::now() + FIRST_FRAME_TIMEOUT;
    while frames_seen.load(Ordering::Relaxed) == 0 {
        if let Some(error) = frames.renderer_error() {
            frames.show(None);
            thread::sleep(Duration::from_secs(6));
            let _ = player.stop();
            return Err(invalid(format!("video renderer failed: {error}")).into());
        }
        if Instant::now() >= first_frame_deadline {
            frames.show(None);
            thread::sleep(Duration::from_secs(6));
            let _ = player.stop();
            return Err(invalid("no video frames were delivered within 30 seconds").into());
        }
        thread::sleep(Duration::from_millis(50));
    }

    // Exclude MPV startup and first-frame initialization from the steady-state measurement.
    frames_seen.store(0, Ordering::Relaxed);
    let sample_started = Instant::now();
    let Some(deadline) = sample_started.checked_add(sample_duration) else {
        frames.show(None);
        thread::sleep(Duration::from_secs(6));
        let _ = player.stop();
        return Err(invalid("duration is too large").into());
    };
    let mut sample_started = sample_started;

    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        thread::sleep(remaining.min(Duration::from_secs(1)));
        if let Some(error) = frames.renderer_error() {
            frames.show(None);
            thread::sleep(Duration::from_secs(6));
            let _ = player.stop();
            return Err(invalid(format!("video renderer failed: {error}")).into());
        }
        let delivered_frames = frames_seen.swap(0, Ordering::Relaxed);
        let sample_finished = Instant::now();
        let elapsed = sample_finished.duration_since(sample_started);
        sample_started = sample_finished;
        let delivered_fps = delivered_frames as f64 / elapsed.as_secs_f64().max(f64::EPSILON);
        let size = *frame_size.lock().unwrap();
        let active_decoder = player.current_hwdec().unwrap_or_else(|| "unavailable".into());
        println!(
            "delivered frames: {delivered_frames}; delivered FPS: {delivered_fps:.2}; \
             sample: {:.2}s; last frame: {size:?}; hwdec-current: {active_decoder}",
            elapsed.as_secs_f64()
        );
    }

    frames.show(None);
    thread::sleep(Duration::from_secs(6));
    player.stop()?;
    println!("Loop test finished; video rendering was hidden and released.");
    Ok(())
}
