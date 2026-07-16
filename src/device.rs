use std::ffi::CStr;
use ash::{vk, Instance};
use std::vec;
use ash::prelude::VkResult;

#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, Ord, PartialOrd)]
pub struct Adapter(pub(crate) vk::PhysicalDevice);

#[derive(Debug)]
pub struct AdapterInfo {
    pub adapter: Adapter,
    pub api_version: u32,
    pub driver_version: u32,
    pub vendor_id: u32,
    pub device_id: u32,
    pub adapter_type: AdapterType,
    pub name: String
}

impl AdapterInfo {
    unsafe fn new(adapter: Adapter, properties: &vk::PhysicalDeviceProperties) -> Self {
        let name = unsafe {
            String::from_utf8_unchecked(
                CStr::from_ptr(properties.device_name.as_ptr())
                    .to_bytes().to_vec()
            )
        };

        Self {
            adapter,
            name,
            api_version: properties.api_version,
            driver_version: properties.driver_version,
            vendor_id: properties.vendor_id,
            device_id: properties.device_id,
            adapter_type: AdapterType::from_raw(properties.device_type),
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum AdapterType {
    Other,
    IntegratedGpu,
    DiscreteGpu,
    VirtualGpu,
    Cpu,
}

impl AdapterType {
    fn from_raw(type_raw: vk::PhysicalDeviceType) -> Self {
        match type_raw {
            vk::PhysicalDeviceType::INTEGRATED_GPU => Self::IntegratedGpu,
            vk::PhysicalDeviceType::DISCRETE_GPU => Self::DiscreteGpu,
            vk::PhysicalDeviceType::VIRTUAL_GPU => Self::VirtualGpu,
            vk::PhysicalDeviceType::CPU => Self::Cpu,
            _ => Self::Other,
        }
    }
}

pub struct AdaptersIter<'a> {
    inner: vec::IntoIter<vk::PhysicalDevice>,
    instance: &'a Instance,
}

impl<'a> AdaptersIter<'a> {
    pub(super) unsafe fn new(instance: &Instance) -> VkResult<AdaptersIter<'_>> {
        unsafe { instance.enumerate_physical_devices() }
            .map(|l| AdaptersIter{
                inner: l.into_iter(),
                instance
            })
    }
}

impl<'a> Iterator for AdaptersIter<'a> {
    type Item = AdapterInfo;

    fn next(&mut self) -> Option<Self::Item> {
        let Some(adapter) = self.inner.next() else {
            return None;
        };

        let mut properties = vk::PhysicalDeviceProperties2::default();

        unsafe {
            self.instance.get_physical_device_properties2(adapter, &mut properties);
            Some(AdapterInfo::new(Adapter(adapter), &properties.properties))
        }
    }
}