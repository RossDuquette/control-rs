mod app;
mod filter_stage;
mod input_signal;
mod plot;

use app::SignalVizApp;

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
