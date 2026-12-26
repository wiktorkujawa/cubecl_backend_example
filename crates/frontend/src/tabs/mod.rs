pub mod calculate_average;
pub mod heat_simulation;
pub mod mandelbrot;

#[cfg(target_arch = "wasm32")]
use std::sync::Arc;

use compute::{ComputeOps, DeviceDescriptor};
#[cfg(not(target_arch = "wasm32"))]
use compute::open_device;
use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};

pub const GRID_SIZES: [usize; 7] = [64, 128, 256, 512, 1024, 2048, 4096];
pub const MANDELBROT_GRID_SIZES: [usize; 8] = [64, 128, 256, 512, 1024, 2048, 4096, 8192];
pub const DEFAULT_GRID_SIZE: usize = 1024;
pub const MANDELBROT_MAX_ITER: u32 = 100_000;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    CalculateAverage,
    HeatSimulation,
    Mandelbrot,
}

pub struct TabContext<'a> {
    pub backend: Option<&'a dyn ComputeOps>,
    #[cfg(target_arch = "wasm32")]
    pub backend_arc: Option<Arc<dyn ComputeOps>>,
    pub devices: &'a [DeviceDescriptor],
    pub selected_id: Option<&'a str>,
}

#[cfg(not(target_arch = "wasm32"))]
impl TabContext<'_> {
    pub fn cpu_device_id(&self) -> Option<String> {
        self.devices
            .iter()
            .find(|device| device.available && device.label == "CPU")
            .map(|device| device.id.clone())
    }
}

pub fn grid_picker(ui: &mut egui::Ui, sizes: &[usize], grid_size: &mut usize) -> bool {
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label("Grid:");
        for size in sizes.iter().copied() {
            if ui
                .selectable_label(*grid_size == size, format!("{size}x{size}"))
                .clicked()
                && *grid_size != size
            {
                *grid_size = size;
                changed = true;
            }
        }
    });
    changed
}

pub fn ensure_heatmap(
    ctx: &egui::Context,
    texture: &mut Option<TextureHandle>,
    texture_name: &str,
    cells: &[f32],
    grid_size: usize,
) {
    if texture.is_some() {
        return;
    }

    let pixels = cells.iter().copied().map(heat_color).collect::<Vec<_>>();
    let image = ColorImage::new([grid_size, grid_size], pixels);
    *texture = Some(ctx.load_texture(texture_name, image, TextureOptions::NEAREST));
}

pub fn show_heatmap(ui: &mut egui::Ui, texture: &Option<TextureHandle>) {
    if let Some(texture) = texture {
        ui.add(
            egui::Image::new((texture.id(), egui::vec2(420.0, 420.0))).maintain_aspect_ratio(true),
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn compare_with_cpu<T>(
    ctx: &TabContext<'_>,
    selected_ms: f64,
    run_cpu: impl FnOnce(&dyn ComputeOps) -> Result<T, compute::ComputeError>,
    cpu_ms: impl FnOnce(&T) -> f64,
) -> String {
    let Some(cpu_id) = ctx.cpu_device_id() else {
        return String::new();
    };
    if ctx.selected_id == Some(cpu_id.as_str()) {
        return String::new();
    }

    match open_device(&cpu_id).and_then(|cpu| run_cpu(cpu.as_ref())) {
        Ok(cpu_result) => {
            let cpu_elapsed = cpu_ms(&cpu_result);
            let speedup = if selected_ms > 0.0 {
                cpu_elapsed / selected_ms
            } else {
                0.0
            };
            format!("  |  CPU {cpu_elapsed:.2} ms  |  selected is {speedup:.2}x vs CPU")
        }
        Err(err) => format!("  |  CPU failed: {err}"),
    }
}

#[cfg(target_arch = "wasm32")]
pub type JobSlot<T> = std::rc::Rc<std::cell::RefCell<Option<T>>>;

#[cfg(target_arch = "wasm32")]
pub fn new_job_slot<T>() -> JobSlot<T> {
    std::rc::Rc::new(std::cell::RefCell::new(None))
}

fn heat_color(value: f32) -> Color32 {
    let t = value.clamp(0.0, 1.0);
    let r = (t * 255.0) as u8;
    let g = ((1.0 - (t - 0.5).abs() * 2.0) * 180.0) as u8;
    let b = ((1.0 - t) * 255.0) as u8;
    Color32::from_rgb(r, g, b)
}
