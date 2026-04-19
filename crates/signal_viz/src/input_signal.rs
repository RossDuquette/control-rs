use std::f64::consts::PI;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputKind {
    Sine,
    Square,
    Triangle,
    Step,
}

impl InputKind {
    pub(crate) const ALL: [Self; 4] = [Self::Sine, Self::Square, Self::Triangle, Self::Step];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Sine => "Sine",
            Self::Square => "Square",
            Self::Triangle => "Triangle",
            Self::Step => "Step",
        }
    }
}

pub(crate) struct InputStage {
    pub(crate) kind: InputKind,
    pub(crate) amplitude: f64,
    pub(crate) frequency_hz: f64,
    pub(crate) offset: f64,
    pub(crate) step_at_secs: f64,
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
    pub(crate) fn sample(&self, time: f64) -> f64 {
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
