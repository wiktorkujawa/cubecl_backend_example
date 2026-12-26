use cubecl::prelude::*;
use cubecl::{Device, RuntimeId};

use crate::ops::{
    calculate_average, mandelbrot, simulate_heat, ComputeFuture, HeatResult, MandelbrotResult,
};
use crate::{ComputeError, ComputeOps, DeviceDescriptor, DeviceLimits};

const RUNTIME_CATALOG: [(RuntimeId, &str); 5] = [
    (RuntimeId::Cuda, "CUDA"),
    (RuntimeId::Hip, "HIP"),
    (RuntimeId::Metal, "Metal"),
    (RuntimeId::Wgpu, "wgpu"),
    (RuntimeId::Cpu, "CPU"),
];

pub struct CubeClBackend {
    client: Client,
    name: String,
    limits: DeviceLimits,
}

impl CubeClBackend {
    pub fn list_devices() -> Vec<DeviceDescriptor> {
        let available = Device::enumerate_all();
        let mut devices = Vec::new();

        for (runtime, label) in RUNTIME_CATALOG {
            let matching: Vec<&Device> = available
                .iter()
                .filter(|device| device.runtime() == runtime)
                .collect();

            if matching.is_empty() {
                devices.push(DeviceDescriptor {
                    id: format!("unavailable:{label}"),
                    label: label.to_string(),
                    hardware_name: None,
                    limits: None,
                    available: false,
                });
                continue;
            }

            let many = matching.len() > 1;
            for (index, device) in matching.into_iter().enumerate() {
                let (hardware_name, limits) = device_info(device);
                devices.push(DeviceDescriptor {
                    id: device_id(device),
                    label: available_label(label, device, index, many),
                    hardware_name: Some(hardware_name),
                    limits: Some(limits),
                    available: true,
                });
            }
        }

        devices
    }

    pub fn open_default() -> Result<Self, ComputeError> {
        if Device::enumerate_all().is_empty() {
            return Err(ComputeError::NoDevice);
        }
        Self::from_device(Device::default())
    }

    pub fn open_device(id: &str) -> Result<Self, ComputeError> {
        let listed = Self::list_devices()
            .into_iter()
            .find(|device| device.id == id)
            .ok_or_else(|| ComputeError::UnknownDevice(id.to_string()))?;
        if !listed.available {
            return Err(ComputeError::UnknownDevice(id.to_string()));
        }

        let device = Device::enumerate_all()
            .into_iter()
            .find(|device| device_id(device) == id)
            .ok_or_else(|| ComputeError::UnknownDevice(id.to_string()))?;
        Self::from_device(device)
    }

    fn from_device(device: Device) -> Result<Self, ComputeError> {
        let client = device.client();
        let (hardware_name, limits) = device_info(&device);
        let name = format!(
            "{} ({}, {})",
            client.name(),
            device_label(&device),
            hardware_name
        );
        Ok(Self {
            client,
            name,
            limits,
        })
    }
}

impl ComputeOps for CubeClBackend {
    fn name(&self) -> &str {
        &self.name
    }

    fn calculate_average(&self, input: &[f32]) -> Result<f32, ComputeError> {
        wait(self.calculate_average_async(input))
    }

    fn simulate_heat(
        &self,
        input: &[f32],
        width: usize,
        height: usize,
        iterations: u32,
    ) -> Result<HeatResult, ComputeError> {
        wait(self.simulate_heat_async(input, width, height, iterations))
    }

    fn mandelbrot(
        &self,
        width: usize,
        height: usize,
        max_iter: u32,
    ) -> Result<MandelbrotResult, ComputeError> {
        wait(self.mandelbrot_async(width, height, max_iter))
    }

    fn calculate_average_async<'a>(&'a self, input: &'a [f32]) -> ComputeFuture<'a, f32> {
        Box::pin(calculate_average(&self.client, &self.limits, input))
    }

    fn simulate_heat_async<'a>(
        &'a self,
        input: &'a [f32],
        width: usize,
        height: usize,
        iterations: u32,
    ) -> ComputeFuture<'a, HeatResult> {
        Box::pin(simulate_heat(
            &self.client,
            &self.limits,
            input,
            width,
            height,
            iterations,
        ))
    }

    fn mandelbrot_async<'a>(
        &'a self,
        width: usize,
        height: usize,
        max_iter: u32,
    ) -> ComputeFuture<'a, MandelbrotResult> {
        Box::pin(mandelbrot(&self.client, &self.limits, width, height, max_iter))
    }
}

fn wait<T>(future: ComputeFuture<'_, T>) -> Result<T, ComputeError> {
    #[cfg(not(target_family = "wasm"))]
    {
        crate::ops::read::wait(future)
    }
    #[cfg(target_family = "wasm")]
    {
        let _ = future;
        Err(ComputeError::ReadFailed(
            "browser callers must use the async compute methods".into(),
        ))
    }
}

fn device_id(device: &Device) -> String {
    format!("{device:?}")
}

fn device_info(device: &Device) -> (String, DeviceLimits) {
    let client = device.client();
    let properties = client.properties();
    let hardware = &properties.hardware;
    (
        properties.identity.name.clone(),
        DeviceLimits {
            max_cube_count: hardware.max_cube_count,
            max_cube_dim: hardware.max_cube_dim,
            max_units_per_cube: hardware.max_units_per_cube,
            max_shared_memory_size: hardware.max_shared_memory_size,
            plane_size: hardware.plane_size_min.max(1),
            compute_units: hardware
                .num_streaming_multiprocessors
                .or(hardware.num_cpu_cores)
                .unwrap_or(1)
                .max(1),
        },
    )
}

fn available_label(runtime: &str, device: &Device, index: usize, many: bool) -> String {
    if !many {
        return runtime.to_string();
    }

    match device {
        Device::Wgpu(_) => format!("{runtime} {}", wgpu_kind_label(device)),
        _ => format!("{runtime} {index}"),
    }
}

fn wgpu_kind_label(device: &Device) -> String {
    let debug = format!("{device:?}");
    if debug.contains("DiscreteGpu") {
        "Discrete GPU".to_string()
    } else if debug.contains("IntegratedGpu") {
        "Integrated GPU".to_string()
    } else {
        debug
    }
}

fn device_label(device: &Device) -> String {
    match device.runtime() {
        RuntimeId::Cuda => "CUDA".to_string(),
        RuntimeId::Hip => "HIP".to_string(),
        RuntimeId::Metal => "Metal".to_string(),
        RuntimeId::Wgpu => "wgpu".to_string(),
        RuntimeId::Cpu => "CPU".to_string(),
    }
}
