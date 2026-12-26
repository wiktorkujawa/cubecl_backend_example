pub mod calculate_average;
pub mod heat_simulation;
pub mod mandelbrot;

#[cfg(target_arch = "wasm32")]
use std::sync::Arc;

use compute::ComputeOps;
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

pub struct HeatmapTabLayout {
    pub available: egui::Rect,
    pub controls: egui::Rect,
    pub heatmap: egui::Rect,
}

pub fn heatmap_tab_layout(ui: &egui::Ui) -> HeatmapTabLayout {
    let clip = ui.clip_rect();
    let available = ui.available_rect_before_wrap();
    let top = available.top();
    let left = available.left().max(clip.left());
    let right = clip.right();
    let bottom = clip.bottom();
    let width = (right - left).max(1.0);
    let height = (bottom - top).max(1.0);
    let side = height.min(width * 0.42).max(1.0);
    let gap = 12.0;
    let heatmap = egui::Rect::from_min_size(egui::pos2(right - side, top), egui::vec2(side, side));
    let controls = egui::Rect::from_min_max(
        egui::pos2(left, top),
        egui::pos2((heatmap.left() - gap).max(left), bottom),
    );

    HeatmapTabLayout {
        available: egui::Rect::from_min_max(egui::pos2(left, top), egui::pos2(right, bottom)),
        controls,
        heatmap,
    }
}

pub fn heatmap_controls_ui(rect: egui::Rect) -> egui::UiBuilder {
    egui::UiBuilder::new()
        .max_rect(rect)
        .layout(egui::Layout::top_down(egui::Align::Min))
}

pub fn show_heatmap(ui: &egui::Ui, texture: &Option<TextureHandle>, rect: egui::Rect) {
    if let Some(texture) = texture {
        ui.painter().image(
            texture.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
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
