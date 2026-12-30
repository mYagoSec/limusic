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
    "[--hwdec auto-safe|off] [--min-frames n]"
);
const FIRST_FRAME_TIMEOUT: Duration = Duration::from_secs(30);
const FILETIME_TICKS_PER_SECOND: f64 = 10_000_000.0;
const MIB: f64 = 1024.0 * 1024.0;

#[derive(Clone, Copy)]
struct ProcessMetrics {
    cpu_time_100ns: u64,
    working_set_bytes: u64,
    peak_working_set_bytes: u64,
}

#[cfg(target_os = "windows")]
fn process_metrics() -> Option<ProcessMetrics> {
    use std::mem::size_of;
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    fn filetime_ticks(value: FILETIME) -> u64 {
        (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
    }

    let process = unsafe { GetCurrentProcess() };
    let mut creation_time = FILETIME::default();
    let mut exit_time = FILETIME::default();
    let mut kernel_time = FILETIME::default();
    let mut user_time = FILETIME::default();
    unsafe {
        GetProcessTimes(
            process,
            &mut creation_time,
            &mut exit_time,
            &mut kernel_time,
            &mut user_time,
        )
    }
    .ok()?;

    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
        ..Default::default()
    };
    let counter_size = counters.cb;
    unsafe { GetProcessMemoryInfo(process, &mut counters, counter_size) }.ok()?;

    Some(ProcessMetrics {
        cpu_time_100ns: filetime_ticks(kernel_time).saturating_add(filetime_ticks(user_time)),
        working_set_bytes: counters.WorkingSetSize as u64,
        peak_working_set_bytes: counters.PeakWorkingSetSize as u64,
    })
}

#[cfg(not(target_os = "windows"))]
fn process_metrics() -> Option<ProcessMetrics> {
    None
}

fn mib(bytes: u64) -> f64 {
    bytes as f64 / MIB
}

fn signed_mib_delta(current: u64, baseline: Option<u64>) -> String {
    let Some(baseline) = baseline else {
        return "n/a".into();
    };
    if current >= baseline {
        format!("+{:.1}", mib(current - baseline))
    } else {
        format!("-{:.1}", mib(baseline - current))
    }
}

