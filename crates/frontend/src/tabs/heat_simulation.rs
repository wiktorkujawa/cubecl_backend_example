use compute::{hot_center, hot_left_wall, random_grid};
#[cfg(target_arch = "wasm32")]
use compute::HeatResult;
use eframe::egui::{self, TextureHandle};

use super::{
    ensure_heatmap, grid_picker, show_heatmap, TabContext, DEFAULT_GRID_SIZE, GRID_SIZES,
};
#[cfg(not(target_arch = "wasm32"))]
use super::compare_with_cpu;

pub struct HeatSimulationTab {
    grid_size: usize,
    iterations: u32,
    cells: Vec<f32>,
    heatmap: Option<TextureHandle>,
    status: String,
    #[cfg(target_arch = "wasm32")]
    random_seed: u64,
    #[cfg(target_arch = "wasm32")]
    pending: super::JobSlot<Result<(HeatResult, String), String>>,
    #[cfg(target_arch = "wasm32")]
    busy: bool,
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
            #[cfg(target_arch = "wasm32")]
            random_seed: 1,
            #[cfg(target_arch = "wasm32")]
            pending: super::new_job_slot(),
            #[cfg(target_arch = "wasm32")]
            busy: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &TabContext<'_>) {
        #[cfg(target_arch = "wasm32")]
        self.take_pending();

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
                let seed = self.random_seed();
                self.set_grid(random_grid(self.grid_size, self.grid_size, seed));
            }
        });

        ui.horizontal(|ui| {
            if ui
                .add_enabled(!self.is_busy(), egui::Button::new("Run on selected device"))
                .clicked()
            {
                self.run(ui, ctx, false);
            }
            if ui
                .add_enabled(
                    !self.is_busy(),
                    egui::Button::new("Run and compare with CPU"),
                )
                .clicked()
            {
                self.run(ui, ctx, true);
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

    fn is_busy(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.busy
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            false
        }
    }

    fn random_seed(&mut self) -> u64 {
        #[cfg(target_arch = "wasm32")]
        {
            self.random_seed = self.random_seed.wrapping_add(1);
            self.random_seed
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            use std::time::{SystemTime, UNIX_EPOCH};
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos() as u64)
                .unwrap_or(1)
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn take_pending(&mut self) {
        if let Some(result) = self.pending.borrow_mut().take() {
            self.busy = false;
            match result {
                Ok((heat, status)) => {
                    self.cells = heat.cells;
                    self.heatmap = None;
                    self.status = status;
                }
                Err(err) => self.status = err,
            }
        }
    }

    fn run(&mut self, ui: &egui::Ui, ctx: &TabContext<'_>, compare_cpu: bool) {
        let width = self.grid_size;
        let height = self.grid_size;
        let iterations = self.iterations;
        let input = self.cells.clone();

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = ui;
            let Some(backend) = ctx.backend else {
                self.status = "No active backend.".to_string();
                return;
            };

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

        #[cfg(target_arch = "wasm32")]
        {
            let _ = compare_cpu;
            let Some(backend) = ctx.backend_arc.clone() else {
                self.status = "No active backend.".to_string();
                return;
            };
            self.busy = true;
            self.status = "Running...".to_string();
            let pending = self.pending.clone();
            let egui_ctx = ui.ctx().clone();
            wasm_bindgen_futures::spawn_local(async move {
                let outcome = match backend
                    .simulate_heat_async(&input, width, height, iterations)
                    .await
                {
                    Ok(result) => {
                        let status = format!(
                            "{}  {}x{}  {} iters  {:.2} ms",
                            backend.name(),
                            width,
                            height,
                            iterations,
                            result.elapsed_ms
                        );
                        Ok((result, status))
                    }
                    Err(err) => Err(err.to_string()),
                };
                *pending.borrow_mut() = Some(outcome);
                egui_ctx.request_repaint();
            });
        }
    }
}
