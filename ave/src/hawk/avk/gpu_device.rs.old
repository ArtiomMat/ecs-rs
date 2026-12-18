use std::{ffi::c_char, sync::Arc};

use ash::{Device, Entry, Instance, LoadingError, ext, khr, vk};

use winit::raw_window_handle::{DisplayHandle, WindowHandle};

#[derive(thiserror::Error, Debug)]
pub enum NewError {
    #[error("Failed to load: {0}")]
    LoadEntry(#[from] LoadingError),
    #[error("Failed to do something: {0}")]
    VkResult(#[from] vk::Result),
    #[error("Failed to find suitable devices")]
    NoDevices,
    #[error("Failed to find suitable surface format")]
    NoSurfaceFormats,
}

pub struct GpuDevice {
    entry: Entry,
    instance: Instance,
    surface: vk::SurfaceKHR,
    surface_loader: khr::surface::Instance,
    pdevice: vk::PhysicalDevice,
    device: Device,
    swapchain: vk::SwapchainKHR,
    swapchain_loader: khr::swapchain::Device,
    cmd_pool: vk::CommandPool,
}

// unsafe extern "system" fn vulkan_debug_callback(
//     message_severity: vk::DebugUtilsMessageSeverityFlagsEXT,
//     message_type: vk::DebugUtilsMessageTypeFlagsEXT,
//     p_callback_data: *const vk::DebugUtilsMessengerCallbackDataEXT<'_>,
//     _user_data: *mut std::os::raw::c_void,
// ) -> vk::Bool32 {
//
// }

impl GpuDevice {
    fn create_instance(display_handle: DisplayHandle, entry: &Entry) -> Result<Instance, NewError> {
        let layer_names = [c"VK_LAYER_KHRONOS_validation"];
        let layers_names_raw: Vec<*const c_char> = layer_names
            .iter()
            .map(|raw_name| raw_name.as_ptr())
            .collect();

        // TODO: We prefer KosmicKrisp on Mac so no need for the portability thing,
        //       but we may want to conditionally do it.
        let mut extension_names =
            ash_window::enumerate_required_extensions(display_handle.as_raw())
                .unwrap()
                .to_vec();
        extension_names.push(ext::debug_utils::NAME.as_ptr());

        let app_info =
            &vk::ApplicationInfo::default().api_version(vk::make_api_version(0, 1, 3, 0));

        let instance_create_info = vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            .enabled_layer_names(&layers_names_raw)
            .enabled_extension_names(&extension_names)
            .flags(vk::InstanceCreateFlags::default());

        Ok(unsafe { entry.create_instance(&instance_create_info, None) }?)
    }

    fn create_surface(
        display_handle: DisplayHandle,
        window_handle: WindowHandle,
        entry: &Entry,
        instance: &Instance,
    ) -> Result<(vk::SurfaceKHR, khr::surface::Instance), NewError> {
        let surface = unsafe {
            ash_window::create_surface(
                &entry,
                &instance,
                display_handle.as_raw(),
                window_handle.as_raw(),
                None,
            )
            .unwrap()
        };
        let surface_loader = khr::surface::Instance::new(&entry, &instance);

        Ok((surface, surface_loader))
    }

    fn find_suitable_pdevice(
        instance: &Instance,
        surface: vk::SurfaceKHR,
        surface_loader: &khr::surface::Instance,
    ) -> Result<(vk::PhysicalDevice, u32), NewError> {
        let pdevices = unsafe { instance.enumerate_physical_devices() }?;

        // TODO: Using instance.get_physical_device_properties do a best match
        //       loop for discrete GPU.
        pdevices
            .iter()
            .find_map(|&pdevice| unsafe {
                // Supports Vulkan 1.3
                let props = instance.get_physical_device_properties(pdevice);
                if props.api_version < vk::API_VERSION_1_3 {
                    return None;
                }

                // Sweet features
                let mut rt = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default();
                let mut vk13 = vk::PhysicalDeviceVulkan13Features::default();
                let mut features2 = vk::PhysicalDeviceFeatures2::default()
                    .push_next(&mut vk13)
                    .push_next(&mut rt);
                instance.get_physical_device_features2(pdevice, &mut features2);
                if vk13.dynamic_rendering != vk::TRUE || vk13.synchronization2 != vk::TRUE {
                    return None;
                }

                // Swapchain extension
                let Ok(exts) = instance.enumerate_device_extension_properties(pdevice) else {
                    return None;
                };
                let swapchain_ext = exts
                    .iter()
                    .any(|e| e.extension_name_as_c_str() == Ok(khr::swapchain::NAME));
                if !swapchain_ext {
                    return None;
                }

                // Optional features
                if rt.acceleration_structure != vk::TRUE {
                    log::warn!("No RT support");
                }

                // TODO: Separate this to create_device() or its own function.
                let queue_family_index = instance
                    .get_physical_device_queue_family_properties(pdevice)
                    .iter()
                    .enumerate()
                    .find_map(|(queue_family_index, info)| {
                        let graphics = info.queue_flags.contains(vk::QueueFlags::GRAPHICS);
                        let surface = surface_loader
                            .get_physical_device_surface_support(
                                pdevice,
                                queue_family_index as u32,
                                surface,
                            )
                            .ok()?;

                        if graphics && surface {
                            Some(queue_family_index)
                        } else {
                            None
                        }
                    })?;

                Some((pdevice, queue_family_index as u32))
            })
            .ok_or(NewError::NoDevices)
    }

    fn create_device(
        instance: &Instance,
        pdevice: vk::PhysicalDevice,
        queue_family_index: u32,
    ) -> Result<Device, NewError> {
        let pdevice_features = vk::PhysicalDeviceFeatures {
            shader_clip_distance: 1,
            ..Default::default()
        };
        let device_queue_create_info = [vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family_index)
            .queue_priorities(&[1.0])];
        let device_extension_names = [khr::swapchain::NAME.as_ptr()];

        let device_create_info = vk::DeviceCreateInfo::default()
            .queue_create_infos(&device_queue_create_info)
            .enabled_features(&pdevice_features)
            .enabled_extension_names(&device_extension_names);

        Ok(unsafe {
            instance
                .create_device(pdevice, &device_create_info, None)
                .unwrap()
        })
    }

    fn create_swapchain(
        window_size: [usize; 2],
        instance: &Instance,
        surface: vk::SurfaceKHR,
        surface_loader: &khr::surface::Instance,
        pdevice: vk::PhysicalDevice,
        device: &Device,
        queue_family_index: u32,
    ) -> Result<(vk::SwapchainKHR, khr::swapchain::Device), NewError> {
        let present_queue = unsafe { device.get_device_queue(queue_family_index, 0) };
        let surface_format =
            unsafe { surface_loader.get_physical_device_surface_formats(pdevice, surface) }?
                .iter()
                .find_map(|&sf| {
                    if sf.color_space == vk::ColorSpaceKHR::SRGB_NONLINEAR
                        && sf.format == vk::Format::B8G8R8A8_SRGB
                    {
                        Some(sf)
                    } else {
                        None
                    }
                })
                .ok_or(NewError::NoSurfaceFormats)?;

        let surface_capabilities =
            unsafe { surface_loader.get_physical_device_surface_capabilities(pdevice, surface) }?;
        let min_image_count = surface_capabilities
            .max_image_count
            .min(surface_capabilities.min_image_count + 1);
        let image_extent = match surface_capabilities.current_extent.width {
            u32::MAX => vk::Extent2D {
                width: window_size[0] as u32,
                height: window_size[1] as u32,
            },
            _ => surface_capabilities.current_extent,
        };
        let pre_transform = if surface_capabilities
            .supported_transforms
            .contains(vk::SurfaceTransformFlagsKHR::IDENTITY)
        {
            vk::SurfaceTransformFlagsKHR::IDENTITY
        } else {
            surface_capabilities.current_transform
        };

        let present_mode =
            unsafe { surface_loader.get_physical_device_surface_present_modes(pdevice, surface) }?
                .iter()
                .cloned()
                .find(|&mode| mode == vk::PresentModeKHR::IMMEDIATE)
                .unwrap_or({
                    log::warn!("Desired mode unsupported, defaulting to FIFO");
                    vk::PresentModeKHR::FIFO
                });

        let swapchain_loader = khr::swapchain::Device::new(&instance, &device);

        let create_info = vk::SwapchainCreateInfoKHR::default()
            .surface(surface)
            .min_image_count(min_image_count)
            .image_color_space(surface_format.color_space)
            .image_format(surface_format.format)
            .image_extent(image_extent)
            .image_usage(vk::ImageUsageFlags::COLOR_ATTACHMENT)
            .image_sharing_mode(vk::SharingMode::EXCLUSIVE)
            .pre_transform(pre_transform)
            .composite_alpha(vk::CompositeAlphaFlagsKHR::OPAQUE)
            .present_mode(present_mode)
            .clipped(true)
            .image_array_layers(1);

        let swapchain = unsafe { swapchain_loader.create_swapchain(&create_info, None) }?;

        Ok((swapchain, swapchain_loader))
    }

    fn create_cmd_pool(
        queue_family_index: u32,
        device: &Device,
    ) -> Result<vk::CommandPool, NewError> {
        let pool_create_info = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
            .queue_family_index(queue_family_index);

        let pool = unsafe { device.create_command_pool(&pool_create_info, None) }?;

        Ok(pool)
    }

    pub fn new(
        display_handle: DisplayHandle,
        window_handle: WindowHandle,
        window_size: [usize; 2],
    ) -> Result<Self, NewError> {
        let entry = unsafe { Entry::load()? };

        let instance = Self::create_instance(display_handle, &entry)?;
        let (surface, surface_loader) =
            Self::create_surface(display_handle, window_handle, &entry, &instance)?;
        let (pdevice, queue_family_index) =
            Self::find_suitable_pdevice(&instance, surface, &surface_loader)?;
        let device = Self::create_device(&instance, pdevice, queue_family_index)?;
        let (swapchain, swapchain_loader) = Self::create_swapchain(
            window_size,
            &instance,
            surface,
            &surface_loader,
            pdevice,
            &device,
            queue_family_index,
        )?;
        let cmd_pool = Self::create_cmd_pool(queue_family_index, &device)?;

        let allocate_info = vk::CommandBufferAllocateInfo::default()
            .command_buffer_count(8)
            .command_pool(cmd_pool)
            .level(vk::CommandBufferLevel::PRIMARY);
        let cmd_buffers = unsafe { device.allocate_command_buffers(&allocate_info) }?;
        let setup_cmd_buffer = cmd_buffers[0];
        let app_setup_cmd_buffer = cmd_buffers[1];
        let draw_cmd_buffers = cmd_buffers[2..].to_vec();

        // let setup_command_buffer =

        Ok(Self {
            entry,
            instance,
            surface,
            surface_loader,
            pdevice,
            device,
            swapchain,
            swapchain_loader,
            cmd_pool,
        })
    }
}

impl Drop for GpuDevice {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_command_pool(self.cmd_pool, None);
            self.swapchain_loader
                .destroy_swapchain(self.swapchain, None);
            self.device.destroy_device(None);
            self.surface_loader.destroy_surface(self.surface, None);
            self.instance.destroy_instance(None);
            // self.entry is Drop
        };
    }
}
