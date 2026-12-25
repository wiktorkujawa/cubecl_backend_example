use std::time::{SystemTime, UNIX_EPOCH};

use compute::{hot_center, hot_left_wall, random_grid};
use eframe::egui::{self, TextureHandle};

use super::{
    compare_with_cpu, ensure_heatmap, grid_picker, show_heatmap, TabContext, DEFAULT_GRID_SIZE,
    GRID_SIZES,
};

pub struct HeatSimulationTab {
    grid_size: usize,
    iterations: u32,
    cells: Vec<f32>,
    heatmap: Option<TextureHandle>,
    status: String,
}

impl HeatSimulationTab {
    pub fn new() -> Self {
        let grid_size = DEFAULT_GRID_SIZE;
        Self {
            grid_size,
            iterations: 2000,
            cells: hot_center(grid_size, grid_size),
            heatmap: None,
            status: "Generate a grid, then run the simulation.".to_string(),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &TabContext<'_>) {
        ui.heading("heat_simulation");
        ui.label("Cube layout comes from grid size, iterations and device limits.");

        if grid_picker(ui, &GRID_SIZES, &mut self.grid_size) {
            self.set_grid(hot_center(self.grid_size, self.grid_size));
        }

        ui.horizontal(|ui| {
            ui.label("Iterations:");
            ui.add(egui::DragValue::new(&mut self.iterations).range(1..=10000));
        });

        ui.horizontal(|ui| {
            if ui.button("Hot center").clicked() {
                self.set_grid(hot_center(self.grid_size, self.grid_size));
            }
            if ui.button("Hot left wall").clicked() {
                self.set_grid(hot_left_wall(self.grid_size, self.grid_size));
            }
            if ui.button("Random").clicked() {
                let seed = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_nanos() as u64)
                    .unwrap_or(1);
                self.set_grid(random_grid(self.grid_size, self.grid_size, seed));
            }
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
            "heat-simulation",
            &self.cells,
            self.grid_size,
        );
        show_heatmap(ui, &self.heatmap);
    }

    fn set_grid(&mut self, cells: Vec<f32>) {
        self.cells = cells;
        self.heatmap = None;
        self.status = format!("{}x{} grid ready.", self.grid_size, self.grid_size);
    }

    fn run(&mut self, ctx: &TabContext<'_>, compare_cpu: bool) {
        let Some(backend) = ctx.backend else {
            self.status = "No active backend.".to_string();
            return;
        };

        let width = self.grid_size;
        let height = self.grid_size;
        let iterations = self.iterations;
        let input = self.cells.clone();

        match backend.simulate_heat(&input, width, height, iterations) {
            Ok(result) => {
                let mut status = format!(
                    "{}  {}x{}  {} iters  {:.2} ms",
                    backend.name(),
                    width,
                    height,
                    iterations,
                    result.elapsed_ms
                );
                if compare_cpu {
                    status.push_str(&compare_with_cpu(
                        ctx,
                        result.elapsed_ms,
                        |cpu| cpu.simulate_heat(&input, width, height, iterations),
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
