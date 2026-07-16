use std::sync::Arc;
use ash::vk;
use glam::UVec2;
use crate::context::SharedContext;

struct TextureInner {
    context: Arc<SharedContext>,
    image: vk::Image,
    size: UVec2,
}

impl Drop for TextureInner {
    fn drop(&mut self) {
        unsafe {
            self.context.device.destroy_image(self.image, None);
        }
    }
}

#[derive(Clone)]
pub struct Texture(Arc<TextureInner>);

impl Texture {}