//! A silent, independent MPV instance for local decorative video.
//!
//! This player never joins the audio `Decks`: it has its own MPV handle, disables audio output
//! and accepts only existing local files. `VideoFrames` supplies the same renderer used by music
//! videos, through `FrameSource` slot zero.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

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
    mpv: Arc<Mpv>,
    generation: Arc<AtomicU64>,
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
        Ok(Self { mpv: Arc::new(mpv), generation: Arc::new(AtomicU64::new(0)) })
    }

    /// Open and play an existing local file. URLs, missing paths, directories and non-file
    /// resources are rejected before MPV sees them.
    pub fn load_file(&self, path: impl AsRef<Path>) -> Result<(), LoopError> {
        let path = canonical_local_file(path.as_ref())?;
        let path = path.to_str().ok_or(LoopError::NonUnicodePath)?;
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.mpv.command("loadfile", &[&quoted(path), "replace"])?;
        self.mpv.set_property("pause", "no")?;
        Ok(())
    }

    /// Pause or resume this decorative video without affecting the music player.
    pub fn set_paused(&self, paused: bool) -> Result<(), LoopError> {
        self.mpv.set_property("pause", if paused { "yes" } else { "no" })?;
        Ok(())
    }

    /// Whether this independent video instance is paused.
    pub fn is_paused(&self) -> bool {
        self.mpv.get_property::<bool>("pause").unwrap_or(true)
    }

    /// The hardware decoder MPV is actually using for the current file.
    ///
    /// Returns None until a video decoder is active or when the bundled MPV does not expose
    /// this optional property. The value "no" means software decoding.
    pub fn current_hwdec(&self) -> Option<String> {
        self.mpv.get_property::<String>("hwdec-current").ok()
    }

    /// Stop and unload the local file.
    pub fn stop(&self) -> Result<(), LoopError> {
        self.generation.fetch_add(1, Ordering::SeqCst);
        self.mpv.command("stop", &[])?;
        self.mpv.set_property("pause", "yes")?;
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
            Some(self.mpv.clone())
        } else {
            None
        }
    }

    fn active_slot(&self) -> usize {
        0
    }

    fn source_epoch(&self, _slot: usize) -> Option<u64> {
        Some(self.generation.load(Ordering::Acquire))
    }

    fn set_visible(&self, visible: bool) {
        if let Err(error) = self.mpv.set_property("vid", if visible { "auto" } else { "no" }) {
            tracing::warn!(%error, visible, "loop video: could not change video visibility");
            return;
        }

        // As with music videos, mpv may need a zero-distance seek to redraw when a paused picture
        // becomes visible again.
        if visible && self.is_paused() {
            if let Err(error) = self.mpv.command("seek", &["0", "relative+exact"]) {
                tracing::debug!(%error, "loop video: paused frame refresh was refused");
            }
        }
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
        assert!(player.mpv.get_property::<bool>("pause").expect("pause property is readable"));
        assert!(player.mpv.get_property::<bool>("mute").expect("mute property is readable"));
        assert!(
            !player
                .mpv
                .get_property::<bool>("access-references")
                .expect("access-references property is readable"),
            "the loop player must not follow URLs referenced by a local file"
        );
        assert_eq!(
            player.mpv.get_property::<String>("hwdec").expect("hwdec property is readable"),
            "auto-safe"
        );
    }

    #[test]
    fn can_disable_hardware_decoding_for_v1_measurements() {
        let player = LoopPlayer::with_hwdec(LoopHwdec::Disabled)
            .expect("create the software-decoding instance");
        assert_eq!(
            player.mpv.get_property::<String>("hwdec").expect("hwdec property is readable"),
            "no"
        );
        assert!(player.mpv.get_property::<bool>("mute").expect("mute property is readable"));
    }
}
