//! Music video as pictures in memory, for a window that draws them itself: the GPUI app, which has
//! no GL surface to hand mpv (GPUI draws through wgpu on Linux and DirectX on Windows, and its
//! native surfaces are macOS-only).
//!
//! A thread of its own renders the deck being heard through mpv's render API into an offscreen GL
//! framebuffer (EGL on Linux, CGL on macOS, WGL on a hidden window on Windows), reads each frame
//! back and hands it over: BGRA, top row first, opaque. Hardware decoding stays zero-copy into the
//! framebuffer; the cost is the readback and the window's upload of a new picture per frame, both
//! proportional to its size, so the target is capped at 1280x720 (the engine never resolves a
//! bigger video) and the window stretches it above that. Measured on Linux/NVIDIA, VP9 720p30:
//! render and readback 12% of a core (D44 in native/DECISIONS.md).
//!
//! Without a GL context mpv can use, the software render API stands in, at about four times the
//! CPU.
//!
//! The same per-deck render contexts as [`crate::VideoRenderer`]: one per deck that exists, made
//! when the thread starts or a crossfade deck appears, so a crossfade moves the picture with the
//! sound. Nothing decodes while the picture is off screen (`set_visible`), and a minute later the
//! GL context and mpv's contexts are freed (on NVIDIA the CUDA context behind them is ~490 MiB of
//! GPU memory).

use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use libmpv2::Mpv;
use libmpv2_sys as sys;

use crate::video::{shrink, GlDisplay};
use crate::{Decks, Player};

/// How long the contexts outlive the picture going off screen: closing the view and opening it again
/// at once keeps them. Short, because they are most of a video's cost (about 300 MB with the NVIDIA
/// driver's mappings) and the budget wants it back as soon as the video is gone (D52); the Tauri
/// app keeps its own for a minute (nativevideo.rs).
const IDLE_GRACE: Duration = Duration::from_secs(5);
/// The render target's ceiling: the size the engine resolves videos at.
const MAX: (f64, f64) = (1280., 720.);
/// The glow's picture: halved down to at most this wide, a few times a second.
const GLOW_MAX_W: u32 = 128;
const GLOW_EVERY: Duration = Duration::from_millis(250);
/// How often the video's own size is read again (it only changes with the file).
const SIZE_EVERY: Duration = Duration::from_secs(2);

/// How the shared video-frame renderer creates its MPV render context.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameRenderMode {
    /// Try OpenGL first and fall back to MPV's software renderer, matching normal playback.
    #[default]
    Auto,
    /// Require OpenGL. Initialization failure is reported instead of silently measuring software.
    OpenGl,
    /// Skip GL initialization and require MPV's software render API.
    Software,
}

/// Identity of the MPV source that produced a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FrameSourceToken {
    slot: usize,
    generation: u64,
}

/// One picture of the video: BGRA, rows top first, every alpha 255.
pub struct VideoFrame {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
    source_token: Option<FrameSourceToken>,
}

type Sink = Box<dyn Fn(VideoFrame) + Send + Sync>;

/// A source of video frames, independent of where its mpv instance gets its audio.
///
/// Slots are stable for the lifetime of a `VideoFrames` handle and limited to `0..2`: the main
/// player uses one slot per crossfade deck, while a secondary visual player can use slot zero
/// without joining the main player's audio queue. `active_slot` must name a populated slot.
pub(crate) trait FrameSource: Send + Sync + 'static {
    fn mpv_for_slot(&self, slot: usize) -> Option<Arc<Mpv>>;
    fn active_slot(&self) -> usize;
    /// Incremented whenever the file in a stable slot changes.
    fn source_generation(&self, _slot: usize) -> u64 {
        0
    }
    /// Whether the active file on a slot has completed loading and may produce visible frames.
    fn source_ready(&self, _slot: usize) -> bool {
        true
    }
    fn set_visible(&self, on: bool);

    /// Called when a slot is added after the frame renderer was created.
    fn on_slot_added(&self, _wake: Box<dyn Fn() + Send + Sync>) {}
}

impl FrameSource for Decks {
    fn mpv_for_slot(&self, slot: usize) -> Option<Arc<Mpv>> {
        if slot < 2 {
            Decks::mpv(self, slot).cloned()
        } else {
            None
        }
    }

    fn active_slot(&self) -> usize {
        self.active.load(Ordering::SeqCst)
    }

    fn source_generation(&self, slot: usize) -> u64 {
        self.frame_generation.get(slot).map_or(0, |generation| generation.load(Ordering::Acquire))
    }

    fn source_ready(&self, slot: usize) -> bool {
        self.frame_ready.get(slot).is_some_and(|ready| ready.load(Ordering::Acquire))
    }

    fn set_visible(&self, on: bool) {
        crate::video::set_visible(self, on);
    }

    fn on_slot_added(&self, wake: Box<dyn Fn() + Send + Sync>) {
        let _ = self.on_new_deck.set(wake);
    }
}

/// The handle the window keeps. See [`Player::video_frames`].
#[derive(Clone)]
pub struct VideoFrames {
    shared: Arc<Shared>,
}

struct Shared {
    source: Arc<dyn FrameSource>,
    render_mode: FrameRenderMode,
    /// `(wayland, pointer)`: the window's display connection, for VA-API.
    display: Option<(bool, usize)>,
    on_frame: Sink,
    on_glow: Sink,
    ctl: Mutex<Ctl>,
    cv: Condvar,
    /// Held across reading the state and applying it to mpv, so the last caller's state wins.
    /// Never held by mpv's update callback, which only takes `ctl` (a `vid` change can wait on
    /// mpv's video thread, and that thread calls the callback).
    vis: Mutex<()>,
}

#[derive(Default)]
struct Ctl {
    /// The box the picture fills, in device pixels, while it is on screen.
    size: Option<(u32, u32)>,
    glow: bool,
    /// mpv has something new to draw, or a source slot needs a context.
    dirty: bool,
    running: bool,
    /// The thread has its contexts, so mpv can start a video output.
    ready: bool,
    hidden_at: Option<Instant>,
    /// Strict test modes expose renderer setup errors to the isolated LoopPlayer example.
    renderer_error: Option<String>,
}

impl Shared {
    fn poke(&self) {
        self.ctl.lock().unwrap().dirty = true;
        self.cv.notify_one();
    }

    /// Whether mpv decodes video: only while the picture is on screen and there is a context to
    /// draw it with (a video output started without one would fail and stay off).
    fn sync_visible(&self) {
        let _turn = self.vis.lock().unwrap();
        let on = {
            let c = self.ctl.lock().unwrap();
            c.ready && c.size.is_some()
        };
        self.source.set_visible(on);
    }
}

impl Player {
    /// The picture as frames in memory, for a window that cannot hand mpv a GL surface. `on_frame`
    /// gets every new frame, `on_glow` a small one a few times a second while
    /// [`VideoFrames::set_glow`] is on; both on the render thread. Starts nothing until
    /// [`VideoFrames::show`]. Once per player: the crossfade deck's hook is set only once.
    pub fn video_frames(
        &self,
        display: Option<GlDisplay>,
        on_frame: impl Fn(VideoFrame) + Send + Sync + 'static,
        on_glow: impl Fn(VideoFrame) + Send + Sync + 'static,
    ) -> VideoFrames {
        VideoFrames::from_source(
            self.decks.clone(),
            display,
            FrameRenderMode::Auto,
            on_frame,
            on_glow,
        )
    }
}

impl VideoFrames {
    /// Build a renderer over any stable one- or two-slot video source.
    pub(crate) fn from_source(
        source: Arc<dyn FrameSource>,
        display: Option<GlDisplay>,
        render_mode: FrameRenderMode,
        on_frame: impl Fn(VideoFrame) + Send + Sync + 'static,
        on_glow: impl Fn(VideoFrame) + Send + Sync + 'static,
    ) -> Self {
        let display = display.map(|d| match d {
            GlDisplay::Wayland(p) => (true, p as usize),
            GlDisplay::X11(p) => (false, p as usize),
        });
        let shared = Arc::new(Shared {
            source: source.clone(),
            render_mode,
            display,
            on_frame: Box::new(on_frame),
            on_glow: Box::new(on_glow),
            ctl: Mutex::default(),
            cv: Condvar::new(),
            vis: Mutex::new(()),
        });
        let weak = Arc::downgrade(&shared);
        source.on_slot_added(Box::new(move || {
            if let Some(s) = weak.upgrade() {
                s.poke();
            }
        }));
        VideoFrames { shared }
    }

