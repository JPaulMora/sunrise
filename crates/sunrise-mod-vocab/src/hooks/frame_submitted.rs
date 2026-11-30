//! The `frame_submitted` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Asked on the render thread after the frame's command buffer has been submitted,
    /// before the window is presented.
    #[notes = r#"## Submitted frame

`frame_submitted` runs on the thread that submitted the frame, after `queue.submit` and before the
window is presented. A frame whose submission is hooked is submitted on that thread rather than the
submit thread, so the call is ordered with the next frame. Use it to finish a frame whose images
the submission just drew, such as OpenXR's `xrEndFrame`.
"#]
    #[hook(
        side = "client",
        contract = "listen",
        target = "mod_render::render::frame_submitted",
        neoforge = "none (Sunrise-only; NeoForge has no counterpart)"
    )]
    fn frame_submitted();
}
