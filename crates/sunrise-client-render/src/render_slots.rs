//! Engine-owned frame data and load-time render dispatch slots.
use crate::render_geometry::{EntitySpan, Vertex};
pub use crate::render_views::{
    WorldView, WorldViewDrawn, WorldViewRefusal, WorldViewRefusalReason, WorldViews,
};
use glam::{DVec3, Mat4};
use std::sync::OnceLock;
pub struct WorldDrawn<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub color: &'a wgpu::Texture,
    pub color_view: &'a wgpu::TextureView,
    pub color_format: wgpu::TextureFormat,
    pub size: [u32; 2],
    pub depth: &'a wgpu::TextureView,
    pub depth_size: [u32; 2],
    pub view_proj: Mat4,
    pub jittered: Mat4,
    pub camera: DVec3,
    pub entities: &'a [Vertex],
    pub spans: &'a [EntitySpan],
    pub motion: &'a [(u32, u64)],
    pub atlas: Option<&'a wgpu::Texture>,
    pub quad_indices: &'a wgpu::Buffer,
    pub block_sprites: BlockSpriteArrays<'a>,
}
pub struct BlockSpriteArrays<'a> {
    pub views: &'a [wgpu::TextureView],
    pub split: u32,
    pub size: u32,
    pub nearest: &'a wgpu::Sampler,
    pub filtered: &'a wgpu::Sampler,
}
pub struct HandDrawn<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub encoder: &'a mut wgpu::CommandEncoder,
    pub color: &'a wgpu::Texture,
    pub color_view: &'a wgpu::TextureView,
    pub color_format: wgpu::TextureFormat,
    pub size: [u32; 2],
    pub hand: &'a [Vertex],
    pub view_proj: Mat4,
    pub camera: DVec3,
    pub atlas: Option<&'a wgpu::Texture>,
    pub quad_indices: &'a wgpu::Buffer,
}
#[derive(Default)]
pub struct RenderNeeds {
    pub entity_spans: bool,
    pub world_depth: bool,
}
/// What a mod needs of the Vulkan device before it opens, and the device once it has.
/// Handles are raw `VkInstance`, `VkPhysicalDevice`, `VkDevice` and `VkQueue` values.
/// `instance` is 0 until the instance exists, and `device` is 0 until the device does.
/// An empty `instance_extensions` leaves the game's own device open.
#[derive(Default)]
pub struct VulkanDevice {
    pub instance_extensions: Vec<String>,
    pub instance: u64,
    pub physical_device: u64,
    pub device_extensions: Vec<String>,
    pub device: u64,
    pub queue: u64,
    pub queue_family: u32,
    pub queue_index: u32,
    pub wgpu: Option<wgpu::Device>,
}
/// Installed once by the rendering provider before startup. Dispatch never allocates.
pub struct Slots {
    pub world_views: fn(&mut WorldViews),
    pub world_views_hooked: fn() -> bool,
    pub world_view_drawn: for<'a> fn(&mut WorldViewDrawn<'a>),
    pub world_drawn: for<'a> fn(&mut WorldDrawn<'a>),
    pub hand_drawn: for<'a> fn(&mut HandDrawn<'a>),
    pub render_needs: fn(&mut RenderNeeds),
    pub world_drawn_hooked: fn() -> bool,
    pub vulkan_device: fn(&mut VulkanDevice),
    pub vulkan_device_hooked: fn() -> bool,
    pub frame_submitted: fn(),
    pub frame_submitted_hooked: fn() -> bool,
}
static SLOTS: OnceLock<Slots> = OnceLock::new();
pub fn install(slots: Slots) {
    let _ = SLOTS.set(slots);
}
pub fn world_drawn(world: &mut WorldDrawn<'_>) {
    if let Some(s) = SLOTS.get() {
        (s.world_drawn)(world);
    }
}
pub fn hand_drawn(hand: &mut HandDrawn<'_>) {
    if let Some(s) = SLOTS.get() {
        (s.hand_drawn)(hand);
    }
}
pub fn needs() -> RenderNeeds {
    let mut n = RenderNeeds::default();
    if let Some(s) = SLOTS.get() {
        (s.render_needs)(&mut n);
    }
    n
}
pub fn world_drawn_hooked() -> bool {
    SLOTS.get().is_some_and(|s| (s.world_drawn_hooked)())
}

/// Gather the provider's requested views, each taken or refused as it is pushed.
pub fn world_views(views: &mut WorldViews) {
    if let Some(s) = SLOTS.get() {
        (s.world_views)(views);
    }
}
pub fn world_views_hooked() -> bool {
    SLOTS.get().is_some_and(|s| (s.world_views_hooked)())
}
pub fn world_view_drawn(view: &mut WorldViewDrawn<'_>) {
    if let Some(s) = SLOTS.get() {
        (s.world_view_drawn)(view);
    }
}

fn pending_vulkan() -> &'static std::sync::Mutex<VulkanDevice> {
    static PENDING: std::sync::OnceLock<std::sync::Mutex<VulkanDevice>> = std::sync::OnceLock::new();
    PENDING.get_or_init(|| std::sync::Mutex::new(VulkanDevice::default()))
}

/// Asks the mod which Vulkan instance extensions it needs, before the device opens.
/// True when it named some: the game then opens Vulkan only, on the device the mod names next.
pub fn prepare_vulkan_device() -> bool {
    let mut ask = VulkanDevice::default();
    vulkan_device(&mut ask);
    let required = vulkan_device_hooked() && !ask.instance_extensions.is_empty();
    *pending_vulkan().lock().unwrap() = ask;
    required
}

pub fn vulkan_device(device: &mut VulkanDevice) {
    if let Some(s) = SLOTS.get() {
        (s.vulkan_device)(device);
    }
}

pub fn vulkan_device_hooked() -> bool {
    SLOTS.get().is_some_and(|s| (s.vulkan_device_hooked)())
}

/// The ask [`prepare_vulkan_device`] stored, updated as the instance and device appear.
pub fn with_pending_vulkan<R>(f: impl FnOnce(&mut VulkanDevice) -> R) -> R {
    let mut ask = pending_vulkan().lock().unwrap();
    f(&mut ask)
}

/// Fills the pending ask, then tells the mod.
pub fn continue_vulkan_device(fill: impl FnOnce(&mut VulkanDevice)) {
    let mut ask = pending_vulkan().lock().unwrap();
    fill(&mut ask);
    vulkan_device(&mut ask);
}

pub fn frame_submitted() {
    if let Some(s) = SLOTS.get() {
        (s.frame_submitted)();
    }
}

pub fn frame_submitted_hooked() -> bool {
    SLOTS.get().is_some_and(|s| (s.frame_submitted_hooked)())
}

/// A `VkImage` the caller owns, as a texture on `device`. Dropping it does not destroy the image.
pub fn import_vulkan_image(
    device: &wgpu::Device,
    image: u64,
    size: [u32; 2],
    format: wgpu::TextureFormat,
) -> Option<wgpu::Texture> {
    #[cfg(not(target_os = "macos"))]
    {
        sunrise_hdr::import_vulkan_image(device, image, size, format)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = (device, image, size, format);
        None
    }
}
