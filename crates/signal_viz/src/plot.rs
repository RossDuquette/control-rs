use signal_processing::Filter;

use crate::filter_stage::FilterStage;
use crate::input_signal::InputStage;

pub(crate) struct PlotData {
    pub(crate) input_points: Vec<[f64; 2]>,
    pub(crate) filter_outputs: Vec<FilterSeries>,
}

pub(crate) struct FilterSeries {
    pub(crate) label: String,
    pub(crate) points: Vec<[f64; 2]>,
}

pub(crate) fn generate_plot_data(
    sample_rate_hz: f64,
    duration_secs: f64,
    input_stages: &[InputStage],
    filter_stages: &[FilterStage],
) -> Result<PlotData, String> {
    if sample_rate_hz <= 0.0 {
        return Err("Sample rate must be greater than 0 Hz.".to_owned());
    }
    if duration_secs <= 0.0 {
        return Err("Duration must be greater than 0 seconds.".to_owned());
    }

    let sample_count = ((sample_rate_hz * duration_secs).round() as usize).clamp(2, 20_000);
    let mut filters = build_filters(filter_stages, sample_rate_hz)?;
    let filter_labels = filter_stages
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
        let time = sample_index as f64 / sample_rate_hz;
        let input = input_stages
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

fn build_filters(
    filter_stages: &[FilterStage],
    sample_rate_hz: f64,
) -> Result<Vec<Box<dyn Filter>>, String> {
    filter_stages
        .iter()
        .enumerate()
        .map(|(index, stage)| stage.build(index, sample_rate_hz))
        .collect()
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
