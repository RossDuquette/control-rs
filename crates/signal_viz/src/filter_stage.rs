use std::any::Any;

use signal_processing::{
    Bias, Biquad, ExpMovingAverage, Filter, Gain, HighPass, LowPass, MovingAverage, Saturator,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum FilterKind {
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
    pub(crate) const ALL: [Self; 8] = [
        Self::Bias,
        Self::Gain,
        Self::LowPass,
        Self::HighPass,
        Self::MovingAverage,
        Self::ExpMovingAverage,
        Self::Saturator,
        Self::Biquad,
    ];

    pub(crate) fn label(self) -> &'static str {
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

pub(crate) struct FilterStage {
    pub(crate) kind: FilterKind,
    pub(crate) primary: f64,
    pub(crate) secondary: f64,
    pub(crate) tertiary: f64,
    pub(crate) quaternary: f64,
    pub(crate) quinary: f64,
    pub(crate) senary: f64,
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
    pub(crate) fn build(
        &self,
        index: usize,
        sample_rate_hz: f64,
    ) -> Result<Box<dyn Filter>, String> {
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