    /// The picture fills a box of `size` device pixels, or nobody can see it (`None`): mpv stops
    /// decoding video at once, and the contexts go after [`IDLE_GRACE`].
    pub fn show(&self, size: Option<(u32, u32)>) {
        let s = &self.shared;
        let size = size.filter(|&(w, h)| w > 0 && h > 0);
        {
            let mut c = s.ctl.lock().unwrap();
            // The same size again: nothing to do, unless the thread could not be started.
            if c.size == size && (size.is_none() || c.running) {
                return;
            }
            c.size = size;
            c.hidden_at = size.is_none().then(Instant::now);
            if size.is_some() && !c.running {
                c.renderer_error = None;
                let me = s.clone();
                match std::thread::Builder::new().name("mpv-frames".into()).spawn(move || run(me)) {
                    Ok(_) => c.running = true,
                    Err(error) => {
                        c.running = false;
                        c.renderer_error =
                            Some(format!("could not start MPV frame thread: {error}"));
                    }
                }
            }
            s.cv.notify_one();
        }
        s.sync_visible();
    }

    /// Whether a queued frame still belongs to the active MPV file/deck.
    ///
    /// Frames are handed to the UI asynchronously. A frame can therefore arrive after a deck
    /// swap or after the same deck has loaded another file; the source token lets the consumer
    /// discard that stale delivery instead of painting the previous track over the new one.
    pub fn is_current(&self, frame: &VideoFrame) -> bool {
        let Some(token) = frame.source_token else { return false };
        let source = &self.shared.source;
        let slot = source.active_slot();
        let generation = source.source_generation(slot);
        source.source_ready(slot)
            && token.slot == slot
            && token.generation == generation
            && slot == source.active_slot()
            && source.source_ready(slot)
            && generation == source.source_generation(slot)
    }

    /// A strict renderer setup failure, if the selected mode could not be initialized.
    ///
    /// The normal Auto mode keeps its historical fallback behaviour.
    pub fn renderer_error(&self) -> Option<String> {
        self.shared.ctl.lock().unwrap().renderer_error.clone()
    }

    /// Whether to hand out the glow's small frames.
    pub fn set_glow(&self, on: bool) {
        self.shared.ctl.lock().unwrap().glow = on;
    }
}

/// The render thread: contexts up, frames out until the picture has been off screen for the grace
/// period, contexts down; again if it came back meanwhile.
fn run(s: Arc<Shared>) {
    loop {
        let mut out = match Out::new(&s) {
            Ok(out) => out,
            Err(error) => {
                renderer_failed(&s, error);
                return;
            }
        };
        if let Err(error) = out.active_context(&s) {
            drop(out);
            renderer_failed(&s, error);
            return;
        }
        s.ctl.lock().unwrap().ready = true;
        if let Err(error) = off_thread(&s, |s| s.sync_visible()) {
            tracing::error!(%error, "video frames: could not schedule the visibility update");
            drop(out);
            renderer_failed(&s, format!("could not schedule MPV visibility update: {error}"));
            return;
        }
        let result = out.pump(&s);
        drop(out);
        if let Err(error) = result {
            renderer_failed(&s, error);
            return;
        }
        // glibc keeps what the frames and the contexts freed, and its arenas only shrink from the
        // top: about 40 MB more resident after every video, until exit (measured, D44).
        #[cfg(all(target_os = "linux", target_env = "gnu"))]
        // SAFETY: takes no pointer; it only hands free pages back to the system.
        unsafe {
            libc::malloc_trim(0);
        }
        tracing::debug!("video frames: contexts released");
        let mut c = s.ctl.lock().unwrap();
        if c.size.is_none() {
            c.running = false;
            return;
        }
    }
}

/// Record a renderer failure and let the next visible request retry from a clean context.
fn renderer_failed(s: &Arc<Shared>, error: String) {
    tracing::error!(%error, "video frames: requested renderer could not start");
    {
        let mut c = s.ctl.lock().unwrap();
        c.renderer_error = Some(error);
        c.ready = false;
        c.running = false;
        s.cv.notify_all();
    }

    // A failed render context must not leave MPV decoding video with nowhere to draw it.
    // Keep the property change off this thread: MPV may be waiting for the render thread
    // to return from its current render operation.
    if let Err(error) = off_thread(s, |s| s.sync_visible()) {
        tracing::error!(%error, "video frames: could not schedule MPV visibility reset after renderer failure");
    }
}

/// Run `job` on a thread of its own. The render thread never calls mpv outside its render API:
/// a property call waits on the core, which can be waiting on that thread (render.h, Threading).
fn off_thread(s: &Arc<Shared>, job: impl FnOnce(&Shared) + Send + 'static) -> std::io::Result<()> {
    let s = s.clone();
    std::thread::Builder::new().name("mpv-frames-call".into()).spawn(move || job(&s)).map(drop)
}

/// mpv's render context for one source slot.
struct Ctx(*mut sys::mpv_render_context);

impl Drop for Ctx {
    fn drop(&mut self) {
        // SAFETY: made by `mpv_render_context_create`, freed once, on the thread (and with the GL
        // context current) it was made on.
        unsafe { sys::mpv_render_context_free(self.0) };
    }
}

unsafe extern "C" fn on_update(data: *mut c_void) {
    // SAFETY: `data` is the `Shared` the render thread holds for longer than any context lives.
    unsafe { &*(data as *const Shared) }.poke();
}

fn param(type_: sys::mpv_render_param_type, data: *const c_void) -> sys::mpv_render_param {
    sys::mpv_render_param { type_, data: data as *mut c_void }
}

const END: sys::mpv_render_param = sys::mpv_render_param { type_: 0, data: std::ptr::null_mut() };

/// Whether what mpv wants drawn is its last picture again, not a new one. If so it is taken without
/// being drawn: left there, mpv's video thread would wait 200 ms for it.
fn take_redraw(ctx: *mut sys::mpv_render_context) -> bool {
    let mut info = sys::mpv_render_frame_info { flags: 0, target_time: 0 };
    let ask = param(
        sys::mpv_render_param_type_MPV_RENDER_PARAM_NEXT_FRAME_INFO,
        &mut info as *mut _ as *const c_void,
    );
    // SAFETY: a live context, on its thread; `info` is what this parameter fills in.
    let known = unsafe { sys::mpv_render_context_get_info(ctx, ask) } >= 0;
    let redraw = sys::mpv_render_frame_info_flag_MPV_RENDER_FRAME_INFO_REDRAW as u64;
    if !known || info.flags & redraw == 0 {
        return false;
    }
    let (skip, block): (i32, i32) = (1, 0);
    let mut params = [
        param(
            sys::mpv_render_param_type_MPV_RENDER_PARAM_SKIP_RENDERING,
            &skip as *const i32 as *const c_void,
        ),
        param(
            sys::mpv_render_param_type_MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME,
            &block as *const i32 as *const c_void,
        ),
        END,
    ];
    // SAFETY: as above; nothing is drawn, so no target is needed.
    unsafe { sys::mpv_render_context_render(ctx, params.as_mut_ptr()) };
    true
}

/// A video's size and the exact MPV file/deck it was read on.
type VideoSize = ((u32, u32), FrameSourceToken);

/// The decoded-frame history belongs to each MPV context, not to the shared output box.
fn reset_frame_state_for_source(
    previous_source: &mut Option<FrameSourceToken>,
    source: FrameSourceToken,
    drawn: &mut Option<(u32, u32)>,
    have: &mut bool,
) -> bool {
    if *previous_source == Some(source) {
        return false;
    }
    *previous_source = Some(source);
    *drawn = None;
    *have = false;
    true
}

/// The contexts and whatever they draw into. Field order is drop order: mpv's contexts go while
/// the GL context they were made in is still current.
struct Out {
    ctx: [Option<Ctx>; 2],
    /// A source slot whose context mpv refused, so it is not asked again on every wake.
    refused: [bool; 2],
    gl: Option<Gl>,
    /// The video's own size and the source slot it was read on, read off this thread (`off_thread`), and
    /// when it was last asked for.
    video: Arc<Mutex<Option<VideoSize>>>,
    /// At most one off-thread MPV dimension query may be outstanding for this renderer.
    video_size_pending: Arc<AtomicBool>,
    asked: Option<(FrameSourceToken, Instant)>,
    last_glow: Option<Instant>,
}

struct ResetPending(Arc<AtomicBool>);

