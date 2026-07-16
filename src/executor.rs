use std::mem::MaybeUninit;
use ash::{vk, Device};
use ash::prelude::VkResult;
use ash::vk::CommandBufferAllocateInfo;
use crate::utils::Defer;

pub(crate) struct Executor {
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    command_buffer: vk::CommandBuffer,
}

impl Executor {
    pub(crate) unsafe fn new(
        device: &Device,
        queue_family_idx: u32
    ) -> VkResult<Self> {
        let queue = unsafe {
            device.get_device_queue(queue_family_idx, 0)
        };

        let command_pool = unsafe {
            device.create_command_pool(&vk::CommandPoolCreateInfo {
                flags: vk::CommandPoolCreateFlags::empty(),
                queue_family_index: queue_family_idx,
                ..Default::default()
            }, None)
        }?;

        let destroy_pool = Defer(
            || unsafe { device.destroy_command_pool(command_pool, None) }
        );

        let mut command_buffer = MaybeUninit::uninit();
        let result = unsafe {
            (device.fp_v1_0().allocate_command_buffers)(
                device.handle(),
                &CommandBufferAllocateInfo {
                    command_pool,
                    level: vk::CommandBufferLevel::PRIMARY,
                    command_buffer_count: 1,
                    ..Default::default()
                },
                command_buffer.as_mut_ptr()
            )
        };

        if result != vk::Result::SUCCESS {
            return Err(result);
        }

        destroy_pool.cancel();

        Ok(Executor {
            queue,
            command_pool,
            command_buffer: unsafe { command_buffer.assume_init() },
        })
    }

    pub(crate) unsafe fn destroy(&self, device: &Device) {
        unsafe {
            device.destroy_command_pool(self.command_pool, None);
        }
    }
}
