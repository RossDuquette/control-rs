use std::any::Any;
use std::f64::consts::PI;

use eframe::App;
use egui::{CentralPanel, Color32, ComboBox, Context, DragValue, ScrollArea, SidePanel};
use egui_plot::{Legend, Line, Plot, PlotPoints};
use signal_processing::{
    Bias, Biquad, ExpMovingAverage, Filter, Gain, HighPass, LowPass, MovingAverage, Saturator,
};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1440.0, 920.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Signal Viz",
        options,
        Box::new(|_cc| Ok(Box::new(SignalVizApp::default()))),
    )
}

struct SignalVizApp {
    sample_rate_hz: f64,
    duration_secs: f64,
    input_stages: Vec<InputStage>,
    filter_stages: Vec<FilterStage>,
}

impl Default for SignalVizApp {
    fn default() -> Self {
        Self {
            sample_rate_hz: 200.0,
            duration_secs: 4.0,
            input_stages: vec![InputStage::default()],
            filter_stages: vec![FilterStage::default()],
        }
    }
}

impl App for SignalVizApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        SidePanel::left("control_panel")
            .resizable(true)
            .default_width(360.0)
            .show(ctx, |ui| {
                ui.heading("Signal Viz");
                ui.label(
                    "Build an input signal, run it through a filter chain, and inspect the result.",
                );
                ui.separator();

                ui.heading("Sampling");
                ui.horizontal(|ui| {
                    ui.label("Sample rate (Hz)");
                    ui.add(DragValue::new(&mut self.sample_rate_hz).speed(1.0));
                });
                ui.horizontal(|ui| {
                    ui.label("Duration (s)");
                    ui.add(DragValue::new(&mut self.duration_secs).speed(0.1));
                });

                ui.separator();
                ui.heading("Input Chain");
                ui.label(
                    "Each stage contributes a signal component. Stages are summed in listed order.",
                );
                self.render_input_editor(ui);

                ui.separator();
                ui.heading("Filter Chain");
                ui.label("Filters run in sequence from top to bottom.");
                self.render_filter_editor(ui);
            });

        let plot_result = self.generate_plot_data();

        CentralPanel::default().show(ctx, |ui| match plot_result {
            Ok(plot_data) => {
                ScrollArea::vertical().show(ui, |ui| {
                    ui.heading("Overlay");
                    Plot::new("overlay_plot")
                        .height(820.0)
                        .legend(Legend::default())
                        .show(ui, |plot_ui| {
                            plot_ui.line(
                                Line::new(
                                    "Input",
                                    PlotPoints::from_iter(plot_data.input_points.iter().copied()),
                                )
                                .color(Color32::LIGHT_BLUE),
                            );
                            for (index, series) in plot_data.filter_outputs.iter().enumerate() {
                                plot_ui.line(
                                    Line::new(
                                        series.label.clone(),
                                        PlotPoints::from_iter(series.points.iter().copied()),
                                    )
                                    .color(filter_color(index)),
                                );
                            }
                        });
                });
            }
            Err(error) => {
                ui.heading("Plot Error");
                ui.colored_label(Color32::LIGHT_RED, error);
            }
        });
    }
}

impl SignalVizApp {
    fn render_input_editor(&mut self, ui: &mut egui::Ui) {
        let mut move_up = None;
        let mut move_down = None;
        let mut remove = None;

        ScrollArea::vertical()
            .id_salt("input_scroll")
            .max_height(400.0)
            .show(ui, |ui| {
                let input_len = self.input_stages.len();
                for (index, stage) in self.input_stages.iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.strong(format!("Stage {}", index + 1));
                            if index > 0 && ui.small_button("Up").clicked() {
                                move_up = Some(index);
                            }
                            if index + 1 < input_len && ui.small_button("Down").clicked() {
                                move_down = Some(index);
                            }
                            if ui.small_button("Remove").clicked() {
                                remove = Some(index);
                            }
                        });

                        ComboBox::from_id_salt(("input_kind", index))
                            .selected_text(stage.kind.label())
                            .show_ui(ui, |ui| {
                                for kind in InputKind::ALL {
                                    ui.selectable_value(&mut stage.kind, kind, kind.label());
                                }
                            });

                        ui.horizontal(|ui| {
                            ui.label("Amplitude");
                            ui.add(DragValue::new(&mut stage.amplitude).speed(0.1));
                        });
                        ui.horizontal(|ui| {
                            ui.label("Offset");
                            ui.add(DragValue::new(&mut stage.offset).speed(0.1));
                        });

                        match stage.kind {
                            InputKind::Step => {
                                ui.horizontal(|ui| {
                                    ui.label("Step at (s)");
                                    ui.add(DragValue::new(&mut stage.step_at_secs).speed(0.1));
                                });
                            }
                            _ => {
                                ui.horizontal(|ui| {
                                    ui.label("Frequency (Hz)");
                                    ui.add(DragValue::new(&mut stage.frequency_hz).speed(0.1));
                                });
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
            });

        if let Some(index) = remove {
            self.input_stages.remove(index);
        } else if let Some(index) = move_up {
            self.input_stages.swap(index, index - 1);
        } else if let Some(index) = move_down {
            self.input_stages.swap(index, index + 1);
        }

        if ui.button("Add Input Stage").clicked() {
            self.input_stages.push(InputStage::default());
        }
    }

