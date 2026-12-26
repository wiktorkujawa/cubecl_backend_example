use eframe::egui;

use super::TabContext;

pub struct CalculateAverageTab {
    input_text: String,
    result: String,
    #[cfg(target_arch = "wasm32")]
    pending: super::JobSlot<String>,
    #[cfg(target_arch = "wasm32")]
    busy: bool,
}

impl CalculateAverageTab {
    pub fn new() -> Self {
        Self {
            input_text: "1, 2, 3, 4".to_string(),
            result: String::new(),
            #[cfg(target_arch = "wasm32")]
            pending: super::new_job_slot(),
            #[cfg(target_arch = "wasm32")]
            busy: false,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &TabContext<'_>) {
        #[cfg(target_arch = "wasm32")]
        self.take_pending();

        ui.heading("calculate_average");
        ui.label("Numbers (comma- or space-separated):");
        ui.text_edit_singleline(&mut self.input_text);
        if ui
            .add_enabled(!self.is_busy(), egui::Button::new("Calculate average"))
            .clicked()
        {
            self.calculate(ui, ctx);
        }
        ui.label(&self.result);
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
            self.result = result;
            self.busy = false;
        }
    }

    fn calculate(&mut self, ui: &egui::Ui, ctx: &TabContext<'_>) {
        let values = match parse_f32_list(&self.input_text) {
            Ok(values) => values,
            Err(err) => {
                self.result = err;
                return;
            }
        };

        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = ui;
            let Some(backend) = ctx.backend else {
                self.result = "No active backend.".to_string();
                return;
            };
            match backend.calculate_average(&values) {
                Ok(average) => {
                    self.result = format!("{}  ->  average = {average}", backend.name());
                }
                Err(err) => self.result = err.to_string(),
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let Some(backend) = ctx.backend_arc.clone() else {
                self.result = "No active backend.".to_string();
                return;
            };
            self.busy = true;
            self.result = "Running...".to_string();
            let pending = self.pending.clone();
            let egui_ctx = ui.ctx().clone();
            wasm_bindgen_futures::spawn_local(async move {
                let text = match backend.calculate_average_async(&values).await {
                    Ok(average) => format!("{}  ->  average = {average}", backend.name()),
                    Err(err) => err.to_string(),
                };
                *pending.borrow_mut() = Some(text);
                egui_ctx.request_repaint();
            });
        }
    }
}

fn parse_f32_list(text: &str) -> Result<Vec<f32>, String> {
    let mut values = Vec::new();
    for token in text.split(|c: char| c == ',' || c.is_whitespace()) {
        if token.is_empty() {
            continue;
        }
        let value = token
            .parse::<f32>()
            .map_err(|_| format!("invalid number: {token}"))?;
        values.push(value);
    }
    Ok(values)
}