fn cpu_percent_of_one_core(
    previous: ProcessMetrics,
    current: ProcessMetrics,
    elapsed: Duration,
) -> f64 {
    let cpu_delta = current.cpu_time_100ns.saturating_sub(previous.cpu_time_100ns) as f64;
    cpu_delta / FILETIME_TICKS_PER_SECOND / elapsed.as_secs_f64().max(f64::EPSILON) * 100.0
}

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
    let mut min_frames = 2_u64;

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
                let value =
                    args.next().ok_or_else(|| invalid("--hwdec requires auto-safe or off"))?;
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
            "--min-frames" => {
                min_frames = args
                    .next()
                    .ok_or_else(|| invalid("--min-frames requires a positive integer"))?
                    .parse::<u64>()?;
                if min_frames == 0 {
                    return Err(invalid("--min-frames must be greater than zero").into());
                }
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

    let process_baseline = process_metrics();
    if let Some(baseline) = process_baseline {
        println!(
            "Process baseline before MPV: working set {:.1} MiB; peak working set {:.1} MiB.",
            mib(baseline.working_set_bytes),
            mib(baseline.peak_working_set_bytes)
        );
    } else {
        println!("Process CPU/RAM metrics are unavailable on this platform.");
    }

    let player = LoopPlayer::with_hwdec(hwdec)?;
    let frames_seen = Arc::new(AtomicU64::new(0));
    let frame_size = Arc::new(Mutex::new(None));
    let last_frame_at = Arc::new(Mutex::new(None::<Instant>));
    let largest_frame_gap = Arc::new(Mutex::new(Duration::ZERO));

    let count = frames_seen.clone();
    let size = frame_size.clone();
    let last = last_frame_at.clone();
    let largest_gap = largest_frame_gap.clone();
    let frames = player.video_frames_with_mode(
        render_mode,
        None,
        move |frame| {
            let now = Instant::now();
            let mut last = last.lock().unwrap();
            if let Some(previous) = last.replace(now) {
                let gap = now.saturating_duration_since(previous);
                let mut largest = largest_gap.lock().unwrap();
                *largest = (*largest).max(gap);
            }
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

    // Exclude MPV startup and first-frame initialization from steady-state frame and gap metrics.
    frames_seen.store(0, Ordering::Relaxed);
    *last_frame_at.lock().unwrap() = None;
    *largest_frame_gap.lock().unwrap() = Duration::ZERO;
    let sample_started = Instant::now();
    let Some(deadline) = sample_started.checked_add(sample_duration) else {
        frames.show(None);
        thread::sleep(Duration::from_secs(6));
        let _ = player.stop();
        return Err(invalid("duration is too large").into());
    };
    let mut sample_started = sample_started;
    let mut total_frames = 0_u64;
    let mut previous_metrics = process_metrics();
    let mut cpu_percent_sum = 0.0_f64;
    let mut cpu_sample_count = 0_u64;
    let mut peak_cpu_percent = 0.0_f64;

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
        total_frames = total_frames.saturating_add(delivered_frames);
        let sample_finished = Instant::now();
        let elapsed = sample_finished.duration_since(sample_started);
        sample_started = sample_finished;
        let delivered_fps = delivered_frames as f64 / elapsed.as_secs_f64().max(f64::EPSILON);
        let size = *frame_size.lock().unwrap();
        let largest_gap_ms = largest_frame_gap.lock().unwrap().as_secs_f64() * 1000.0;
        let active_decoder = player.current_hwdec().unwrap_or_else(|| "unavailable".into());
        let current_metrics = process_metrics();
        let process_report = match (previous_metrics, current_metrics) {
            (Some(previous), Some(current)) => {
                let cpu = cpu_percent_of_one_core(previous, current, elapsed);
                cpu_percent_sum += cpu;
                cpu_sample_count += 1;
                peak_cpu_percent = peak_cpu_percent.max(cpu);
                Some(format!(
                    "process CPU: {cpu:.1}% of one core; working set: {:.1} MiB ({} MiB vs start); peak: {:.1} MiB",
                    mib(current.working_set_bytes),
                    signed_mib_delta(
                        current.working_set_bytes,
                        process_baseline.map(|baseline| baseline.working_set_bytes)
                    ),
                    mib(current.peak_working_set_bytes)
                ))
            }
            _ => None,
        };
        previous_metrics = current_metrics;

        println!(
            "delivered frames: {delivered_frames}; delivered FPS: {delivered_fps:.2}; \
             largest frame gap: {largest_gap_ms:.1} ms; sample: {:.2}s; last frame: {size:?}; hwdec-current: {active_decoder}{}",
            elapsed.as_secs_f64(),
            process_report.map(|report| format!("; {report}")).unwrap_or_default()
        );
    }

    if total_frames < min_frames {
        frames.show(None);
        thread::sleep(Duration::from_secs(6));
        player.stop()?;
        let message = format!(
            "only {total_frames} frames were delivered; expected at least {min_frames}"
        );
        return Err(invalid(message).into());
    }
    frames.show(None);
    thread::sleep(Duration::from_secs(6));
    player.stop()?;
    if let Some(after_release) = process_metrics() {
        let average_cpu = if cpu_sample_count > 0 {
            format!("{:.1}%", cpu_percent_sum / cpu_sample_count as f64)
        } else {
            "n/a".into()
        };
        println!(
            "V1 process summary: average sampled CPU {average_cpu} of one core; \
             peak sampled CPU {peak_cpu_percent:.1}%; peak working set {:.1} MiB ({} MiB vs start); \
             working set after renderer release {:.1} MiB ({} MiB vs start).",
            mib(after_release.peak_working_set_bytes),
            signed_mib_delta(
                after_release.peak_working_set_bytes,
                process_baseline.map(|baseline| baseline.peak_working_set_bytes)
            ),
            mib(after_release.working_set_bytes),
            signed_mib_delta(
                after_release.working_set_bytes,
                process_baseline.map(|baseline| baseline.working_set_bytes)
            )
        );
    }
    println!("Loop test delivered {total_frames} frames; video rendering was hidden and released.");
    Ok(())
}