    fn render_filter_editor(&mut self, ui: &mut egui::Ui) {
        let mut move_up = None;
        let mut move_down = None;
        let mut remove = None;

        ScrollArea::vertical()
            .id_salt("filter_scroll")
            .max_height(500.0)
            .show(ui, |ui| {
                let filter_len = self.filter_stages.len();
                for (index, stage) in self.filter_stages.iter_mut().enumerate() {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.strong(format!("Filter {}", index + 1));
                            if index > 0 && ui.small_button("Up").clicked() {
                                move_up = Some(index);
                            }
                            if index + 1 < filter_len && ui.small_button("Down").clicked() {
                                move_down = Some(index);
                            }
                            if ui.small_button("Remove").clicked() {
                                remove = Some(index);
                            }
                        });

                        ComboBox::from_id_salt(("filter_kind", index))
                            .selected_text(stage.kind.label())
                            .show_ui(ui, |ui| {
                                for kind in FilterKind::ALL {
                                    ui.selectable_value(&mut stage.kind, kind, kind.label());
                                }
                            });

                        match stage.kind {
                            FilterKind::Bias => {
                                number_row(ui, "Offset", &mut stage.primary, 0.1);
                            }
                            FilterKind::Gain => {
                                number_row(ui, "Scale", &mut stage.primary, 0.1);
                            }
                            FilterKind::LowPass | FilterKind::HighPass => {
                                number_row(ui, "Cutoff (Hz)", &mut stage.primary, 0.1);
                                number_row(ui, "Zeta", &mut stage.secondary, 0.05);
                            }
                            FilterKind::MovingAverage => {
                                number_row(ui, "Samples", &mut stage.primary, 1.0);
                            }
                            FilterKind::ExpMovingAverage => {
                                number_row(ui, "Ratio", &mut stage.primary, 0.05);
                            }
                            FilterKind::Saturator => {
                                number_row(ui, "Min", &mut stage.primary, 0.1);
                                number_row(ui, "Max", &mut stage.secondary, 0.1);
                            }
                            FilterKind::Biquad => {
                                number_row(ui, "b0", &mut stage.primary, 0.1);
                                number_row(ui, "b1", &mut stage.secondary, 0.1);
                                number_row(ui, "b2", &mut stage.tertiary, 0.1);
                                number_row(ui, "a0", &mut stage.quaternary, 0.1);
                                number_row(ui, "a1", &mut stage.quinary, 0.1);
                                number_row(ui, "a2", &mut stage.senary, 0.1);
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
            });

        if let Some(index) = remove {
            self.filter_stages.remove(index);
        } else if let Some(index) = move_up {
            self.filter_stages.swap(index, index - 1);
        } else if let Some(index) = move_down {
            self.filter_stages.swap(index, index + 1);
        }

        if ui.button("Add Filter").clicked() {
            self.filter_stages.push(FilterStage::default());
        }
    }

    fn generate_plot_data(&self) -> Result<PlotData, String> {
        if self.sample_rate_hz <= 0.0 {
            return Err("Sample rate must be greater than 0 Hz.".to_owned());
        }
        if self.duration_secs <= 0.0 {
            return Err("Duration must be greater than 0 seconds.".to_owned());
        }

        let sample_count =
            ((self.sample_rate_hz * self.duration_secs).round() as usize).clamp(2, 20_000);
        let mut filters = self.build_filters()?;
        let filter_labels = self
            .filter_stages
            .iter()
            .enumerate()
            .map(|(index, stage)| format!("{}. {}", index + 1, stage.kind.label()))
            .collect::<Vec<_>>();
        let mut input_points = Vec::with_capacity(sample_count);
        let mut filter_outputs = filter_labels
            .into_iter()
            .map(|label| FilterSeries {
                label,
                points: Vec::with_capacity(sample_count),
            })
            .collect::<Vec<_>>();

        for sample_index in 0..sample_count {
            let time = sample_index as f64 / self.sample_rate_hz;
            let input = self
                .input_stages
                .iter()
                .map(|stage| stage.sample(time))
                .sum::<f64>();

            if sample_index == 0 {
                let mut setup_value = input;
                for filter in &mut filters {
                    filter.setup(setup_value);
                    setup_value = filter.get_prev_val();
                }
            }

            input_points.push([time, input]);
            let outputs = apply_filters(&mut filters, input);
            for (series, output) in filter_outputs.iter_mut().zip(outputs) {
                series.points.push([time, output]);
            }
        }

        Ok(PlotData {
            input_points,
            filter_outputs,
        })
    }

    fn build_filters(&self) -> Result<Vec<Box<dyn Filter>>, String> {
        self.filter_stages
            .iter()
            .enumerate()
            .map(|(index, stage)| stage.build(index, self.sample_rate_hz))
            .collect()
    }
}

fn number_row(ui: &mut egui::Ui, label: &str, value: &mut f64, speed: f64) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(DragValue::new(value).speed(speed));
    });
}

