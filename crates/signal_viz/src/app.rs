use eframe::App;
use egui::{CentralPanel, Color32, ComboBox, Context, DragValue, ScrollArea, SidePanel};
use egui_plot::{Legend, Line, Plot, PlotPoints};

use crate::filter_stage::{FilterKind, FilterStage};
use crate::input_signal::{InputKind, InputStage};
use crate::plot::generate_plot_data;

pub(crate) struct SignalVizApp {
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

        let plot_result = generate_plot_data(
            self.sample_rate_hz,
            self.duration_secs,
            &self.input_stages,
            &self.filter_stages,
        );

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

                        number_row(ui, "Amplitude", &mut stage.amplitude, 0.1);
                        number_row(ui, "Offset", &mut stage.offset, 0.1);

                        match stage.kind {
                            InputKind::Step => {
                                number_row(ui, "Step at (s)", &mut stage.step_at_secs, 0.1);
                            }
                            _ => {
                                number_row(ui, "Frequency (Hz)", &mut stage.frequency_hz, 0.1);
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
}

fn number_row(ui: &mut egui::Ui, label: &str, value: &mut f64, speed: f64) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(DragValue::new(value).speed(speed));
    });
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
