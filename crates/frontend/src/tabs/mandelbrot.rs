#[cfg(target_arch = "wasm32")]
use compute::MandelbrotResult;
use eframe::egui::{self, TextureHandle};

use super::{
    ensure_heatmap, grid_picker, show_heatmap, TabContext, DEFAULT_GRID_SIZE,
    MANDELBROT_GRID_SIZES, MANDELBROT_MAX_ITER,
};
#[cfg(not(target_arch = "wasm32"))]
use super::compare_with_cpu;

pub struct MandelbrotTab {
    grid_size: usize,
    max_iter: u32,
    cells: Vec<f32>,
    heatmap: Option<TextureHandle>,
    status: String,
    #[cfg(target_arch = "wasm32")]
    pending: super::JobSlot<Result<(MandelbrotResult, String), String>>,
    #[cfg(target_arch = "wasm32")]
    busy: bool,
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
            #[cfg(target_arch = "wasm32")]
            pending: super::new_job_slot(),
            #[cfg(target_arch = "wasm32")]
            busy: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &TabContext<'_>) {
        #[cfg(target_arch = "wasm32")]
        self.take_pending();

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
            "mandelbrot",
            &self.cells,
            self.grid_size,
        );
        show_heatmap(ui, &self.heatmap);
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

    #[cfg(target_arch = "wasm32")]
    fn take_pending(&mut self) {
        if let Some(result) = self.pending.borrow_mut().take() {
            self.busy = false;
            match result {
                Ok((mandelbrot, status)) => {
                    self.cells = mandelbrot.cells;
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
        let max_iter = self.max_iter;

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = ui;
            let Some(backend) = ctx.backend else {
                self.status = "No active backend.".to_string();
                return;
            };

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
                let outcome = match backend.mandelbrot_async(width, height, max_iter).await {
                    Ok(result) => {
                        let status = format!(
                            "{}  {}x{}  {} iters  {:.2} ms",
                            backend.name(),
                            width,
                            height,
                            max_iter,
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