impl Drop for ResetPending {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

impl Out {
    fn new(s: &Shared) -> Result<Self, String> {
        let gl = match s.render_mode {
            FrameRenderMode::Auto => match Gl::new() {
                Ok(gl) => Some(gl),
                Err(error) => {
                    tracing::warn!(%error, "video frames: no GL context, rendering in software");
                    None
                }
            },
            FrameRenderMode::OpenGl => Some(Gl::new().map_err(|error| {
                format!("OpenGL was requested, but its context could not be initialized: {error}")
            })?),
            FrameRenderMode::Software => None,
        };
        tracing::info!(
            renderer = if gl.is_some() { "opengl" } else { "software" },
            mode = ?s.render_mode,
            "video frames: render backend selected"
        );
        let mut out = Out {
            ctx: [None, None],
            refused: [false; 2],
            gl,
            video: Arc::default(),
            video_size_pending: Arc::new(AtomicBool::new(false)),
            asked: None,
            last_glow: None,
        };
        out.ensure(s)?;
        Ok(out)
    }

    /// A render context for every source slot that has none yet.
    fn ensure(&mut self, s: &Shared) -> Result<(), String> {
        for slot in 0..2 {
            if self.ctx[slot].is_some() || self.refused[slot] {
                continue;
            }
            let Some(mpv) = s.source.mpv_for_slot(slot) else { continue };
            let mut init = sys::mpv_opengl_init_params {
                get_proc_address: Some(gl_proc),
                get_proc_address_ctx: std::ptr::null_mut(),
            };
            let mut params = Vec::with_capacity(4);
            if self.gl.is_some() {
                params.push(param(1, c"opengl".as_ptr().cast()));
                params.push(param(2, (&raw mut init).cast()));
                match s.display {
                    Some((true, p)) => params.push(param(9, p as *const c_void)),
                    Some((false, p)) => params.push(param(8, p as *const c_void)),
                    None => {}
                }
            } else {
                params.push(param(1, c"sw".as_ptr().cast()));
            }
            params.push(END);
            let mut ctx = std::ptr::null_mut();
            // SAFETY: a live handle (the source outlives this thread), a terminated parameter list
            // whose pointers outlive the call, and on the GL thread with its context current.
            let err = unsafe {
                sys::mpv_render_context_create(&mut ctx, mpv.ctx.as_ptr(), params.as_mut_ptr())
            };
            if err < 0 && self.gl.is_some() {
                // Normal playback may fall back to software; strict V1 OpenGL must not.
                let error = sys::mpv_error_str(err).to_string();
                if s.render_mode == FrameRenderMode::OpenGl {
                    return Err(format!(
                        "MPV refused the requested OpenGL render context: {error}"
                    ));
                }
                tracing::warn!(slot, %error, "video frames: mpv refused GL, rendering in software");
                self.ctx = [None, None];
                self.gl = None;
                return self.ensure(s);
            }
            if err < 0 {
                let error = sys::mpv_error_str(err).to_string();
                if s.render_mode != FrameRenderMode::Auto {
                    return Err(format!("MPV refused the requested render context: {error}"));
                }
                tracing::warn!(slot, %error, "video frames: no context");
                self.refused[slot] = true;
                continue;
            }
            tracing::debug!(
                slot,
                renderer = if self.gl.is_some() { "opengl" } else { "software" },
                "video frames: MPV render context created"
            );
            // SAFETY: `s` outlives every context (see `on_update`).
            unsafe {
                sys::mpv_render_context_set_update_callback(
                    ctx,
                    Some(on_update),
                    s as *const Shared as *mut c_void,
                )
            };
            self.ctx[slot] = Some(Ctx(ctx));
        }
        Ok(())
    }

    /// Claim the single asynchronous MPV dimension query slot.
    fn claim_video_size_query(&self) -> bool {
        self.video_size_pending
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
    }

    /// Resolve the active source context, retrying once if a deck was just published.
    fn active_context(
        &mut self,
        s: &Shared,
    ) -> Result<(usize, *mut sys::mpv_render_context), String> {
        self.ensure(s)?;
        let mut slot = s.source.active_slot();
        let mut ctx = self.ctx.get(slot).and_then(|ctx| ctx.as_ref()).map(|c| c.0);
        if ctx.is_none() {
            // A second deck may be published just after the first ensure pass. Re-check once on
            // this render thread before treating the active slot as a real failure.
            self.ensure(s)?;
            slot = s.source.active_slot();
            ctx = self.ctx.get(slot).and_then(|ctx| ctx.as_ref()).map(|c| c.0);
        }
        ctx.map(|ctx| (slot, ctx)).ok_or_else(|| {
            format!(
                "no MPV render context is available for active source slot {slot} in {:?} mode",
                s.render_mode
            )
        })
    }

    /// Wait for something to draw, draw it, hand it over; return once the picture has been off
    /// screen for [`IDLE_GRACE`].
    fn pump(&mut self, s: &Arc<Shared>) -> Result<(), String> {
        let mut drawn: Option<(u32, u32)> = None;
        let mut drawn_source = None;
        // The active MPV context has drawn a frame since this source file became active.
        let mut have = false;
        loop {
            let (size, glow) = {
                let mut c = s.ctl.lock().unwrap();
                while !c.dirty && c.size == drawn {
                    if c.size.is_some() {
                        c = s.cv.wait(c).unwrap();
                        continue;
                    }
                    let gone = c.hidden_at.map_or(IDLE_GRACE, |t| t.elapsed());
                    let Some(left) = IDLE_GRACE.checked_sub(gone).filter(|d| !d.is_zero()) else {
                        c.ready = false;
                        return Ok(());
                    };
                    c = s.cv.wait_timeout(c, left).unwrap().0;
                }
                c.dirty = false;
                (c.size, c.glow)
            };
            let (slot, ctx) = self.active_context(s)?;
            // A replacement command invalidates the old file immediately, before MPV emits
            // FileLoaded. Do not let a frame from the outgoing file acquire the new generation
            // during that gap.
            if !s.source.source_ready(slot) {
                continue;
            }
            let source = FrameSourceToken { slot, generation: s.source.source_generation(slot) };
            if reset_frame_state_for_source(&mut drawn_source, source, &mut drawn, &mut have) {
                self.last_glow = None;
            }
            // SAFETY: a live context, on its thread.
            let flags = unsafe { sys::mpv_render_context_update(ctx) };
            let fresh = flags & sys::mpv_render_update_flag_MPV_RENDER_UPDATE_FRAME as u64 != 0;
            let resized = size != drawn;
            drawn = size;
            have &= size.is_some();
            // A resize redraws mpv's current frame; with none yet (the track is still being
            // added) that would be a black picture standing in for the cover.
            let Some(size) = size.filter(|_| fresh || (resized && have)) else {
                continue;
            };
            // Nor is a redraw a frame while mpv has drawn none: it has nothing to draw again yet.
            if !have && take_redraw(ctx) {
                continue;
            }
            let target = target(size, self.video_size(s, source));
            let glow = glow && self.last_glow.is_none_or(|t| t.elapsed() >= GLOW_EVERY);
            if glow {
                self.last_glow = Some(Instant::now());
            }
            let frame = match &mut self.gl {
                Some(gl) => gl.render(ctx, target, glow, &s.on_glow),
                None => self.render_sw(ctx, target, glow, s),
            };
            // No `report_swap`: once reported, mpv waits for a report after every frame, and a
            // readback that fails would stall it to its timeout.
            // Drawn even if the readback failed: a redraw then brings the picture.
            have = true;
            // The deck or file may have changed while MPV rendered. Do not enqueue a frame
            // produced by a source that is no longer active.
            if s.source.active_slot() != source.slot
                || !s.source.source_ready(source.slot)
                || s.source.source_generation(source.slot) != source.generation
            {
                continue;
            }
            if let Some(mut frame) = frame {
                frame.source_token = Some(source);
                (s.on_frame)(frame);
            }
        }
    }

    /// `dwidth` x `dheight` of the source slot's video, re-read now and then off this thread; the
    /// last answer meanwhile, none until the first.
    fn video_size(&mut self, s: &Arc<Shared>, source: FrameSourceToken) -> Option<(u32, u32)> {
        let stale =
            self.asked.is_none_or(|(last, at)| last != source || at.elapsed() >= SIZE_EVERY);
        if stale && self.claim_video_size_query() {
            self.asked = Some((source, Instant::now()));
            let video = self.video.clone();
            let pending = self.video_size_pending.clone();
            if let Err(error) = off_thread(s, move |s| {
                let _reset_pending = ResetPending(pending);
                let size = s.source.mpv_for_slot(source.slot).and_then(|mpv| {
                    let read =
                        |k| mpv.get_property::<i64>(k).ok().filter(|&v| v > 0).map(|v| v as u32);
                    read("dwidth").zip(read("dheight"))
                });
                *video.lock().unwrap() = size.map(|v| (v, source));
            }) {
                self.video_size_pending.store(false, Ordering::Release);
                // Keep the attempt timestamp so a resource-exhaustion failure does not retry
                // thread creation on every delivered frame.
                tracing::warn!(%error, "video frames: could not schedule source-size query");
            }
        }
        let known = *self.video.lock().unwrap();
        known.filter(|(_, token)| *token == source).map(|(v, _)| v)
    }

