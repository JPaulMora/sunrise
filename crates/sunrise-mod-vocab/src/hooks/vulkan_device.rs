//! The `vulkan_device` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Asked before the renderer opens its graphics device, then again once the Vulkan
    /// instance exists, then again once the device exists.
    #[notes = r#"## Vulkan device

A client mod that needs the game's wgpu device to be the Vulkan device another API already named
(OpenXR's `xrGetVulkanGraphicsDevice2KHR`) fills `VulkanDevice` here. The renderer asks three times:

- Before the instance exists, `instance` and `device` are 0. Name `instance_extensions`: the extra
  Vulkan instance extensions, as strings (`VK_KHR_external_memory_capabilities` and the rest of the
  list that API returns). Leave the list empty and the game opens its device as it always has.
- Once the instance exists, `instance` is the raw `VkInstance`. Name `physical_device` (the raw
  `VkPhysicalDevice`) and `device_extensions`.
- Once the device exists, `device`, `queue`, `queue_family` and `queue_index` are set. That is the
  device the frame is drawn on.

A named physical device is the one that is opened, and the extra device extensions are enabled on
it. Handles are `u64` values, not a Vulkan type, so the game stays free of the mod's Vulkan crate.
"#]
    #[hook(
        side = "client",
        contract = "collect",
        out = "device",
        target = "mod_render::render::vulkan_device",
        neoforge = "none (Sunrise-only; NeoForge has no counterpart)"
    )]
    fn vulkan_device(device: &mut VulkanDevice);
}
