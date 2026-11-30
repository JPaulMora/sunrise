# A mod can name the Vulkan device the renderer opens

`vulkan_device` is asked before the graphics device opens, again once the Vulkan instance exists, and again once the device exists. The mod names instance extensions, then a physical device and device extensions, then reads the device, queue and queue family. `frame_submitted` runs on the render thread after that frame's commands are submitted. Nothing to migrate.
