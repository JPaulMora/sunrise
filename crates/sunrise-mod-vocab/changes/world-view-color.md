# A world view can draw into a texture the caller already has

`WorldViews::color` takes that texture. When it matches the frame format it is the view's color attachment, and when the window's tone curve runs the curve is written back into it. An 8-bit texture receives the curve after the world is drawn into the frame-format target. `WorldViews::frame_format` is that format. Nothing to migrate.
