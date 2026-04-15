use crate::filter::Filter;
use crate::filters::biquad::{Biquad, calc_alpha, calc_omega};

pub struct HighPass {
    biquad: Biquad,
}

impl HighPass {
    pub fn new(fs: f64, fc: f64, zeta: f64) -> Self {
        let omega = calc_omega(fs, fc);
        let alpha = calc_alpha(omega, zeta);
        Self {
            biquad: Biquad::new(
                [
                    (1.0 + omega.cos()) / 2.0,
                    -1.0 - omega.cos(),
                    (1.0 + omega.cos()) / 2.0,
                ],
                [1.0 + alpha, -2.0 * omega.cos(), 1.0 - alpha],
            ),
        }
    }
}

impl Filter for HighPass {
    fn setup(&mut self, starting_val: f64) {
        self.biquad.setup(starting_val);
    }

    fn update(&mut self, input: f64) -> f64 {
        self.biquad.update(input)
    }

    fn get_prev_val(&self) -> f64 {
        self.biquad.get_prev_val()
    }
}
