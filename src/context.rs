use std::sync::{Arc, Mutex};
use ash::{vk, Device, Entry, Instance};
use thiserror::Error;
use crate::device::{Adapter, AdaptersIter};
use crate::executor::Executor;
use crate::utils::Defer;

pub(crate) struct MutableContext;

pub(crate) struct SharedContext {
    pub(crate) instance: Instance,
    pub(crate) device: Device,

    pub(crate) mutable: Mutex<MutableContext>,
}

impl Drop for SharedContext {
    fn drop(&mut self) {
        unsafe {
            self.device.destroy_device(None);
            self.instance.destroy_instance(None);
        }
    }
}

#[derive(Error, Debug)]
pub enum ContextCreationError<E> {
    #[error("failed to select device: {0}")]
    DeviceSelectError(E),
    #[error("failed to create context: {0}")]
    Internal(vk::Result),
}

#[derive(Error, Debug)]
#[error("no adapters found")]
pub struct NoAdaptersFound;

pub struct GpuContext {
    shared: Arc<SharedContext>,
    executor: Executor
}

impl GpuContext {
    // TODO: make correct queue and device selection
    pub fn new<E>(
        select_adapter: impl FnOnce(&mut AdaptersIter<'_>) -> Result<Adapter, E>,
    ) -> Result<GpuContext, ContextCreationError<E>> {
        let entry = Entry::linked();
        let app_info = vk::ApplicationInfo {
            api_version: vk::make_api_version(0, 1, 3, 0),
            ..Default::default()
        };
        let create_info = vk::InstanceCreateInfo {
            p_application_info: &app_info,
            ..Default::default()
        };

        let instance = unsafe { entry.create_instance(&create_info, None) }
            .map_err(ContextCreationError::Internal)?;

        let destroy_instance = Defer(
            || unsafe { instance.destroy_instance(None) }
        );

        let mut adapters = unsafe { AdaptersIter::new(&instance) }
            .map_err(ContextCreationError::Internal)?;

        let adapter = select_adapter(&mut adapters)
            .map_err(ContextCreationError::DeviceSelectError)?;

        let device = unsafe {
            let queue_create_info = vk::DeviceQueueCreateInfo {
                queue_family_index: 0,
                queue_count: 1,
                p_queue_priorities: &1.0,
                ..Default::default()
            };

            instance.create_device(
                adapter.0,
                &vk::DeviceCreateInfo {
                    queue_create_info_count: 1,
                    p_queue_create_infos: &queue_create_info,
                    ..Default::default()
                },
                None
            )
        }.map_err(ContextCreationError::Internal)?;

        let destroy_device = Defer(
            || unsafe { device.destroy_device(None) }
        );

        let executor = unsafe { Executor::new(&device, 0) }
            .map_err(ContextCreationError::Internal)?;

        destroy_device.cancel();
        destroy_instance.cancel();

        Ok(GpuContext {
            shared: Arc::new(SharedContext {
                instance,
                device,
                mutable: Mutex::new(MutableContext),
            }),
            executor
        })
    }

    pub fn with_first_adapter() -> Result<GpuContext, ContextCreationError<NoAdaptersFound>> {
        Self::new(|adapters| {
            adapters.next()
                .map(|info| info.adapter)
                .ok_or(NoAdaptersFound)
        })
    }
}

impl Drop for GpuContext {
    fn drop(&mut self) {
        unsafe {
            self.executor.destroy(&self.shared.device);
        }
    }
}

impl GpuContext {

}