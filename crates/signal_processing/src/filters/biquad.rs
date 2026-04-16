use crate::filter::Filter;

pub fn calc_omega(fs: f64, fc: f64) -> f64 {
    if fs <= 0.0 {
        panic!("Sampling frequency must be a positive number");
    }
    if fc <= 0.0 {
        panic!("Corner frequency must be a positive number");
    }
    if fc > fs / 2.0 {
        panic!("Corner frequency is above the Nyquist frequency");
    }
    2.0 * std::f64::consts::PI * fc / fs
}

pub fn calc_alpha(omega: f64, zeta: f64) -> f64 {
    if zeta <= 0.0 {
        panic!("Damping ratio must be a positive number");
    }
    omega.sin() * zeta
}

pub struct Biquad {
    input_scale: f64,
    prev_input_scale: [f64; 2],
    prev_output_scale: [f64; 2],
    prev_input: [f64; 2],
    prev_output: [f64; 2],
}

impl Biquad {
    pub fn new(b: [f64; 3], a: [f64; 3]) -> Self {
        if a[0] == 0.0 {
            panic!("Invalid config -> divide by zero error");
        }
        Self {
            input_scale: b[0] / a[0],
            prev_input_scale: [b[1] / a[0], b[2] / a[0]],
            prev_output_scale: [a[1] / a[0], a[2] / a[0]],
            prev_input: [0.0, 0.0],
            prev_output: [0.0, 0.0],
        }
    }

    pub fn set_initial_conditions(&mut self, input: f64, output: f64) {
        for i in 0..2 {
            self.prev_input[i] = input;
            self.prev_output[i] = output;
        }
    }
}

impl Filter for Biquad {
    fn setup(&mut self, starting_val: f64) {
        for i in 0..2 {
            self.prev_output[i] = starting_val;
            self.prev_input[i] = starting_val;
        }
    }

    fn update(&mut self, input: f64) -> f64 {
        let output = self.input_scale * input
            + self.prev_input_scale[0] * self.prev_input[0]
            + self.prev_input_scale[1] * self.prev_input[1]
            - self.prev_output_scale[0] * self.prev_output[0]
            - self.prev_output_scale[1] * self.prev_output[1];
        self.prev_output[1] = self.prev_output[0];
        self.prev_output[0] = output;
        self.prev_input[1] = self.prev_input[0];
        self.prev_input[0] = input;
        output
    }

    fn get_prev_val(&self) -> f64 {
        self.prev_output[0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]
    fn invalid_coeffs() {
        let _filter = Biquad::new([1.0, 1.0, 1.0], [0.0, 1.0, 1.0]);
    }

    #[test]
    fn prev_outputs() {
        let mut filter = Biquad::new([1.0, 0.0, 0.0], [1.0, 2.0, 3.0]);
        assert_eq!(1.0, filter.update(1.0));
        assert_eq!(-2.0, filter.update(0.0));
        assert_eq!(1.0, filter.update(0.0));
        assert_eq!(4.0, filter.update(0.0));
        assert_eq!(-11.0, filter.update(0.0));
        assert_eq!(10.0, filter.update(0.0));
    }

    #[test]
    fn prev_inputs() {
        let mut filter = Biquad::new([1.0, -1.0, 2.0], [1.0, 0.0, 0.0]);
        assert_eq!(1.0, filter.update(1.0));
        assert_eq!(-1.0, filter.update(0.0));
        assert_eq!(2.0, filter.update(0.0));
        assert_eq!(0.0, filter.update(0.0));
    }
}
