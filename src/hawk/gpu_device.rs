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
}

pub struct GpuDevice {
    entry: Entry,
    instance: Instance,
    surface: vk::SurfaceKHR,
    surface_loader: khr::surface::Instance,
    pdevice: vk::PhysicalDevice,
    device: Device,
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

    fn create_pdevice(
        instance: &Instance,
        surface: vk::SurfaceKHR,
        surface_loader: &khr::surface::Instance,
    ) -> Result<(vk::PhysicalDevice, u32), NewError> {
        let pdevices = unsafe { instance.enumerate_physical_devices() }?;
        let (pdevice, queue_family_index) = pdevices
            .iter()
            .filter(|&&pdevice| unsafe {
                let props = instance.get_physical_device_properties(pdevice);
                if props.api_version < vk::API_VERSION_1_3 {
                    return false;
                }

                // Ensure we have sweet features
                let mut rt_pipeline = vk::PhysicalDeviceAccelerationStructureFeaturesKHR::default();
                let mut vk13 = vk::PhysicalDeviceVulkan13Features::default();
                let mut features2 = vk::PhysicalDeviceFeatures2::default()
                    .push_next(&mut vk13)
                    .push_next(&mut rt_pipeline);
                instance.get_physical_device_features2(pdevice, &mut features2);
                if vk13.dynamic_rendering != vk::TRUE || vk13.synchronization2 != vk::TRUE {
                    return false;
                }

                if rt_pipeline.acceleration_structure != vk::TRUE {
                    log::warn!("Don't even hope for RT");
                }

                let Ok(exts) = instance.enumerate_device_extension_properties(pdevice) else {
                    return false;
                };
                let has_swapchain_ext = exts
                    .iter()
                    .any(|e| e.extension_name_as_c_str() == Ok(khr::swapchain::NAME));
                if !has_swapchain_ext {
                    return false;
                }

                true
            })
            .find_map(|pdevice| unsafe {
                instance
                    .get_physical_device_queue_family_properties(*pdevice)
                    .iter()
                    .enumerate()
                    .find_map(|(queue_family_index, info)| {
                        let supports_graphics = info.queue_flags.contains(vk::QueueFlags::GRAPHICS);

                        let supports_surface = surface_loader
                            .get_physical_device_surface_support(
                                *pdevice,
                                queue_family_index as u32,
                                surface,
                            )
                            .ok()?;

                        if supports_graphics && supports_surface {
                            Some((*pdevice, queue_family_index as u32))
                        } else {
                            None
                        }
                    })
            })
            .ok_or(NewError::NoDevices)?;

        Ok((pdevice, queue_family_index))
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

    pub fn new(
        display_handle: DisplayHandle,
        window_handle: WindowHandle,
    ) -> Result<Self, NewError> {
        let entry = unsafe { Entry::load()? };

        let instance = Self::create_instance(display_handle, &entry)?;
        let (surface, surface_loader) =
            Self::create_surface(display_handle, window_handle, &entry, &instance)?;
        let (pdevice, queue_family_index) =
            Self::create_pdevice(&instance, surface, &surface_loader)?;
        let device = Self::create_device(&instance, pdevice, queue_family_index)?;

        Ok(Self {
            entry,
            instance,
            surface,
            surface_loader,
            pdevice,
            device,
        })
    }
}

impl Drop for GpuDevice {
    fn drop(&mut self) {
        unsafe {
            self.surface_loader.destroy_surface(self.surface, None);
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
            // self.entry is Drop
        };
    }
}