    fn render_sw(
        &mut self,
        ctx: *mut sys::mpv_render_context,
        (w, h): (u32, u32),
        glow: bool,
        s: &Shared,
    ) -> Option<VideoFrame> {
        let mut bgra = vec![0u8; w as usize * h as usize * 4];
        let mut size = [w as i32, h as i32];
        let mut stride = w as usize * 4;
        let mut params = [
            param(17, (&raw mut size).cast()),
            param(18, c"bgr0".as_ptr().cast()),
            param(19, (&raw mut stride).cast()),
            param(20, bgra.as_mut_ptr().cast()),
            END,
        ];
        // SAFETY: the buffer holds `h` rows of `stride` bytes and outlives the call.
        if unsafe { sys::mpv_render_context_render(ctx, params.as_mut_ptr()) } < 0 {
            return None;
        }
        // Its fourth byte is garbage, and the window blends with it. (`bgra` would not do: mpv
        // does not promise opaque letterbox bars in it either.)
        for px in bgra.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
        if glow {
            if let Some((gw, gh, rgba)) = shrink(&bgra, w as usize, h as usize, w as usize * 4, 128)
            {
                (s.on_glow)(bottom_up_rgba_to_bgra(gw, gh, &rgba));
            }
        }
        Some(VideoFrame { width: w, height: h, bgra, source_token: None })
    }
}

/// `shrink`'s RGBA rows bottom-up, as a top-first BGRA frame.
fn bottom_up_rgba_to_bgra(w: usize, h: usize, rgba: &[u8]) -> VideoFrame {
    let mut bgra = Vec::with_capacity(rgba.len());
    for row in rgba.chunks_exact(w * 4).rev() {
        for p in row.as_chunks::<4>().0 {
            bgra.extend_from_slice(&[p[2], p[1], p[0], 255]);
        }
    }
    VideoFrame { width: w as u32, height: h as u32, bgra, source_token: None }
}

/// The render target for a box of `size` device pixels: the box's shape (mpv letterboxes a video
/// of another), no bigger than the box, than [`MAX`], or than needed to show every pixel of a
/// `video`-sized source.
fn target((bw, bh): (u32, u32), video: Option<(u32, u32)>) -> (u32, u32) {
    let (bw, bh) = (bw.max(1) as f64, bh.max(1) as f64);
    let mut s = (MAX.0 / bw).min(MAX.1 / bh).min(1.);
    if let Some((vw, vh)) = video {
        // Fitted into the box, the video covers a `fit` share of it: the target needs only
        // `1 / fit` of the box for the video to land at its own size.
        s = s.min((vw as f64 / bw).max(vh as f64 / bh));
    }
    ((bw * s).round().max(1.) as u32, (bh * s).round().max(1.) as u32)
}

unsafe extern "C" fn gl_proc(_: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY: mpv hands a NUL-terminated name.
    platform::proc(unsafe { CStr::from_ptr(name) })
}

// --- GL ----------------------------------------------------------------------------------------

const GL_FRAMEBUFFER: u32 = 0x8D40;
const GL_READ_FRAMEBUFFER: u32 = 0x8CA8;
const GL_DRAW_FRAMEBUFFER: u32 = 0x8CA9;
const GL_RENDERBUFFER: u32 = 0x8D41;
const GL_RGBA8: u32 = 0x8058;
const GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;
const GL_COLOR_BUFFER_BIT: u32 = 0x4000;
const GL_LINEAR: u32 = 0x2601;
const GL_BGRA: u32 = 0x80E1;
const GL_UNSIGNED_BYTE: u32 = 0x1401;
const GL_SCISSOR_TEST: u32 = 0x0C11;
const GL_PIXEL_PACK_BUFFER: u32 = 0x88EB;
const GL_STREAM_READ: u32 = 0x88E1;
const GL_MAP_READ_BIT: u32 = 0x0001;
const GL_PACK_ALIGNMENT: u32 = 0x0D05;
const GL_SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
const GL_ALREADY_SIGNALED: u32 = 0x911A;
const GL_CONDITION_SATISFIED: u32 = 0x911C;
const GL_WAIT_FAILED: u32 = 0x911D;

/// The GL calls this needs, resolved through the context's own loader.
#[allow(non_snake_case)]
struct GlFns {
    GenFramebuffers: unsafe extern "system" fn(i32, *mut u32),
    DeleteFramebuffers: unsafe extern "system" fn(i32, *const u32),
    BindFramebuffer: unsafe extern "system" fn(u32, u32),
    GenRenderbuffers: unsafe extern "system" fn(i32, *mut u32),
    DeleteRenderbuffers: unsafe extern "system" fn(i32, *const u32),
    BindRenderbuffer: unsafe extern "system" fn(u32, u32),
    RenderbufferStorage: unsafe extern "system" fn(u32, u32, i32, i32),
    FramebufferRenderbuffer: unsafe extern "system" fn(u32, u32, u32, u32),
    BlitFramebuffer: unsafe extern "system" fn(i32, i32, i32, i32, i32, i32, i32, i32, u32, u32),
    GenBuffers: unsafe extern "system" fn(i32, *mut u32),
    DeleteBuffers: unsafe extern "system" fn(i32, *const u32),
    BindBuffer: unsafe extern "system" fn(u32, u32),
    BufferData: unsafe extern "system" fn(u32, isize, *const c_void, u32),
    MapBufferRange: unsafe extern "system" fn(u32, isize, isize, u32) -> *mut c_void,
    UnmapBuffer: unsafe extern "system" fn(u32) -> u8,
    ReadPixels: unsafe extern "system" fn(i32, i32, i32, i32, u32, u32, *mut c_void),
    PixelStorei: unsafe extern "system" fn(u32, i32),
    FenceSync: unsafe extern "system" fn(u32, u32) -> *const c_void,
    ClientWaitSync: unsafe extern "system" fn(*const c_void, u32, u64) -> u32,
    DeleteSync: unsafe extern "system" fn(*const c_void),
    ColorMask: unsafe extern "system" fn(u8, u8, u8, u8),
    ClearColor: unsafe extern "system" fn(f32, f32, f32, f32),
    Clear: unsafe extern "system" fn(u32),
    Disable: unsafe extern "system" fn(u32),
    Flush: unsafe extern "system" fn(),
}

impl GlFns {
    // The transmute's target is the field it fills, where the signature is written down once.
    #[allow(clippy::missing_transmute_annotations)]
    fn load() -> Result<Self, String> {
        macro_rules! f {
            ($name:literal) => {{
                let p = platform::proc(
                    CStr::from_bytes_with_nul(concat!($name, "\0").as_bytes()).unwrap(),
                );
                if p.is_null() {
                    return Err(format!("{} missing", $name));
                }
                // SAFETY: the loader's pointer for this name, cast to its signature in the field.
                unsafe { std::mem::transmute::<*mut c_void, _>(p) }
            }};
        }
        Ok(GlFns {
            GenFramebuffers: f!("glGenFramebuffers"),
            DeleteFramebuffers: f!("glDeleteFramebuffers"),
            BindFramebuffer: f!("glBindFramebuffer"),
            GenRenderbuffers: f!("glGenRenderbuffers"),
            DeleteRenderbuffers: f!("glDeleteRenderbuffers"),
            BindRenderbuffer: f!("glBindRenderbuffer"),
            RenderbufferStorage: f!("glRenderbufferStorage"),
            FramebufferRenderbuffer: f!("glFramebufferRenderbuffer"),
            BlitFramebuffer: f!("glBlitFramebuffer"),
            GenBuffers: f!("glGenBuffers"),
            DeleteBuffers: f!("glDeleteBuffers"),
            BindBuffer: f!("glBindBuffer"),
            BufferData: f!("glBufferData"),
            MapBufferRange: f!("glMapBufferRange"),
            UnmapBuffer: f!("glUnmapBuffer"),
            ReadPixels: f!("glReadPixels"),
            PixelStorei: f!("glPixelStorei"),
            FenceSync: f!("glFenceSync"),
            ClientWaitSync: f!("glClientWaitSync"),
            DeleteSync: f!("glDeleteSync"),
            ColorMask: f!("glColorMask"),
            ClearColor: f!("glClearColor"),
            Clear: f!("glClear"),
            Disable: f!("glDisable"),
            Flush: f!("glFlush"),
        })
    }
}

/// An offscreen GL context with the framebuffer mpv draws into, the buffer it is read back
/// through, and the glow's chain of halving framebuffers.
struct Gl {
    // Before `context`: its names are freed while the context is still current.
    fns: GlFns,
    /// `(framebuffer, renderbuffer, pack buffer)` and the size they were made for.
    target: Option<(u32, u32, u32, (u32, u32))>,
    /// The glow's levels, `(framebuffer, renderbuffer, w, h)`, largest first.
    levels: Vec<(u32, u32, u32, u32)>,
    /// A glow blit is waiting to be read back, a frame after it was made.
    glow_pending: bool,
    _context: platform::Context,
}

impl Gl {
    fn new() -> Result<Self, String> {
        let context = platform::Context::new()?;
        let fns = GlFns::load()?;
        Ok(Gl { fns, target: None, levels: Vec::new(), glow_pending: false, _context: context })
    }

