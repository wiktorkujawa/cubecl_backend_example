/// Maximum launch resources reported by a device.
///
/// Cube counts and cube dimensions are limited per axis, matching the device
/// grid and block limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceLimits {
    pub max_cube_count: (u32, u32, u32),
    pub max_cube_dim: (u32, u32, u32),
    pub max_units_per_cube: u32,
    pub max_shared_memory_size: usize,
    pub plane_size: u32,
    pub compute_units: u32,
}

/// A device the frontend can show and reopen without knowing CubeCL types.
///
/// Unavailable runtimes stay in the list so the UI can show them disabled.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceDescriptor {
    pub id: String,
    pub label: String,
    pub hardware_name: Option<String>,
    pub limits: Option<DeviceLimits>,
    pub available: bool,
}