fn apply_filters(filters: &mut [Box<dyn Filter>], input: f64) -> Vec<f64> {
    let mut output = input;
    let mut outputs = Vec::with_capacity(filters.len());
    for filter in filters {
        output = filter.update(output);
        outputs.push(output);
    }
    outputs
}

struct PlotData {
    input_points: Vec<[f64; 2]>,
    filter_outputs: Vec<FilterSeries>,
}

struct FilterSeries {
    label: String,
    points: Vec<[f64; 2]>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputKind {
    Sine,
    Square,
    Triangle,
    Step,
}

impl InputKind {
    const ALL: [Self; 4] = [Self::Sine, Self::Square, Self::Triangle, Self::Step];

    fn label(self) -> &'static str {
        match self {
            Self::Sine => "Sine",
            Self::Square => "Square",
            Self::Triangle => "Triangle",
            Self::Step => "Step",
        }
    }
}

struct InputStage {
    kind: InputKind,
    amplitude: f64,
    frequency_hz: f64,
    offset: f64,
    step_at_secs: f64,
}

impl Default for InputStage {
    fn default() -> Self {
        Self {
            kind: InputKind::Sine,
            amplitude: 1.0,
            frequency_hz: 1.0,
            offset: 0.0,
            step_at_secs: 0.5,
        }
    }
}

