use eframe::egui::{self, TextureHandle};

use super::{
    compare_with_cpu, ensure_heatmap, grid_picker, show_heatmap, TabContext, DEFAULT_GRID_SIZE,
    MANDELBROT_GRID_SIZES, MANDELBROT_MAX_ITER,
};

pub struct MandelbrotTab {
    grid_size: usize,
    max_iter: u32,
    cells: Vec<f32>,
    heatmap: Option<TextureHandle>,
    status: String,
}

impl MandelbrotTab {
    pub fn new() -> Self {
        let grid_size = DEFAULT_GRID_SIZE;
        Self {
            grid_size,
            max_iter: 256,
            cells: vec![0.0; grid_size * grid_size],
            heatmap: None,
            status: "Choose a grid and run Mandelbrot.".to_string(),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &TabContext<'_>) {
        ui.heading("mandelbrot");
        ui.label("Cube layout comes from grid size, iterations and device limits.");

        if grid_picker(ui, &MANDELBROT_GRID_SIZES, &mut self.grid_size) {
            self.cells = vec![0.0; self.grid_size * self.grid_size];
            self.heatmap = None;
            self.status = format!("{}x{} grid ready.", self.grid_size, self.grid_size);
        }

        ui.horizontal(|ui| {
            ui.label("Max iterations:");
            ui.add(egui::DragValue::new(&mut self.max_iter).range(1..=MANDELBROT_MAX_ITER));
        });

        ui.horizontal(|ui| {
            if ui.button("Run on selected device").clicked() {
                self.run(ctx, false);
            }
            if ui.button("Run and compare with CPU").clicked() {
                self.run(ctx, true);
            }
        });

        ui.label(&self.status);
        ensure_heatmap(
            ui.ctx(),
            &mut self.heatmap,
            "mandelbrot",
            &self.cells,
            self.grid_size,
        );
        show_heatmap(ui, &self.heatmap);
    }

    fn run(&mut self, ctx: &TabContext<'_>, compare_cpu: bool) {
        let Some(backend) = ctx.backend else {
            self.status = "No active backend.".to_string();
            return;
        };

        let width = self.grid_size;
        let height = self.grid_size;
        let max_iter = self.max_iter;

        match backend.mandelbrot(width, height, max_iter) {
            Ok(result) => {
                let mut status = format!(
                    "{}  {}x{}  {} iters  {:.2} ms",
                    backend.name(),
                    width,
                    height,
                    max_iter,
                    result.elapsed_ms
                );
                if compare_cpu {
                    status.push_str(&compare_with_cpu(
                        ctx,
                        result.elapsed_ms,
                        |cpu| cpu.mandelbrot(width, height, max_iter),
                        |cpu_result| cpu_result.elapsed_ms,
                    ));
                }
                self.cells = result.cells;
                self.heatmap = None;
                self.status = status;
            }
            Err(err) => self.status = err.to_string(),
        }
    }
}
