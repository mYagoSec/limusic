//! A silent, independent MPV instance for local decorative video.
//!
//! This player never joins the audio `Decks`: it has its own MPV handle, disables audio output
//! and accepts only existing local files. `VideoFrames` supplies the same renderer used by music
//! videos, through `FrameSource` slot zero.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use libmpv2::events::{Event, EventContext};
use libmpv2::Mpv;

use crate::frames::{FrameRenderMode, FrameSource, VideoFrames};
use crate::{ensure_mpv_locale, quoted, GlDisplay, VideoFrame};

/// Hardware-decoder policy for the independent decorative MPV instance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoopHwdec {
    /// Preserve the existing MPV auto-safe default.
    #[default]
    AutoSafe,
    /// Disable hardware decoding for the software-decoder V1 comparison.
    Disabled,
}

impl LoopHwdec {
    const fn mpv_option(self) -> &'static str {
        match self {
            Self::AutoSafe => "auto-safe",
            Self::Disabled => "no",
        }
    }

    /// A concise label suitable for benchmark output.
    pub const fn label(self) -> &'static str {
        match self {
            Self::AutoSafe => "auto-safe",
            Self::Disabled => "off",
        }
    }
}

/// Errors from preparing or loading a local loop video.
#[derive(Debug, thiserror::Error)]
pub enum LoopError {
    #[error("the loop video must be an existing local file")]
    NotLocalFile,
    #[error("the loop video path cannot be represented as text on this platform")]
    NonUnicodePath,
    #[error("local video file: {0}")]
    Io(#[from] std::io::Error),
    #[error("mpv: {0}")]
    Mpv(#[from] libmpv2::Error),
}

/// A muted MPV instance for one local video, independent from the music player's audio decks.
///
/// Create its [`VideoFrames`] handle and show a non-zero render size before calling
/// [`Self::load_file`]. Hiding the handle disables video decoding; its render and GL contexts
/// are released by the shared frame renderer after the existing five-second grace period.
#[derive(Clone)]
pub struct LoopPlayer {
    inner: Arc<LoopPlayerInner>,
}

struct LoopPlayerInner {
    mpv: Arc<Mpv>,
    generation: Arc<AtomicU64>,
    expected_path: Arc<Mutex<Option<String>>>,
    shutting_down: Arc<AtomicBool>,
    event_thread: Option<JoinHandle<()>>,
}

impl Drop for LoopPlayerInner {
    fn drop(&mut self) {
        self.shutting_down.store(true, Ordering::Release);
        let _ = self.mpv.command("quit", &[]);
        if let Some(thread) = self.event_thread.take() {
            if thread.thread().id() != std::thread::current().id() {
                let _ = thread.join();
            }
        }
    }
}

impl LoopPlayer {
    /// Create the silent local-video player. No file is opened and no decoder runs until loaded
    /// and made visible through [`VideoFrames::show`].
    pub fn new() -> Result<Self, LoopError> {
        Self::with_hwdec(LoopHwdec::AutoSafe)
    }

    /// Create the independent player with a selected hardware-decoder policy.
    ///
    /// This is exposed for repeatable V1 measurements. Normal application code should keep using
    /// new(), whose default remains MPV's auto-safe policy.
    pub fn with_hwdec(hwdec: LoopHwdec) -> Result<Self, LoopError> {
        ensure_mpv_locale();
        let mpv = Mpv::with_initializer(|init| {
            for key in [
                "load-stats-overlay",
                "load-console",
                "load-select",
                "load-commands",
                "load-positioning",
                "load-context-menu",
            ] {
                let _ = init.set_option(key, false);
            }
            Ok(())
        })?;

        // These settings are strict: a failed no-audio or libmpv setup must not silently fall
        // back to an audible player or an external mpv window.
        for (key, value) in [
            ("ytdl", "no"),
            // A local playlist or reference must not make this decorative player open a URL.
            // This also disables archive/ordered-chapter references, which the loop player
            // does not need.
            ("access-references", "no"),
            ("vid", "no"),
            ("aid", "no"),
            ("ao", "null"),
            ("vo", "libmpv"),
            ("loop-file", "inf"),
            ("panscan", "1.0"),
            ("video-timing-offset", "0"),
            ("osd-level", "0"),
            ("osd-bar", "no"),
            ("osc", "no"),
            ("force-window", "no"),
            ("cache", "no"),
            ("mute", "yes"),
            ("volume", "0"),
            ("pause", "yes"),
        ] {
            mpv.set_property(key, value)?;
        }
        // Hardware decoding is a candidate, not a requirement: unsupported machines must still
        // be able to run the prototype through software decoding.
        if let Err(error) = mpv.set_property("hwdec", hwdec.mpv_option()) {
            if hwdec == LoopHwdec::Disabled {
                return Err(error.into());
            }
            tracing::warn!(%error, "loop video: hardware decoding option was refused; using mpv fallback");
        }
        super::check_certificates(&mpv)?;
        super::request_mpv_log(&mpv);

        let mpv = Arc::new(mpv);
        let generation = Arc::new(AtomicU64::new(0));
        let expected_path = Arc::new(Mutex::new(None));
        let shutting_down = Arc::new(AtomicBool::new(false));
        let event_mpv = mpv.clone();
        let event_generation = generation.clone();
        let event_expected_path = expected_path.clone();
        let event_shutting_down = shutting_down.clone();
        let event_thread = std::thread::Builder::new()
            .name("mpv-loop-events".into())
            .spawn(move || {
                let mut events = EventContext::new(event_mpv.ctx);
                events.disable_deprecated_events().ok();
                while !event_shutting_down.load(Ordering::Acquire) {
                    match events.wait_event(0.1) {
                        Some(Ok(Event::FileLoaded)) => {
                            let expected = event_expected_path.lock().unwrap();
                            let Some(expected) = expected.as_deref() else {
                                continue;
                            };
                            let Ok(loaded) = event_mpv.get_property::<String>("path") else {
                                continue;
                            };
                            let epoch = event_generation.load(Ordering::Acquire);
                            let _ = publish_loaded_generation(
                                &event_generation,
                                epoch,
                                expected,
                                &loaded,
                            );
                        }
                        Some(Err(error)) => {
                            tracing::debug!(%error, "loop video: MPV event error");
                        }
                        _ => {}
                    }
                }
            })?;

        Ok(Self {
            inner: Arc::new(LoopPlayerInner {
                mpv,
                generation,
                expected_path,
                shutting_down,
                event_thread: Some(event_thread),
            }),
        })
    }

    /// Open and play an existing local file. URLs, missing paths, directories and non-file
    /// resources are rejected before MPV sees them.
    pub fn load_file(&self, path: impl AsRef<Path>) -> Result<(), LoopError> {
        let path = canonical_local_file(path.as_ref())?;
        let path = path.to_str().ok_or(LoopError::NonUnicodePath)?;
        let mut expected_path = self.inner.expected_path.lock().unwrap();
        invalidate_generation(&self.inner.generation);
        *expected_path = Some(path.to_owned());
        self.inner.mpv.command("loadfile", &[&quoted(path), "replace"])?;
        self.inner.mpv.set_property("pause", "no")?;
        drop(expected_path);
        Ok(())
    }

    /// Pause or resume this decorative video without affecting the music player.
    pub fn set_paused(&self, paused: bool) -> Result<(), LoopError> {
        self.inner.mpv.set_property("pause", if paused { "yes" } else { "no" })?;
        Ok(())
    }

    /// Whether this independent video instance is paused.
    pub fn is_paused(&self) -> bool {
        self.inner.mpv.get_property::<bool>("pause").unwrap_or(true)
    }

    /// The hardware decoder MPV is actually using for the current file.
    ///
    /// Returns None until a video decoder is active or when the bundled MPV does not expose
    /// this optional property. The value "no" means software decoding.
    pub fn current_hwdec(&self) -> Option<String> {
        self.inner.mpv.get_property::<String>("hwdec-current").ok()
    }

    /// Stop and unload the local file.
    pub fn stop(&self) -> Result<(), LoopError> {
        let mut expected_path = self.inner.expected_path.lock().unwrap();
        invalidate_generation(&self.inner.generation);
        *expected_path = None;
        self.inner.mpv.command("stop", &[])?;
        self.inner.mpv.set_property("pause", "yes")?;
        drop(expected_path);
        Ok(())
    }

    /// Create a renderer tied to this player, not to the music player's audio decks.
    pub fn video_frames(
        &self,
        display: Option<GlDisplay>,
        on_frame: impl Fn(VideoFrame) + Send + Sync + 'static,
        on_glow: impl Fn(VideoFrame) + Send + Sync + 'static,
    ) -> VideoFrames {
        self.video_frames_with_mode(FrameRenderMode::Auto, display, on_frame, on_glow)
    }

    /// Create the shared renderer with an explicit backend selection.
    ///
    /// OpenGl and Software are strict so a benchmark cannot silently run on a different backend.
    /// The ordinary video_frames method keeps automatic fallback behaviour.
    pub fn video_frames_with_mode(
        &self,
        render_mode: FrameRenderMode,
        display: Option<GlDisplay>,
        on_frame: impl Fn(VideoFrame) + Send + Sync + 'static,
        on_glow: impl Fn(VideoFrame) + Send + Sync + 'static,
    ) -> VideoFrames {
        let source: Arc<dyn FrameSource> = Arc::new(self.clone());
        VideoFrames::from_source(source, display, render_mode, on_frame, on_glow)
    }
}

impl FrameSource for LoopPlayer {
    fn mpv_for_slot(&self, slot: usize) -> Option<Arc<Mpv>> {
        if slot == 0 {
            Some(self.inner.mpv.clone())
        } else {
            None
        }
    }

    fn active_slot(&self) -> usize {
        0
    }

    fn source_epoch(&self, _slot: usize) -> Option<u64> {
        ready_generation(&self.inner.generation)
    }

    fn set_visible(&self, visible: bool) {
        if let Err(error) = self.inner.mpv.set_property("vid", if visible { "auto" } else { "no" }) {
            tracing::warn!(%error, visible, "loop video: could not change video visibility");
            return;
        }

        // As with music videos, mpv may need a zero-distance seek to redraw when a paused picture
        // becomes visible again.
        if visible && self.is_paused() {
            if let Err(error) = self.inner.mpv.command("seek", &["0", "relative+exact"]) {
                tracing::debug!(%error, "loop video: paused frame refresh was refused");
            }
        }
    }
}

/// Invalidate the current source and return the new, not-yet-ready epoch.
fn invalidate_generation(generation: &AtomicU64) -> u64 {
    let _ = generation.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |current| {
        Some((current & !1).wrapping_add(2))
    });
    generation.load(Ordering::Acquire)
}

/// Publish FileLoaded only when both the file identity and loading epoch still match.
fn publish_loaded_generation(
    generation: &AtomicU64,
    expected_epoch: u64,
    expected_path: &str,
    loaded_path: &str,
) -> bool {
    if expected_path != loaded_path || expected_epoch & 1 == 1 {
        return false;
    }
    generation
        .compare_exchange(
            expected_epoch,
            expected_epoch | 1,
            Ordering::AcqRel,
            Ordering::Acquire,
        )
        .is_ok()
}

/// Frames are withheld during a replacement, until FileLoaded for the requested local file.
fn ready_generation(generation: &AtomicU64) -> Option<u64> {
    let epoch = generation.load(Ordering::Acquire);
    (epoch & 1 == 1).then_some(epoch)
}

#[cfg(test)]
mod epoch_tests {
    use super::*;

