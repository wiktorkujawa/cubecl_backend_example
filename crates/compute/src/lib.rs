//! Shared compute operations.
//!
//! Frontends depend on [`ComputeOps`]. Device runtimes stay inside this crate.

mod cubecl_backend;
mod device;
mod error;
mod ops;

#[cfg(test)]
mod tests;

pub use cubecl_backend::CubeClBackend;
pub use device::{DeviceDescriptor, DeviceLimits};
pub use error::ComputeError;
pub use ops::{
    hot_center, hot_left_wall, random_grid, ComputeFuture, ComputeOps, HeatResult, MandelbrotResult,
};

/// Prepare runtimes that cannot start from a blocking call.
///
/// On the browser this opens the WebGPU adapter. Native builds return immediately.
pub async fn init() -> Result<(), ComputeError> {
    #[cfg(all(target_family = "wasm", feature = "wgpu"))]
    {
        let mut opened = false;
        for device in cubecl::Device::enumerate_all() {
            if let cubecl::Device::Wgpu(wgpu_device) = device {
                cubecl::wgpu::try_init_setup_async::<cubecl::wgpu::AutoGraphicsApi>(
                    &wgpu_device,
                    Default::default(),
                )
                .await
                .map_err(|err| ComputeError::ReadFailed(format!("wgpu init failed: {err}")))?;
                opened = true;
            }
        }
        if !opened {
            return Err(ComputeError::NoDevice);
        }
    }
    Ok(())
}

/// All runtime options. Unavailable ones on this machine are marked disabled.
pub fn list_devices() -> Vec<DeviceDescriptor> {
    CubeClBackend::list_devices()
}

/// Open the most capable available device.
pub fn open_default() -> Result<Box<dyn ComputeOps>, ComputeError> {
    Ok(Box::new(CubeClBackend::open_default()?))
}

/// Open a device previously returned by [`list_devices`].
pub fn open_device(id: &str) -> Result<Box<dyn ComputeOps>, ComputeError> {
    Ok(Box::new(CubeClBackend::open_device(id)?))
}
