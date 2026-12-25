use eframe::egui;

use super::TabContext;

pub struct CalculateAverageTab {
    input_text: String,
    result: String,
}

impl CalculateAverageTab {
    pub fn new() -> Self {
        Self {
            input_text: "1, 2, 3, 4".to_string(),
            result: String::new(),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, ctx: &TabContext<'_>) {
        ui.heading("calculate_average");
        ui.label("Numbers (comma- or space-separated):");
        ui.text_edit_singleline(&mut self.input_text);
        if ui.button("Calculate average").clicked() {
            self.calculate(ctx);
        }
        ui.label(&self.result);
    }

    fn calculate(&mut self, ctx: &TabContext<'_>) {
        let Some(backend) = ctx.backend else {
            self.result = "No active backend.".to_string();
            return;
        };

        match parse_f32_list(&self.input_text) {
            Ok(values) => match backend.calculate_average(&values) {
                Ok(average) => {
                    self.result = format!("{}  ->  average = {average}", backend.name());
                }
                Err(err) => self.result = err.to_string(),
            },
            Err(err) => self.result = err,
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
