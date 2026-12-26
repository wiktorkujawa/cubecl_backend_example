mod tabs;

use std::sync::Arc;

use compute::{list_devices, open_default, open_device, ComputeOps, DeviceDescriptor};
use eframe::egui::{self};

use tabs::calculate_average::CalculateAverageTab;
use tabs::heat_simulation::HeatSimulationTab;
use tabs::mandelbrot::MandelbrotTab;
use tabs::{Tab, TabContext};

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 900.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Compute frontend",
        native_options,
        Box::new(|_cc| Ok(Box::new(FrontendApp::new()))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    console_error_panic_hook::set_once();
    wasm_bindgen_futures::spawn_local(async {
        if let Err(err) = compute::init().await {
            web_sys::console::error_1(&format!("compute init failed: {err}").into());
            return;
        }

        let window = web_sys::window().expect("window");
        let document = window.document().expect("document");
        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("canvas element");

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|_cc| Ok(Box::new(FrontendApp::new()))),
            )
            .await
            .expect("failed to start the web app");
    });
}

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;

struct FrontendApp {
    devices: Vec<DeviceDescriptor>,
    selected_id: Option<String>,
    backend: Option<Arc<dyn ComputeOps>>,
    device_status: String,
    tab: Tab,
    average: CalculateAverageTab,
    heat: HeatSimulationTab,
    mandelbrot: MandelbrotTab,
}

impl FrontendApp {
    fn new() -> Self {
        let devices = list_devices();
        let selected_id = devices
            .iter()
            .find(|device| device.available)
            .map(|device| device.id.clone());
        let mut app = Self {
            devices,
            selected_id,
            backend: None,
            device_status: String::new(),
            tab: Tab::CalculateAverage,
            average: CalculateAverageTab::new(),
            heat: HeatSimulationTab::new(),
            mandelbrot: MandelbrotTab::new(),
        };
        app.open_selected();
        app
    }

    fn open_selected(&mut self) {
        let opened = match self.selected_id.as_deref() {
            Some(id) => open_device(id),
            None => open_default(),
        };
        match opened {
            Ok(backend) => {
                self.device_status = format!("Backend: {}", backend.name());
                self.backend = Some(Arc::from(backend));
            }
            Err(err) => {
                self.backend = None;
                self.device_status = err.to_string();
            }
        }
    }

    fn selected_limits(&self) -> Option<&compute::DeviceLimits> {
        let selected_id = self.selected_id.as_deref()?;
        self.devices
            .iter()
            .find(|device| device.id == selected_id)
            .and_then(|device| device.limits.as_ref())
    }
}

impl eframe::App for FrontendApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Compute demo");
            ui.label(
                "The frontend calls only the ComputeOps trait. CubeCL stays in the compute library.",
            );
            ui.separator();

            let mut newly_selected = None;
            ui.horizontal_top(|ui| {
                ui.vertical(|ui| {
                    ui.label("Device:");
                    for device in &self.devices {
                        ui.add_enabled_ui(device.available, |ui| {
                            let selected = self.selected_id.as_deref() == Some(device.id.as_str());
                            let text = match &device.hardware_name {
                                Some(name) => format!("{}  ({name})", device.label),
                                None => device.label.clone(),
                            };
                            if ui.radio(selected, text).clicked() && device.available {
                                newly_selected = Some(device.id.clone());
                            }
                        });
                    }
                });

                ui.add_space(32.0);
                ui.vertical(|ui| {
                    ui.label(&self.device_status);
                    if let Some(limits) = self.selected_limits() {
                        ui.label(format!(
                            "Max cube count: {} x {} x {}",
                            limits.max_cube_count.0,
                            limits.max_cube_count.1,
                            limits.max_cube_count.2
                        ));
                        ui.label(format!(
                            "Max cube dim: {} x {} x {}",
                            limits.max_cube_dim.0, limits.max_cube_dim.1, limits.max_cube_dim.2
                        ));
                        ui.label(format!(
                            "Max units per cube: {}",
                            limits.max_units_per_cube
                        ));
                        ui.label(format!(
                            "Shared memory: {} bytes",
                            limits.max_shared_memory_size
                        ));
                        ui.label(format!(
                            "Plane size: {}, compute units: {}",
                            limits.plane_size, limits.compute_units
                        ));
                    }
                });
            });
            if let Some(id) = newly_selected {
                self.selected_id = Some(id);
                self.open_selected();
            }

            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::CalculateAverage, "calculate_average");
                ui.selectable_value(&mut self.tab, Tab::HeatSimulation, "heat_simulation");
                ui.selectable_value(&mut self.tab, Tab::Mandelbrot, "mandelbrot");
            });
            ui.separator();

            let ctx = TabContext {
                backend: self.backend.as_deref(),
                #[cfg(target_arch = "wasm32")]
                backend_arc: self.backend.clone(),
                devices: &self.devices,
                selected_id: self.selected_id.as_deref(),
            };

            match self.tab {
                Tab::CalculateAverage => self.average.ui(ui, &ctx),
                Tab::HeatSimulation => self.heat.ui(ui, &ctx),
                Tab::Mandelbrot => self.mandelbrot.ui(ui, &ctx),
            }
        });
    }
}
