use signal_processing::{Filter, Gain, Saturator};

pub struct Pid {
    kp: Gain,
    ki: Gain,
    kd: Gain,
    fs: f64,
    error_sat: Saturator,
    integral: f64,
    integral_sat: Saturator,
    prev_error: f64,
    derivative_sat: Saturator,
}

impl Pid {
    pub fn new(p: f64, i: f64, d: f64, fs: f64) -> Self {
        if fs <= 0.0 {
            panic!("Sampling frequency must be a positive number");
        }
        Self {
            kp: Gain::new(p),
            ki: Gain::new(i),
            kd: Gain::new(d),
            fs,
            error_sat: Saturator::new(f64::MIN, f64::MAX),
            integral: 0.0,
            integral_sat: Saturator::new(f64::MIN, f64::MAX),
            prev_error: 0.0,
            derivative_sat: Saturator::new(f64::MIN, f64::MAX),
        }
    }

    pub fn config_error_saturator(&mut self, min: f64, max: f64) {
        self.error_sat.set_min(min);
        self.error_sat.set_max(max);
    }

    pub fn config_integral_saturator(&mut self, min: f64, max: f64) {
        self.integral_sat.set_min(min);
        self.integral_sat.set_max(max);
    }

    pub fn config_derivative_saturator(&mut self, min: f64, max: f64) {
        self.derivative_sat.set_min(min);
        self.derivative_sat.set_max(max);
    }

    pub fn update(&mut self, target: f64, measure: f64) -> f64 {
        let error = self.error_sat.update(target - measure);

        // Integrate
        let delta_int = (error + self.prev_error) / (2.0 * self.fs);
        self.integral = self.integral_sat.update(self.integral + delta_int);

        // Differentiate
        let raw_derivative = (error - self.prev_error) * self.fs;
        let derivative = self.derivative_sat.update(raw_derivative);

        self.prev_error = error;
        self.kp.update(error) + self.ki.update(self.integral) + self.kd.update(derivative)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FS: f64 = 10.0;

    #[test]
    fn p_only() {
        let mut controller = Pid::new(2.0, 0.0, 0.0, FS);
        assert_eq!(-6.0, controller.update(0.0, 3.0));
        assert_eq!(7.0, controller.update(0.0, -3.5));
        assert_eq!(-100.0, controller.update(0.0, 50.0));

        // Test saturators
        controller.config_error_saturator(-10.0, 10.0);
        assert_eq!(-20.0, controller.update(0.0, 50.0));
    }

    #[test]
    fn i_only() {
        let mut controller = Pid::new(0.0, 1.0, 0.0, FS);
        controller.config_integral_saturator(-10.0, 10.0);
        assert_eq!(1.0, controller.update(0.0, -20.0));
        assert_eq!(3.0, controller.update(0.0, -20.0));
        assert_eq!(5.0, controller.update(0.0, -20.0));
        assert_eq!(7.0, controller.update(0.0, -20.0));
        assert_eq!(9.0, controller.update(0.0, -20.0));
        // Test saturators
        assert_eq!(10.0, controller.update(0.0, -20.0));
        assert_eq!(10.0, controller.update(0.0, -20.0));
        assert_eq!(10.0, controller.update(0.0, 20.0));
        assert_eq!(8.0, controller.update(0.0, 20.0));
    }

    #[test]
    fn d_only() {
        let mut controller = Pid::new(0.0, 0.0, 1.0, FS);
        controller.config_derivative_saturator(-10.0, 10.0);
        assert_eq!(1.0, controller.update(0.0, -0.1));
        assert_eq!(1.0, controller.update(0.0, -0.2));
        assert_eq!(0.0, controller.update(0.0, -0.2));
        // Test saturators
        assert_eq!(-10.0, controller.update(0.0, 1.0));
        assert_eq!(10.0, controller.update(0.0, -1.0));
    }
}
