//! HDR metadata for the swapchain: the Vulkan calls the game crate, which
//! forbids unsafe code, can't make itself. wgpu sets no HDR metadata, and
//! without it a compositor may clip or tone-map everything above 1.0 (80 nits)
//! of an scRGB swapchain.

#[cfg(not(target_os = "macos"))]
use ash::vk::Handle;

#[cfg(target_os = "linux")]
pub mod wayland;

pub mod icc;

/// Opens a Vulkan device with `VK_EXT_hdr_metadata` when the GPU offers it, and
/// with `extra` (names a mod asked for, such as the ones OpenXR requires).
/// `None` leaves opening to wgpu: no extra names, and no HDR metadata extension.
#[cfg(not(target_os = "macos"))]
pub fn open_vulkan_device(
    adapter: &wgpu::Adapter,
    desc: &wgpu::DeviceDescriptor<'_>,
    extra: &[String],
) -> Option<Result<(wgpu::Device, wgpu::Queue), wgpu::RequestDeviceError>> {
    use wgpu::hal::api::Vulkan;
    let open = {
        // Safety: only read and opened from here; dropped before wgpu takes it back.
        let hal = unsafe { adapter.as_hal::<Vulkan>() }?;
        let instance = hal.shared_instance().raw_instance();
        // Safety: the adapter's own physical device on its own instance.
        let offered =
            unsafe { instance.enumerate_device_extension_properties(hal.raw_physical_device()) }
                .ok()?;
        let hdr = offered
            .iter()
            .any(|e| e.extension_name_as_c_str() == Ok(ash::ext::hdr_metadata::NAME));
        let extras = static_cstrs(extra);
        if !hdr && extras.is_empty() {
            return None;
        }
        // Safety: what wgpu's own request_device does, with the extra extensions.
        unsafe {
            hal.open_with_callback(
                desc.required_features,
                &desc.required_limits,
                &desc.memory_hints,
                Some(Box::new(
                    move |mut args: wgpu::hal::vulkan::CreateDeviceCallbackArgs| {
                        if hdr {
                            push_new(&mut args.extensions, ash::ext::hdr_metadata::NAME);
                        }
                        for name in extras {
                            push_new(&mut args.extensions, name);
                        }
                    },
                )),
            )
        }
        .ok()?
    };
    // Safety: opened from this adapter with exactly `desc`'s features.
    Some(unsafe { adapter.create_device_from_hal(open, desc) })
}

/// A Vulkan instance with `extra` instance extensions added to the ones wgpu enables.
/// The window's display handle is passed so the instance can still present to it.
#[cfg(not(target_os = "macos"))]
pub fn vulkan_instance(
    window: &dyn wgpu::rwh::HasDisplayHandle,
    flags: wgpu::InstanceFlags,
    backend_options: wgpu::BackendOptions,
    extra: &[String],
) -> Option<wgpu::Instance> {
    use wgpu::hal::api::Vulkan;
    let display = window.display_handle().ok()?;
    let extras = static_cstrs(extra);
    let desc = wgpu::hal::InstanceDescriptor {
        name: "wgpu",
        flags,
        memory_budget_thresholds: Default::default(),
        backend_options,
        telemetry: None,
        display: Some(display),
    };
    // Safety: the same instance wgpu opens, plus extensions the caller named.
    // The callback only adds names and does not remove features.
    let hal = unsafe {
        wgpu::hal::vulkan::Instance::init_with_callback(
            &desc,
            Some(Box::new(
                move |mut args: wgpu::hal::vulkan::CreateInstanceCallbackArgs| {
                    for name in extras {
                        push_new(&mut args.extensions, name);
                    }
                },
            )),
        )
    }
    .ok()?;
    // Safety: `hal` was just created and is not used again.
    Some(unsafe { wgpu::Instance::from_hal::<Vulkan>(hal) })
}

/// The raw `VkInstance`, when `instance` is Vulkan.
#[cfg(not(target_os = "macos"))]
pub fn vulkan_instance_handle(instance: &wgpu::Instance) -> Option<u64> {
    use wgpu::hal::api::Vulkan;
    // Safety: the handle is read and not freed.
    let hal = unsafe { instance.as_hal::<Vulkan>() }?;
    Some(hal.shared_instance().raw_instance().handle().as_raw())
}

/// The raw `VkPhysicalDevice` of a Vulkan adapter.
#[cfg(not(target_os = "macos"))]
pub fn vulkan_physical_device(adapter: &wgpu::Adapter) -> Option<u64> {
    use wgpu::hal::api::Vulkan;
    // Safety: the handle is read and not freed.
    let hal = unsafe { adapter.as_hal::<Vulkan>() }?;
    Some(hal.raw_physical_device().as_raw())
}

/// The raw `VkDevice`, `VkQueue`, queue family and queue index.
#[cfg(not(target_os = "macos"))]
pub fn vulkan_device_handles(device: &wgpu::Device) -> Option<(u64, u64, u32, u32)> {
    use wgpu::hal::api::Vulkan;
    // Safety: the handles are read and not freed.
    let hal = unsafe { device.as_hal::<Vulkan>() }?;
    Some((
        hal.raw_device().handle().as_raw(),
        hal.raw_queue().as_raw(),
        hal.queue_family_index(),
        hal.queue_index(),
    ))
}