    fn free_target(&mut self) {
        let gl = &self.fns;
        if let Some((fbo, rb, pbo, _)) = self.target.take() {
            // SAFETY: names made in this context, which is current on this thread.
            unsafe {
                (gl.DeleteFramebuffers)(1, &fbo);
                (gl.DeleteRenderbuffers)(1, &rb);
                (gl.DeleteBuffers)(1, &pbo);
            }
        }
        for (fbo, rb, ..) in self.levels.drain(..) {
            // SAFETY: as above.
            unsafe {
                (gl.DeleteFramebuffers)(1, &fbo);
                (gl.DeleteRenderbuffers)(1, &rb);
            }
        }
        self.glow_pending = false;
    }

    /// A framebuffer with one RGBA8 renderbuffer of `w` x `h`.
    fn framebuffer(&self, w: u32, h: u32) -> (u32, u32) {
        let gl = &self.fns;
        let (mut fbo, mut rb) = (0, 0);
        // SAFETY: plain object creation in the current context.
        unsafe {
            (gl.GenFramebuffers)(1, &mut fbo);
            (gl.GenRenderbuffers)(1, &mut rb);
            (gl.BindRenderbuffer)(GL_RENDERBUFFER, rb);
            (gl.RenderbufferStorage)(GL_RENDERBUFFER, GL_RGBA8, w as i32, h as i32);
            (gl.BindFramebuffer)(GL_FRAMEBUFFER, fbo);
            (gl.FramebufferRenderbuffer)(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb);
        }
        (fbo, rb)
    }

    /// The target, the pack buffer and the glow chain for a `w` x `h` picture.
    fn resize(&mut self, w: u32, h: u32) -> u32 {
        if let Some((fbo, _, _, at)) = self.target {
            if at == (w, h) {
                return fbo;
            }
        }
        self.free_target();
        let (fbo, rb) = self.framebuffer(w, h);
        let gl = &self.fns;
        let mut pbo = 0;
        // SAFETY: plain object creation in the current context.
        unsafe {
            (gl.GenBuffers)(1, &mut pbo);
            (gl.BindBuffer)(GL_PIXEL_PACK_BUFFER, pbo);
            let n = w as isize * h as isize * 4;
            (gl.BufferData)(GL_PIXEL_PACK_BUFFER, n, std::ptr::null(), GL_STREAM_READ);
            (gl.BindBuffer)(GL_PIXEL_PACK_BUFFER, 0);
        }
        self.target = Some((fbo, rb, pbo, (w, h)));
        // Halving, so every pixel counts towards the glow: one blit that far down would skip
        // most of them and shimmer.
        let (mut lw, mut lh) = (w, h);
        while lw > GLOW_MAX_W {
            (lw, lh) = (lw.div_ceil(2), lh.div_ceil(2).max(1));
            let (f, r) = self.framebuffer(lw, lh);
            self.levels.push((f, r, lw, lh));
        }
        fbo
    }

    /// One frame: mpv draws, alpha is set to 1, the frame comes back through the pack buffer.
    fn render(
        &mut self,
        ctx: *mut sys::mpv_render_context,
        (w, h): (u32, u32),
        glow: bool,
        on_glow: &Sink,
    ) -> Option<VideoFrame> {
        // The last glow blit, finished on the GPU long ago, so this read costs no stall.
        if std::mem::take(&mut self.glow_pending) {
            if let Some(&(fbo, _, lw, lh)) = self.levels.last() {
                let mut bgra = vec![0u8; lw as usize * lh as usize * 4];
                let gl = &self.fns;
                // SAFETY: the buffer holds lw*lh BGRA pixels, rows need no padding at alignment 4.
                unsafe {
                    (gl.BindFramebuffer)(GL_READ_FRAMEBUFFER, fbo);
                    (gl.PixelStorei)(GL_PACK_ALIGNMENT, 4);
                    let at = bgra.as_mut_ptr().cast();
                    (gl.ReadPixels)(0, 0, lw as i32, lh as i32, GL_BGRA, GL_UNSIGNED_BYTE, at);
                }
                on_glow(VideoFrame { width: lw, height: lh, bgra, source_token: None });
            }
        }
        let fbo = self.resize(w, h);
        let mut target = sys::mpv_opengl_fbo {
            fbo: fbo as i32,
            w: w as i32,
            h: h as i32,
            internal_format: GL_RGBA8 as i32,
        };
        // Unflipped: mpv then draws the video's top row at the framebuffer's row 0, which is the
        // row a read gives first.
        let mut flip: i32 = 0;
        let mut params =
            [param(3, (&raw mut target).cast()), param(4, (&raw mut flip).cast()), END];
        // SAFETY: a live context on its thread, the parameters outlive the call.
        if unsafe { sys::mpv_render_context_render(ctx, params.as_mut_ptr()) } < 0 {
            return None;
        }
        let (gl, pbo) = (&self.fns, self.target.map_or(0, |t| t.2));
        let n = w as usize * h as usize * 4;
        // SAFETY: the context is current and every name is one of its own.
        let sync = unsafe {
            // mpv may leave a scissor on, and its alpha is not ours to trust.
            (gl.Disable)(GL_SCISSOR_TEST);
            (gl.BindFramebuffer)(GL_FRAMEBUFFER, fbo);
            (gl.ColorMask)(0, 0, 0, 1);
            (gl.ClearColor)(0., 0., 0., 1.);
            (gl.Clear)(GL_COLOR_BUFFER_BIT);
            (gl.ColorMask)(1, 1, 1, 1);
            (gl.BindFramebuffer)(GL_READ_FRAMEBUFFER, fbo);
            (gl.BindBuffer)(GL_PIXEL_PACK_BUFFER, pbo);
            (gl.PixelStorei)(GL_PACK_ALIGNMENT, 4);
            (gl.ReadPixels)(
                0,
                0,
                w as i32,
                h as i32,
                GL_BGRA,
                GL_UNSIGNED_BYTE,
                std::ptr::null_mut(),
            );
            (gl.BindBuffer)(GL_PIXEL_PACK_BUFFER, 0);
            let sync = (gl.FenceSync)(GL_SYNC_GPU_COMMANDS_COMPLETE, 0);
            (gl.Flush)();
            sync
        };
        if glow && !self.levels.is_empty() {
            let mut src = (fbo, w, h);
            // SAFETY: as above.
            unsafe {
                for &(dst, _, lw, lh) in &self.levels {
                    (gl.BindFramebuffer)(GL_READ_FRAMEBUFFER, src.0);
                    (gl.BindFramebuffer)(GL_DRAW_FRAMEBUFFER, dst);
                    let (sw, sh) = (src.1 as i32, src.2 as i32);
                    let (dw, dh) = (lw as i32, lh as i32);
                    (gl.BlitFramebuffer)(
                        0,
                        0,
                        sw,
                        sh,
                        0,
                        0,
                        dw,
                        dh,
                        GL_COLOR_BUFFER_BIT,
                        GL_LINEAR,
                    );
                    src = (dst, lw, lh);
                }
                (gl.Flush)();
            }
            self.glow_pending = true;
        }
        // Polled with a sleep rather than waited on: a driver may spin in a blocking wait. The read
        // lands within a millisecond or two of the GPU finishing it.
        let waited = Instant::now();
        let done = loop {
            // SAFETY: a live fence.
            match unsafe { (gl.ClientWaitSync)(sync, 0, 0) } {
                GL_ALREADY_SIGNALED | GL_CONDITION_SATISFIED => break true,
                GL_WAIT_FAILED => break false,
                _ if waited.elapsed() > Duration::from_millis(250) => break false,
                _ => std::thread::sleep(Duration::from_millis(1)),
            }
        };
        let mut frame = None;
        // SAFETY: the fence is ours; the buffer holds n bytes, mapped only for the copy.
        unsafe {
            (gl.DeleteSync)(sync);
            (gl.BindBuffer)(GL_PIXEL_PACK_BUFFER, pbo);
            let p = if done {
                (gl.MapBufferRange)(GL_PIXEL_PACK_BUFFER, 0, n as isize, GL_MAP_READ_BIT)
            } else {
                std::ptr::null_mut()
            };
            if !p.is_null() {
                let bgra = std::slice::from_raw_parts(p as *const u8, n).to_vec();
                (gl.UnmapBuffer)(GL_PIXEL_PACK_BUFFER);
                frame = Some(VideoFrame { width: w, height: h, bgra, source_token: None });
            }
            (gl.BindBuffer)(GL_PIXEL_PACK_BUFFER, 0);
        }
        frame
    }
}

impl Drop for Gl {
    fn drop(&mut self) {
        self.free_target();
    }
}

// --- Platform contexts -------------------------------------------------------------------------
// Each: `Context::new` makes an offscreen context current on the calling thread, dropping it
// releases it, and `proc` resolves GL functions for it.

#[cfg(target_os = "linux")]
mod platform {
    //! EGL without a window: Mesa's surfaceless platform first, the default display otherwise.
    //! Loaded at run time, so a machine without libEGL still plays videos (in software).
    use std::ffi::{c_char, c_void, CStr};
    use std::path::{Path, PathBuf};
    use std::sync::{Once, OnceLock};