impl InputStage {
    fn sample(&self, time: f64) -> f64 {
        match self.kind {
            InputKind::Sine => {
                self.offset + self.amplitude * (2.0 * PI * self.frequency_hz * time).sin()
            }
            InputKind::Square => {
                let phase = (2.0 * PI * self.frequency_hz * time).sin();
                self.offset + self.amplitude * if phase >= 0.0 { 1.0 } else { -1.0 }
            }
            InputKind::Triangle => {
                let phase = (2.0 * PI * self.frequency_hz * time).sin();
                self.offset + self.amplitude * (2.0 / PI) * phase.asin()
            }
            InputKind::Step => {
                if time >= self.step_at_secs {
                    self.offset + self.amplitude
                } else {
                    self.offset
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FilterKind {
    Bias,
    Gain,
    LowPass,
    HighPass,
    MovingAverage,
    ExpMovingAverage,
    Saturator,
    Biquad,
}

impl FilterKind {
    const ALL: [Self; 8] = [
        Self::Bias,
        Self::Gain,
        Self::LowPass,
        Self::HighPass,
        Self::MovingAverage,
        Self::ExpMovingAverage,
        Self::Saturator,
        Self::Biquad,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Bias => "Bias",
            Self::Gain => "Gain",
            Self::LowPass => "Low-pass",
            Self::HighPass => "High-pass",
            Self::MovingAverage => "Moving average",
            Self::ExpMovingAverage => "Exponential moving average",
            Self::Saturator => "Saturator",
            Self::Biquad => "Biquad",
        }
    }
}

fn filter_color(index: usize) -> Color32 {
    const COLORS: [Color32; 8] = [
        Color32::LIGHT_GREEN,
        Color32::LIGHT_RED,
        Color32::GOLD,
        Color32::KHAKI,
        Color32::LIGHT_YELLOW,
        Color32::LIGHT_GRAY,
        Color32::from_rgb(255, 160, 160),
        Color32::from_rgb(180, 160, 255),
    ];

    COLORS[index % COLORS.len()]
}

struct FilterStage {
    kind: FilterKind,
    primary: f64,
    secondary: f64,
    tertiary: f64,
    quaternary: f64,
    quinary: f64,
    senary: f64,
}

impl Default for FilterStage {
    fn default() -> Self {
        Self {
            kind: FilterKind::LowPass,
            primary: 2.0,
            secondary: 0.707,
            tertiary: 0.0,
            quaternary: 1.0,
            quinary: 0.0,
            senary: 0.0,
        }
    }
}

impl FilterStage {
    fn build(&self, index: usize, sample_rate_hz: f64) -> Result<Box<dyn Filter>, String> {
        let stage_name = format!("Filter {}", index + 1);

        match self.kind {
            FilterKind::Bias => Ok(Box::new(Bias::new(self.primary))),
            FilterKind::Gain => Ok(Box::new(Gain::new(self.primary))),
            FilterKind::LowPass => {
                validate_cutoff(&stage_name, sample_rate_hz, self.primary)?;
                validate_positive(&stage_name, "zeta", self.secondary)?;
                build_with_panic_capture(&stage_name, || {
                    Box::new(LowPass::new(sample_rate_hz, self.primary, self.secondary))
                })
            }
            FilterKind::HighPass => {
                validate_cutoff(&stage_name, sample_rate_hz, self.primary)?;
                validate_positive(&stage_name, "zeta", self.secondary)?;
                build_with_panic_capture(&stage_name, || {
                    Box::new(HighPass::new(sample_rate_hz, self.primary, self.secondary))
                })
            }
            FilterKind::MovingAverage => {
                let num_samples = f64_to_usize(self.primary).ok_or_else(|| {
                    format!("{stage_name}: sample count must be a positive integer.")
                })?;
                if num_samples == 0 {
                    return Err(format!("{stage_name}: sample count must be at least 1."));
                }
                build_with_panic_capture(&stage_name, || Box::new(MovingAverage::new(num_samples)))
            }
            FilterKind::ExpMovingAverage => {
                if !(0.0..=1.0).contains(&self.primary) {
                    return Err(format!("{stage_name}: ratio must be between 0.0 and 1.0."));
                }
                build_with_panic_capture(&stage_name, || {
                    Box::new(ExpMovingAverage::new(self.primary))
                })
            }
            FilterKind::Saturator => {
                if self.primary > self.secondary {
                    return Err(format!(
                        "{stage_name}: min must be less than or equal to max."
                    ));
                }
                Ok(Box::new(Saturator::new(self.primary, self.secondary)))
            }
            FilterKind::Biquad => {
                if self.quaternary == 0.0 {
                    return Err(format!("{stage_name}: a0 must not be 0."));
                }
                build_with_panic_capture(&stage_name, || {
                    Box::new(Biquad::new(
                        [self.primary, self.secondary, self.tertiary],
                        [self.quaternary, self.quinary, self.senary],
                    ))
                })
            }
        }
    }
}

fn validate_cutoff(stage_name: &str, sample_rate_hz: f64, cutoff_hz: f64) -> Result<(), String> {
    if cutoff_hz <= 0.0 {
        return Err(format!("{stage_name}: cutoff must be greater than 0 Hz."));
    }
    if cutoff_hz >= sample_rate_hz / 2.0 {
        return Err(format!(
            "{stage_name}: cutoff must be below the Nyquist limit ({:.3} Hz).",
            sample_rate_hz / 2.0
        ));
    }
    Ok(())
}

fn validate_positive(stage_name: &str, parameter_name: &str, value: f64) -> Result<(), String> {
    if value <= 0.0 {
        return Err(format!(
            "{stage_name}: {parameter_name} must be greater than 0."
        ));
    }
    Ok(())
}

fn f64_to_usize(value: f64) -> Option<usize> {
    if value.is_finite() && value >= 0.0 && value.fract() == 0.0 {
        Some(value as usize)
    } else {
        None
    }
}

fn build_with_panic_capture<F>(stage_name: &str, constructor: F) -> Result<Box<dyn Filter>, String>
where
    F: FnOnce() -> Box<dyn Filter> + std::panic::UnwindSafe,
{
    std::panic::catch_unwind(constructor)
        .map_err(|panic_payload| format!("{stage_name}: {}", panic_message(panic_payload)))
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(message) => *message,
        Err(payload) => match payload.downcast::<&'static str>() {
            Ok(message) => (*message).to_owned(),
            Err(_) => "filter construction panicked".to_owned(),
        },
    }
}
