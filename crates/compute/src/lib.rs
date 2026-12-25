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
pub use ops::{hot_center, hot_left_wall, random_grid, ComputeOps, HeatResult, MandelbrotResult};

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