    type Display = *mut c_void;
    type Ptr = *mut c_void;

    const EGL_PLATFORM_SURFACELESS_MESA: u32 = 0x31DD;
    const EGL_OPENGL_API: u32 = 0x30A2;
    const EGL_SURFACE_TYPE: i32 = 0x3033;
    const EGL_PBUFFER_BIT: i32 = 0x0001;
    const EGL_RENDERABLE_TYPE: i32 = 0x3040;
    const EGL_OPENGL_BIT: i32 = 0x0008;
    const EGL_NONE: i32 = 0x3038;

    #[allow(non_snake_case)]
    struct Egl {
        GetProcAddress: unsafe extern "C" fn(*const c_char) -> Ptr,
        GetDisplay: unsafe extern "C" fn(Ptr) -> Display,
        Initialize: unsafe extern "C" fn(Display, *mut i32, *mut i32) -> u32,
        BindAPI: unsafe extern "C" fn(u32) -> u32,
        ChooseConfig: unsafe extern "C" fn(Display, *const i32, *mut Ptr, i32, *mut i32) -> u32,
        CreateContext: unsafe extern "C" fn(Display, Ptr, Ptr, *const i32) -> Ptr,
        MakeCurrent: unsafe extern "C" fn(Display, Ptr, Ptr, Ptr) -> u32,
        DestroyContext: unsafe extern "C" fn(Display, Ptr) -> u32,
        ReleaseThread: unsafe extern "C" fn() -> u32,
        /// libglvnd's GL library, for core functions an EGL older than 1.5 does not hand out.
        gl: usize,
    }

    // SAFETY: function pointers and a library handle, all process-wide.
    unsafe impl Send for Egl {}
    unsafe impl Sync for Egl {}

    // The transmute's target is the field it fills, as in `GlFns::load`.
    #[allow(clippy::missing_transmute_annotations)]
    fn egl() -> Option<&'static Egl> {
        static EGL: OnceLock<Option<Egl>> = OnceLock::new();
        // SAFETY: dlopen/dlsym, each symbol cast to its EGL signature.
        EGL.get_or_init(|| unsafe {
            let h = libc::dlopen(c"libEGL.so.1".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
            if h.is_null() {
                return None;
            }
            macro_rules! f {
                ($name:literal) => {{
                    let p = libc::dlsym(h, $name.as_ptr());
                    if p.is_null() {
                        return None;
                    }
                    std::mem::transmute::<*mut c_void, _>(p)
                }};
            }
            let gl = libc::dlopen(c"libOpenGL.so.0".as_ptr(), libc::RTLD_LAZY | libc::RTLD_LOCAL);
            Some(Egl {
                GetProcAddress: f!(c"eglGetProcAddress"),
                GetDisplay: f!(c"eglGetDisplay"),
                Initialize: f!(c"eglInitialize"),
                BindAPI: f!(c"eglBindAPI"),
                ChooseConfig: f!(c"eglChooseConfig"),
                CreateContext: f!(c"eglCreateContext"),
                MakeCurrent: f!(c"eglMakeCurrent"),
                DestroyContext: f!(c"eglDestroyContext"),
                ReleaseThread: f!(c"eglReleaseThread"),
                gl: gl as usize,
            })
        })
        .as_ref()
    }

    pub struct Context {
        display: Display,
        context: Ptr,
    }

    impl Context {
        pub fn new() -> Result<Self, String> {
            static VENDORS: Once = Once::new();
            let mut first = None;
            VENDORS.call_once(|| first = Some(with_vendors(Self::make)));
            first.unwrap_or_else(Self::make)
        }

        fn make() -> Result<Self, String> {
            let egl = egl().ok_or("no libEGL")?;
            type PlatformDisplay = unsafe extern "C" fn(u32, Ptr, *const i32) -> Display;
            // SAFETY: EGL calls with their documented arguments, on this thread.
            unsafe {
                let gpd = (egl.GetProcAddress)(c"eglGetPlatformDisplayEXT".as_ptr());
                let mut d = std::ptr::null_mut();
                if !gpd.is_null() {
                    let gpd = std::mem::transmute::<Ptr, PlatformDisplay>(gpd);
                    d = gpd(EGL_PLATFORM_SURFACELESS_MESA, std::ptr::null_mut(), std::ptr::null());
                }
                let up = |d: Display| {
                    !d.is_null()
                        && (egl.Initialize)(d, std::ptr::null_mut(), std::ptr::null_mut()) != 0
                };
                if !up(d) {
                    d = (egl.GetDisplay)(std::ptr::null_mut());
                    if !up(d) {
                        return Err("EGL: no display".into());
                    }
                }
                if (egl.BindAPI)(EGL_OPENGL_API) == 0 {
                    return Err("EGL: no desktop GL".into());
                }
                let attrs = [
                    EGL_SURFACE_TYPE,
                    EGL_PBUFFER_BIT,
                    EGL_RENDERABLE_TYPE,
                    EGL_OPENGL_BIT,
                    EGL_NONE,
                ];
                let (mut config, mut n) = (std::ptr::null_mut(), 0);
                (egl.ChooseConfig)(d, attrs.as_ptr(), &mut config, 1, &mut n);
                let config = if n > 0 { config } else { std::ptr::null_mut() };
                let context =
                    (egl.CreateContext)(d, config, std::ptr::null_mut(), std::ptr::null());
                if context.is_null() {
                    return Err("EGL: no context".into());
                }
                let none = std::ptr::null_mut();
                if (egl.MakeCurrent)(d, none, none, context) == 0 {
                    (egl.DestroyContext)(d, context);
                    return Err("EGL: surfaceless contexts unsupported".into());
                }
                Ok(Context { display: d, context })
            }
        }
    }

    /// The NVIDIA driver's own EGL vendor file, when that driver is running and nobody chose the
    /// vendors already.
    fn nvidia_vendor() -> Option<PathBuf> {
        let chosen = ["__EGL_VENDOR_LIBRARY_FILENAMES", "__EGL_VENDOR_LIBRARY_DIRS"];
        if chosen.iter().any(|v| std::env::var_os(v).is_some())
            || !Path::new("/proc/driver/nvidia/version").exists()
        {
            return None;
        }
        ["/etc/glvnd/egl_vendor.d", "/usr/share/glvnd/egl_vendor.d"]
            .iter()
            .map(|d| Path::new(d).join("10_nvidia.json"))
            .find(|p| p.exists())
    }

    /// Runs the first EGL calls with only NVIDIA's vendor offered when its driver runs. glvnd
    /// loads every vendor it is offered on the first call and keeps them until the process exits
    /// (libmpv links libEGL, so it is never unloaded). Mesa's brings its gallium driver and LLVM,
    /// about 25 MB resident for good, LLVM marked never to unload, and under NVIDIA's driver it
    /// never draws: NVIDIA's vendor is asked first and serves the surfaceless display (measured,
    /// native/DECISIONS.md D133). The variable is read once, in this call, and taken away after.
    fn with_vendors<T>(make: impl FnOnce() -> T) -> T {
        let Some(file) = nvidia_vendor() else { return make() };
        // shortcut: C code reading the environment on another thread in this instant could see
        // it change (glibc before 2.40 frees the old array). It happens once, on the first video.
        std::env::set_var("__EGL_VENDOR_LIBRARY_FILENAMES", &file);
        let made = make();
        std::env::remove_var("__EGL_VENDOR_LIBRARY_FILENAMES");
        made
    }