/// A `VkImage` already owned by the caller, as a wgpu texture on `device`.
/// Dropping the texture does not destroy the image.
#[cfg(not(target_os = "macos"))]
pub fn import_vulkan_image(
    device: &wgpu::Device,
    image: u64,
    size: [u32; 2],
    format: wgpu::TextureFormat,
) -> Option<wgpu::Texture> {
    use wgpu::hal::api::Vulkan;
    if image == 0 || size[0] == 0 || size[1] == 0 {
        return None;
    }
    let desc = wgpu::TextureDescriptor {
        label: Some("Imported Vulkan image"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC
            | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    };
    let hal_desc = wgpu::hal::TextureDescriptor {
        label: Some("Imported Vulkan image"),
        size: desc.size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUses::COLOR_TARGET
            | wgpu::TextureUses::RESOURCE
            | wgpu::TextureUses::COPY_SRC
            | wgpu::TextureUses::COPY_DST,
        memory_flags: wgpu::hal::MemoryFlags::empty(),
        view_formats: Vec::new(),
    };
    // Safety: the device is read to wrap an image the caller keeps alive.
    let hal_device = unsafe { device.as_hal::<Vulkan>() }?;
    let vk_image = ash::vk::Image::from_raw(image);
    // Safety: `image` is a VkImage of `size` and `format` on this device. The empty
    // callback leaves it allocated when the wgpu texture is dropped.
    let hal_texture = unsafe {
        hal_device.texture_from_raw(
            vk_image,
            &hal_desc,
            Some(Box::new(|| {})),
            wgpu::hal::vulkan::TextureMemory::External,
        )
    };
    // Safety: `hal_texture` was just wrapped from `image` and matches `desc`.
    Some(unsafe {
        device.create_texture_from_hal::<Vulkan>(
            hal_texture,
            &desc,
            wgpu::TextureUses::UNINITIALIZED,
        )
    })
}

#[cfg(not(target_os = "macos"))]
fn static_cstrs(names: &[String]) -> Vec<&'static std::ffi::CStr> {
    names
        .iter()
        .filter_map(|name| {
            let c = std::ffi::CString::new(name.as_str()).ok()?;
            Some(&*Box::leak(c.into_boxed_c_str()))
        })
        .collect()
}

#[cfg(not(target_os = "macos"))]
fn push_new(extensions: &mut Vec<&'static std::ffi::CStr>, name: &'static std::ffi::CStr) {
    if !extensions.iter().any(|have| *have == name) {
        extensions.push(name);
    }
}

/// wgpu's opt-in to its `EXPERIMENTAL_*` features, which the crates that forbid unsafe code
/// can't give: hardware ray queries, asked for only when the player turns ray tracing on
/// (`gfx/ray_query.rs` in sunrise-client-render).
pub fn experimental_features() -> wgpu::ExperimentalFeatures {
    // Safety: wgpu warns that its experimental features may have bugs that reach undefined
    // behaviour through safe calls. Sunrise accepts that only on request, for ray queries.
    unsafe { wgpu::ExperimentalFeatures::enabled() }
}

/// Tells the compositor, through `VK_EXT_hdr_metadata`, that the swapchain's
/// content is BT.709, peaks at `peak` nits and is no darker than `black`. Needs a
/// device from `open_vulkan_device` and a configured surface; does nothing otherwise.
pub fn set_metadata(device: &wgpu::Device, surface: &wgpu::Surface<'_>, peak: f32, black: f32) {
    #[cfg(not(target_os = "macos"))]
    {
        use wgpu::hal::api::Vulkan;
        // Safety: read-only access to handles wgpu keeps alive while these guards live.
        let (Some(hal_device), Some(hal_surface)) =
            (unsafe { device.as_hal::<Vulkan>() }, unsafe {
                surface.as_hal::<Vulkan>()
            })
        else {
            return;
        };
        if !hal_device
            .enabled_device_extensions()
            .contains(&ash::ext::hdr_metadata::NAME)
        {
            return;
        }
        let Some(swapchain) = hal_surface.raw_native_swapchain() else {
            return;
        };
        let loader = ash::ext::hdr_metadata::Device::new(
            hal_device.shared_instance().raw_instance(),
            hal_device.raw_device(),
        );
        // Safety: a live swapchain of this device, one metadata entry for it.
        unsafe { loader.set_hdr_metadata(&[swapchain], &[metadata(peak, black)]) };
    }
    #[cfg(target_os = "macos")]
    let _ = (device, surface, peak, black);
}

#[cfg(not(target_os = "macos"))]
fn metadata(peak: f32, black: f32) -> ash::vk::HdrMetadataEXT<'static> {
    let xy = |x, y| ash::vk::XYColorEXT { x, y };
    ash::vk::HdrMetadataEXT::default()
        .display_primary_red(xy(0.64, 0.33))
        .display_primary_green(xy(0.30, 0.60))
        .display_primary_blue(xy(0.15, 0.06))
        .white_point(xy(0.3127, 0.3290))
        .max_luminance(peak)
        .min_luminance(black)
        .max_content_light_level(peak)
        // Unknown (CTA-861.3): the game can't know a frame's average ahead of it, and
        // sky or snow can average above paper white; a display may dim against a low one.
        .max_frame_average_light_level(0.0)
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests {
    #[test]
    fn the_frame_average_is_sent_as_unknown() {
        let m = super::metadata(1000.0, 0.05);
        assert_eq!(m.max_frame_average_light_level, 0.0);
        assert_eq!(m.max_content_light_level, 1000.0);
        assert_eq!(m.max_luminance, 1000.0);
        assert_eq!(m.min_luminance, 0.05);
    }
}