    #[test]
    fn loop_frames_wait_for_the_matching_file_loaded_event() {
        let generation = AtomicU64::new(0);
        assert_eq!(ready_generation(&generation), None);

        let first = invalidate_generation(&generation);
        assert_eq!(first, 2);
        assert!(publish_loaded_generation(&generation, first, "first.mp4", "first.mp4"));
        assert_eq!(ready_generation(&generation), Some(3));

        let second = invalidate_generation(&generation);
        assert_eq!(second, 4);
        assert_eq!(ready_generation(&generation), None);
        assert!(
            !publish_loaded_generation(&generation, first, "first.mp4", "first.mp4"),
            "a late event from the previous file must not ready the new epoch"
        );
        assert!(
            !publish_loaded_generation(&generation, second, "second.mp4", "first.mp4"),
            "the event must name the file requested for the current epoch"
        );
        assert!(publish_loaded_generation(&generation, second, "second.mp4", "second.mp4"));
        assert_eq!(ready_generation(&generation), Some(5));

        invalidate_generation(&generation);
        assert_eq!(ready_generation(&generation), None, "stop invalidates the current frame");
    }
}

fn canonical_local_file(path: &Path) -> Result<PathBuf, LoopError> {
    if !path.is_file() {
        return Err(LoopError::NotLocalFile);
    }
    let path = path.canonicalize()?;
    if !path.is_file() {
        return Err(LoopError::NotLocalFile);
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_urls_as_non_local_files() {
        assert!(matches!(
            canonical_local_file(Path::new("https://example.invalid/video.mp4")),
            Err(LoopError::NotLocalFile)
        ));
    }

    #[test]
    fn rejects_directories() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(canonical_local_file(dir.path()), Err(LoopError::NotLocalFile)));
    }