    impl Drop for Context {
        fn drop(&mut self) {
            let Some(egl) = egl() else { return };
            let none = std::ptr::null_mut();
            // SAFETY: the context made current on this thread in `new`.
            unsafe {
                (egl.MakeCurrent)(self.display, none, none, none);
                (egl.DestroyContext)(self.display, self.context);
                (egl.ReleaseThread)();
            }
        }
    }

    pub fn proc(name: &CStr) -> *mut c_void {
        let Some(egl) = egl() else { return std::ptr::null_mut() };
        // SAFETY: lookups by name that return null when there is none.
        unsafe {
            let p = (egl.GetProcAddress)(name.as_ptr());
            if p.is_null() && egl.gl != 0 {
                libc::dlsym(egl.gl as *mut c_void, name.as_ptr())
            } else {
                p
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    //! CGL without a window: an accelerated 3.2 core context.
    use std::ffi::{c_void, CStr};

    #[link(name = "OpenGL", kind = "framework")]
    extern "C" {
        fn CGLChoosePixelFormat(attrs: *const i32, pix: *mut *mut c_void, n: *mut i32) -> i32;
        fn CGLDestroyPixelFormat(pix: *mut c_void) -> i32;
        fn CGLCreateContext(pix: *mut c_void, share: *mut c_void, ctx: *mut *mut c_void) -> i32;
        fn CGLDestroyContext(ctx: *mut c_void) -> i32;
        fn CGLSetCurrentContext(ctx: *mut c_void) -> i32;
    }

    const K_CGLPFA_ACCELERATED: i32 = 73;
    const K_CGLPFA_OPENGL_PROFILE: i32 = 99;
    const K_CGLOGLP_VERSION_3_2_CORE: i32 = 0x3200;

    pub struct Context(*mut c_void);

    impl Context {
        pub fn new() -> Result<Self, String> {
            let attrs =
                [K_CGLPFA_ACCELERATED, K_CGLPFA_OPENGL_PROFILE, K_CGLOGLP_VERSION_3_2_CORE, 0];
            let (mut pix, mut n, mut ctx) = (std::ptr::null_mut(), 0, std::ptr::null_mut());
            // SAFETY: CGL calls with their documented arguments, on this thread.
            unsafe {
                if CGLChoosePixelFormat(attrs.as_ptr(), &mut pix, &mut n) != 0 || pix.is_null() {
                    return Err("CGL: no pixel format".into());
                }
                let err = CGLCreateContext(pix, std::ptr::null_mut(), &mut ctx);
                CGLDestroyPixelFormat(pix);
                if err != 0 || ctx.is_null() {
                    return Err("CGL: no context".into());
                }
                if CGLSetCurrentContext(ctx) != 0 {
                    CGLDestroyContext(ctx);
                    return Err("CGL: could not make the context current".into());
                }
            }
            Ok(Context(ctx))
        }
    }

    impl Drop for Context {
        fn drop(&mut self) {
            // SAFETY: the context made current on this thread in `new`.
            unsafe {
                CGLSetCurrentContext(std::ptr::null_mut());
                CGLDestroyContext(self.0);
            }
        }
    }

    pub fn proc(name: &CStr) -> *mut c_void {
        // SAFETY: the OpenGL framework is linked, so its symbols resolve globally.
        unsafe { libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr()) }
    }
}

#[cfg(target_os = "windows")]
mod platform {
    //! WGL on a hidden window. The libmpv this app ships predates mpv's D3D11 render API (added in
    //! 4255130d, after the bundled build's 304426c39), so the picture goes through GL here too.
    use std::ffi::{c_void, CStr};
    use std::sync::OnceLock;

    use windows::core::{w, PCSTR};
    use windows::Win32::Foundation::{HMODULE, HWND};
    use windows::Win32::Graphics::Gdi::{GetDC, ReleaseDC, HDC};
    use windows::Win32::Graphics::OpenGL::{
        wglCreateContext, wglDeleteContext, wglGetProcAddress, wglMakeCurrent, ChoosePixelFormat,
        SetPixelFormat, HGLRC, PFD_DOUBLEBUFFER, PFD_DRAW_TO_WINDOW, PFD_MAIN_PLANE,
        PFD_SUPPORT_OPENGL, PFD_TYPE_RGBA, PIXELFORMATDESCRIPTOR,
    };
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WS_POPUP,
    };

    pub struct Context {
        hwnd: HWND,
        hdc: HDC,
        glrc: HGLRC,
    }

    impl Context {
        pub fn new() -> Result<Self, String> {
            // SAFETY: a window of a system class, never shown, owned and destroyed by this thread.
            unsafe {
                let hwnd = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("STATIC"),
                    w!(""),
                    WS_POPUP,
                    0,
                    0,
                    16,
                    16,
                    None,
                    None,
                    None,
                    None,
                )
                .map_err(|e| format!("WGL: no window: {e}"))?;
                let hdc = GetDC(Some(hwnd));
                let pfd = PIXELFORMATDESCRIPTOR {
                    nSize: size_of::<PIXELFORMATDESCRIPTOR>() as u16,
                    nVersion: 1,
                    dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
                    iPixelType: PFD_TYPE_RGBA,
                    cColorBits: 32,
                    iLayerType: PFD_MAIN_PLANE.0 as u8,
                    ..Default::default()
                };
                let fail = |why: String| {
                    ReleaseDC(Some(hwnd), hdc);
                    let _ = DestroyWindow(hwnd);
                    Err(why)
                };
                let format = ChoosePixelFormat(hdc, &pfd);
                if format == 0 || SetPixelFormat(hdc, format, &pfd).is_err() {
                    return fail("WGL: no pixel format".into());
                }
                let glrc = match wglCreateContext(hdc) {
                    Ok(c) => c,
                    Err(e) => return fail(format!("WGL: no context: {e}")),
                };
                if let Err(e) = wglMakeCurrent(hdc, glrc) {
                    let _ = wglDeleteContext(glrc);
                    return fail(format!("WGL: could not make the context current: {e}"));
                }
                Ok(Context { hwnd, hdc, glrc })
            }
        }
    }

