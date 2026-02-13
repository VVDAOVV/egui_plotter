use eframe::egui;
use egui_plot::{Line, Plot, PlotPoints, Legend, HLine, VLine, PlotBounds};
use meval::Expr;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Function Plotter",
        native_options,
        Box::new(|_cc| Box::new(FunctionPlotter::default())),
    )
}

#[derive(Default)]
struct FunctionPlotter {
    expr_text: String,
    expr_text2: String, // second function
    x_min_text: String,
    x_max_text: String,
    y_min_text: String,
    y_max_text: String,
    last_error: Option<String>,
}

impl eframe::App for FunctionPlotter {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.heading("Function Plotter");

                // Function inputs
                ui.horizontal(|ui| {
                    ui.label("f₁(x) =");
                    if self.expr_text.is_empty() {
                        self.expr_text = "sin(x)".to_string();
                    }
                    ui.text_edit_singleline(&mut self.expr_text);
                });
                ui.horizontal(|ui| {
                    ui.label("f₂(x) =");
                    if self.expr_text2.is_empty() {
                        self.expr_text2 = "cos(x)".to_string();
                    }
                    ui.text_edit_singleline(&mut self.expr_text2);
                });

                // Range inputs
                ui.horizontal(|ui| {
                    ui.label("X Range:");
                    if self.x_min_text.is_empty() {
                        self.x_min_text = "-10".to_string();
                    }
                    ui.text_edit_singleline(&mut self.x_min_text);
                    ui.label("to");
                    if self.x_max_text.is_empty() {
                        self.x_max_text = "10".to_string();
                    }
                    ui.text_edit_singleline(&mut self.x_max_text);

                    ui.label("   Y Range:");
                    ui.text_edit_singleline(&mut self.y_min_text);
                    ui.label("to");
                    ui.text_edit_singleline(&mut self.y_max_text);
                });

                // Build plot data
                let x_min = parse_or_default(&self.x_min_text, -10.0);
                let x_max = parse_or_default(&self.x_max_text, 10.0);

                let (points1, y_auto1, err1) = evaluate_series(&self.expr_text, x_min, x_max);
                let (points2, y_auto2, err2) = evaluate_series(&self.expr_text2, x_min, x_max);

                self.last_error = err1.or(err2);

                // Determine auto y range
                let y_auto_minmax = match (y_auto1, y_auto2) {
                    (Some((y1min, y1max)), Some((y2min, y2max))) => {
                        Some((y1min.min(y2min), y1max.max(y2max)))
                    }
                    (Some(v), None) | (None, Some(v)) => Some(v),
                    _ => None,
                };

                // Configure plot
                let plot = Plot::new("function_plot")
                    .legend(Legend::default())
                    .allow_boxed_zoom(true)
                    .allow_drag(true)
                    .allow_scroll(true);

                // Show plot
                plot.show(ui, |plot_ui| {
                    // First function (blue)
                    let line1 = Line::new(points1)
                        .color(egui::Color32::from_rgb(52, 152, 219))
                        .name(format!("f₁(x) = {}", self.expr_text));
                    plot_ui.line(line1);

                    // Second function (red)
                    let line2 = Line::new(points2)
                        .color(egui::Color32::RED)
                        .name(format!("f₂(x) = {}", self.expr_text2));
                    plot_ui.line(line2);

                    plot_ui.hline(HLine::new(0.0).color(egui::Color32::BLACK));
                    plot_ui.vline(VLine::new(0.0).color(egui::Color32::BLACK));

                    // Set bounds if needed
                    if let (Some(ymin), Some(ymax)) =
                        (parse_opt(&self.y_min_text), parse_opt(&self.y_max_text))
                    {
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max([x_min, ymin], [x_max, ymax]));
                    } else if let Some((ymin, ymax)) = y_auto_minmax {
                        let margin = ((ymax - ymin) * 0.1).max(1.0);
                        plot_ui.set_plot_bounds(PlotBounds::from_min_max(
                            [x_min, ymin - margin],
                            [x_max, ymax + margin],
                        ));
                    }
                });

                if let Some(e) = &self.last_error {
                    ui.colored_label(egui::Color32::RED, format!("Error: {e}"));
                }
            });
        });
    }
}

fn parse_or_default(text: &str, default: f64) -> f64 {
    text.trim().parse::<f64>().unwrap_or(default)
}

fn parse_opt(text: &str) -> Option<f64> {
    let t = text.trim();
    if t.is_empty() {
        None
    } else {
        t.parse::<f64>().ok()
    }
}

fn evaluate_series(expr_text: &str, x_min: f64, x_max: f64) -> (PlotPoints, Option<(f64, f64)>, Option<String>) {
    let expr_text = expr_text.replace('^', "**");

    let parsed = match expr_text.parse::<Expr>() {
        Ok(e) => e,
        Err(e) => return (PlotPoints::new(vec![]), None, Some(format!("Parse error: {e}"))),
    };

    let func = match parsed.bind("x") {
        Ok(f) => f,
        Err(e) => return (PlotPoints::new(vec![]), None, Some(format!("Binding error: {e}"))),
    };

    let n = 400usize;
    let dx = if n > 1 { (x_max - x_min) / (n as f64 - 1.0) } else { 0.0 };

    let mut pts: Vec<[f64; 2]> = Vec::with_capacity(n);
    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;

    for i in 0..n {
        let x = x_min + (i as f64) * dx;
        let y = func(x);
        if y.is_finite() {
            ymin = ymin.min(y);
            ymax = ymax.max(y);
        }
        pts.push([x, y]);
    }

    let y_minmax = if ymin.is_finite() && ymax.is_finite() && ymax >= ymin {
        Some((ymin, ymax))
    } else {
        None
    };

    (PlotPoints::new(pts), y_minmax, None)
}