    #[test]
    fn accepts_and_canonicalizes_an_existing_local_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("clip with spaces.mp4");
        std::fs::write(&file, b"not a video; path validation only").unwrap();
        assert_eq!(canonical_local_file(&file).unwrap(), file.canonicalize().unwrap());
    }

    #[test]
    fn initializes_as_a_muted_and_paused_instance() {
        let player = LoopPlayer::new().expect("create the independent silent mpv instance");
        assert!(player.inner.mpv.get_property::<bool>("pause").expect("pause property is readable"));
        assert!(player.inner.mpv.get_property::<bool>("mute").expect("mute property is readable"));
        assert!(
            !player
                .inner
                .mpv
                .get_property::<bool>("access-references")
                .expect("access-references property is readable"),
            "the loop player must not follow URLs referenced by a local file"
        );
        assert_eq!(
            player.inner.mpv.get_property::<String>("hwdec").expect("hwdec property is readable"),
            "auto-safe"
        );
    }

    #[test]
    fn can_disable_hardware_decoding_for_v1_measurements() {
        let player = LoopPlayer::with_hwdec(LoopHwdec::Disabled)
            .expect("create the software-decoding instance");
        assert_eq!(
            player.inner.mpv.get_property::<String>("hwdec").expect("hwdec property is readable"),
            "no"
        );
        assert!(player.inner.mpv.get_property::<bool>("mute").expect("mute property is readable"));
    }
}