    impl Drop for Context {
        fn drop(&mut self) {
            // SAFETY: everything made on this thread in `new`.
            unsafe {
                let _ = wglMakeCurrent(HDC::default(), HGLRC::default());
                let _ = wglDeleteContext(self.glrc);
                ReleaseDC(Some(self.hwnd), self.hdc);
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }

    pub fn proc(name: &CStr) -> *mut c_void {
        static GL32: OnceLock<usize> = OnceLock::new();
        let name = PCSTR(name.as_ptr().cast());
        // SAFETY: lookups by name. wglGetProcAddress answers only for functions past GL 1.1, and
        // some drivers return 1, 2, 3 or -1 instead of null for those it does not.
        unsafe {
            if let Some(f) = wglGetProcAddress(name) {
                let p = f as usize;
                if !matches!(p, 1 | 2 | 3 | usize::MAX) {
                    return p as *mut c_void;
                }
            }
            let gl32 = *GL32.get_or_init(|| {
                LoadLibraryA(windows::core::s!("opengl32.dll")).map_or(0, |h| h.0 as usize)
            });
            if gl32 == 0 {
                return std::ptr::null_mut();
            }
            GetProcAddress(HMODULE(gl32 as *mut c_void), name)
                .map_or(std::ptr::null_mut(), |f| f as *mut c_void)
        }
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
mod platform {
    use std::ffi::{c_void, CStr};

    pub struct Context;

    impl Context {
        pub fn new() -> Result<Self, String> {
            Err("no GL context on this platform".into())
        }
    }

    pub fn proc(_: &CStr) -> *mut c_void {
        std::ptr::null_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_source_slot_or_file_resets_the_previous_frames_history() {
        let first = FrameSourceToken { slot: 0, generation: 1 };
        let second_slot = FrameSourceToken { slot: 1, generation: 1 };
        let second_file = FrameSourceToken { slot: 1, generation: 2 };
        let (mut source, mut drawn, mut have) = (Some(first), Some((720, 720)), true);
        assert!(reset_frame_state_for_source(&mut source, second_slot, &mut drawn, &mut have));
        assert_eq!(source, Some(second_slot));
        assert_eq!(drawn, None);
        assert!(!have);

        drawn = Some((720, 720));
        have = true;
        assert!(
            reset_frame_state_for_source(&mut source, second_file, &mut drawn, &mut have),
            "a new file in the same deck also needs a clean first-frame state"
        );
        assert_eq!(drawn, None);
        assert!(!have);

        // A wake for the same source must not discard a frame that was already delivered.
        drawn = Some((720, 720));
        have = true;
        assert!(!reset_frame_state_for_source(&mut source, second_file, &mut drawn, &mut have));
        assert_eq!(drawn, Some((720, 720)));
        assert!(have);
    }

    #[test]
    fn the_target_keeps_the_box_shape_and_its_caps() {
        // A 16:9 box smaller than the cap: its own size.
        assert_eq!(target((1150, 647), None), (1150, 647));
        // Fullscreen: capped to 1280 wide, still the box's shape.
        assert_eq!(target((1920, 1080), None), (1280, 720));
        assert_eq!(target((1920, 1008), None), (1280, 672));
        // A 360p video in a big box needs no more than its own pixels.
        assert_eq!(target((1150, 647), Some((640, 360))), (640, 360));
        // A 4:3 video letterboxed in a 16:9 box: the target's height is the video's.
        assert_eq!(target((1600, 900), Some((640, 480))), (853, 480));
        // A box smaller than the video: the box.
        assert_eq!(target((400, 225), Some((1280, 720))), (400, 225));
    }

    #[test]
    fn the_software_glow_comes_out_top_first_bgra() {
        // shrink's output: RGBA, bottom row first. Bottom red, top blue.
        let rgba = [255, 0, 0, 255, 0, 0, 255, 255];
        let f = bottom_up_rgba_to_bgra(1, 2, &rgba);
        assert_eq!((f.width, f.height), (1, 2));
        assert_eq!(f.bgra, [255, 0, 0, 255, 0, 0, 255, 255]);
    }
}

#[cfg(test)]
mod renderer_failure_tests {
    use super::{renderer_failed, FrameRenderMode, FrameSource, Shared};
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::{mpsc, Arc, Condvar, Mutex};
    use std::thread::ThreadId;
    use std::time::Duration;

    struct VisibilityProbe {
        changed: mpsc::Sender<(bool, ThreadId)>,
    }

    impl FrameSource for VisibilityProbe {
        fn mpv_for_slot(&self, _slot: usize) -> Option<Arc<libmpv2::Mpv>> {
            None
        }

        fn active_slot(&self) -> usize {
            0
        }

        fn set_visible(&self, visible: bool) {
            let _ = self.changed.send((visible, std::thread::current().id()));
        }
    }

    #[test]
    fn renderer_failure_disables_video_visibility_off_the_render_thread() {
        let (changed, visibility) = mpsc::channel();
        let caller_thread = std::thread::current().id();
        let source: Arc<dyn FrameSource> = Arc::new(VisibilityProbe { changed });
        let mut ctl = super::Ctl::default();
        ctl.size = Some((640, 360));
        ctl.running = true;
        ctl.ready = true;
        let shared = Arc::new(Shared {
            source,
            render_mode: FrameRenderMode::OpenGl,
            display: None,
            on_frame: Box::new(|_| {}),
            on_glow: Box::new(|_| {}),
            ctl: Mutex::new(ctl),
            cv: Condvar::new(),
            vis: Mutex::new(()),
        });

        renderer_failed(&shared, "simulated renderer failure".into());

        let (visible, update_thread) = visibility.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(!visible, "a failed renderer must stop the source's video output");
        assert_ne!(update_thread, caller_thread, "MPV visibility must be changed off-thread");
        let ctl = shared.ctl.lock().unwrap();
        assert!(!ctl.ready);
        assert!(!ctl.running);
        assert_eq!(ctl.renderer_error.as_deref(), Some("simulated renderer failure"));
    }

    struct SwitchingSlotProbe {
        calls: AtomicUsize,
    }

    impl FrameSource for SwitchingSlotProbe {
        fn mpv_for_slot(&self, _slot: usize) -> Option<Arc<libmpv2::Mpv>> {
            None
        }

        fn active_slot(&self) -> usize {
            if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
                0
            } else {
                1
            }
        }

        fn set_visible(&self, _visible: bool) {}
    }

    struct SourceTokenProbe {
        slot: AtomicUsize,
        generations: [AtomicU64; 2],
        ready: AtomicBool,
    }

    impl FrameSource for SourceTokenProbe {
        fn mpv_for_slot(&self, _slot: usize) -> Option<Arc<libmpv2::Mpv>> {
            None
        }

        fn active_slot(&self) -> usize {
            self.slot.load(Ordering::SeqCst)
        }

        fn source_generation(&self, slot: usize) -> u64 {
            self.generations[slot].load(Ordering::Acquire)
        }

        fn source_ready(&self, _slot: usize) -> bool {
            self.ready.load(Ordering::Acquire)
        }

        fn set_visible(&self, _visible: bool) {}
    }

    #[test]
    fn queued_frames_are_rejected_after_a_file_or_deck_change() {
        let source = Arc::new(SourceTokenProbe {
            slot: AtomicUsize::new(0),
            generations: [AtomicU64::new(3), AtomicU64::new(7)],
            ready: AtomicBool::new(true),
        });
        let frames = super::VideoFrames::from_source(
            source.clone(),
            None,
            FrameRenderMode::Auto,
            |_| {},
            |_| {},
        );
        let mut frame = super::VideoFrame {
            width: 1,
            height: 1,
            bgra: vec![0; 4],
            source_token: Some(super::FrameSourceToken { slot: 0, generation: 3 }),
        };

        assert!(frames.is_current(&frame));
        source.ready.store(false, Ordering::Release);
        assert!(!frames.is_current(&frame), "a replacement is not visible until FileLoaded");
        source.ready.store(true, Ordering::Release);
        assert!(frames.is_current(&frame));
        source.generations[0].fetch_add(1, Ordering::SeqCst);
        assert!(!frames.is_current(&frame), "a frame queued before FileLoaded is stale");

        frame.source_token = Some(super::FrameSourceToken { slot: 0, generation: 4 });
        assert!(frames.is_current(&frame));
        source.slot.store(1, Ordering::SeqCst);
        assert!(!frames.is_current(&frame), "a frame from the outgoing deck is stale");
    }

    #[test]
    fn only_one_video_size_query_can_be_pending() {
        let pending = Arc::new(AtomicBool::new(false));
        let out = super::Out {
            ctx: [None, None],
            refused: [false; 2],
            gl: None,
            video: Arc::default(),
            video_size_pending: pending.clone(),
            asked: None,
            last_glow: None,
        };

        assert!(out.claim_video_size_query());
        assert!(!out.claim_video_size_query());
        drop(super::ResetPending(pending));
        assert!(out.claim_video_size_query());
    }

    #[test]
    fn active_slot_is_rechecked_after_context_retry() {
        let source: Arc<dyn FrameSource> =
            Arc::new(SwitchingSlotProbe { calls: AtomicUsize::new(0) });
        let shared = Arc::new(Shared {
            source,
            render_mode: FrameRenderMode::Auto,
            display: None,
            on_frame: Box::new(|_| {}),
            on_glow: Box::new(|_| {}),
            ctl: Mutex::default(),
            cv: Condvar::new(),
            vis: Mutex::new(()),
        });
        let mut out = super::Out {
            ctx: [None, None],
            refused: [false; 2],
            gl: None,
            video: Arc::default(),
            video_size_pending: Arc::new(AtomicBool::new(false)),
            asked: None,
            last_glow: None,
        };

        let error = out.active_context(&shared).err().expect("neither test slot has a context");
        assert!(
            error.contains("active source slot 1"),
            "active slot must be re-read after the retry: {error}"
        );
    }

    #[test]
    fn missing_active_slot_context_fails_even_in_auto_mode() {
        let (changed, _visibility) = mpsc::channel();
        let source: Arc<dyn FrameSource> = Arc::new(VisibilityProbe { changed });
        let mut ctl = super::Ctl::default();
        ctl.size = Some((640, 360));
        ctl.dirty = true;
        let shared = Arc::new(Shared {
            source,
            render_mode: FrameRenderMode::Auto,
            display: None,
            on_frame: Box::new(|_| {}),
            on_glow: Box::new(|_| {}),
            ctl: Mutex::new(ctl),
            cv: Condvar::new(),
            vis: Mutex::new(()),
        });
        let mut out = super::Out {
            ctx: [None, None],
            refused: [false; 2],
            gl: None,
            video: Arc::default(),
            video_size_pending: Arc::new(AtomicBool::new(false)),
            asked: None,
            last_glow: None,
        };

        let error = out.pump(&shared).expect_err("missing active context must fail");
        assert!(error.contains("active source slot 0"), "unexpected renderer error: {error}");
    }
}
