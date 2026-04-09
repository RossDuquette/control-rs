use crate::filter::Filter;

pub struct Saturator {
    output: f64,
    min: f64,
    max: f64,
}

impl Saturator {
    pub fn new(min: f64, max: f64) -> Self {
        Self {
            output: 0.0,
            min,
            max,
        }
    }

    pub fn set_min(&mut self, min: f64) {
        self.min = min;
    }

    pub fn set_max(&mut self, max: f64) {
        self.max = max;
    }

    pub fn get_saturation_ratio(&self) -> f64 {
        if self.min == self.max {
            // Prevent divide by zero
            0.0
        } else {
            ((self.output - self.min) / (self.max - self.min)) * 2.0 - 1.0
        }
    }
}

impl Filter for Saturator {
    fn setup(&mut self, starting_val: f64) {
        self.output = starting_val;
    }

    fn update(&mut self, input: f64) -> f64 {
        self.output = match input {
            v if v > self.max => self.max,
            v if v < self.min => self.min,
            v => v,
        };
        self.output
    }

    fn get_prev_val(&self) -> f64 {
        self.output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inside() {
        let mut filter = Saturator::new(0.0, 10.0);
        assert_eq!(3.0, filter.update(3.0));
        assert_eq!(3.0, filter.get_prev_val());
        assert_eq!(-0.4, filter.get_saturation_ratio());

        assert_eq!(5.0, filter.update(5.0));
        assert_eq!(5.0, filter.get_prev_val());
        assert_eq!(0.0, filter.get_saturation_ratio());

        assert_eq!(10.0, filter.update(10.0));
        assert_eq!(10.0, filter.get_prev_val());
        assert_eq!(1.0, filter.get_saturation_ratio());

        assert_eq!(0.0, filter.update(0.0));
        assert_eq!(0.0, filter.get_prev_val());
        assert_eq!(-1.0, filter.get_saturation_ratio());
    }

    #[test]
    fn under() {
        let mut filter = Saturator::new(-1.0, 1.0);
        assert_eq!(-1.0, filter.update(-1.5));
        assert_eq!(-1.0, filter.get_prev_val());
        assert_eq!(-1.0, filter.get_saturation_ratio());
    }

    #[test]
    fn over() {
        let mut filter = Saturator::new(-1.0, 1.0);
        assert_eq!(1.0, filter.update(3.0));
        assert_eq!(1.0, filter.get_prev_val());
        assert_eq!(1.0, filter.get_saturation_ratio());
    }
}
