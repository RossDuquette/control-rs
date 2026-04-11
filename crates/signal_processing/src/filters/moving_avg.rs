use crate::filter::Filter;

pub struct Exponential {
    output: f64,
    ratio: f64,
}

impl Exponential {
    pub fn new(ratio: f64) -> Self {
        if !(0.0..=1.0).contains(&ratio) {
            panic!("Exponential ratio must be between 0.0 and 1.0");
        }
        Self { output: 0.0, ratio }
    }
}

impl Filter for Exponential {
    fn setup(&mut self, starting_val: f64) {
        self.output = starting_val;
    }

    fn update(&mut self, input: f64) -> f64 {
        self.output = (input * self.ratio) + (self.output * (1.0 - self.ratio));
        self.output
    }

    fn get_prev_val(&self) -> f64 {
        self.output
    }
}

pub struct Simple {
    output: f64,
    prev_inputs: Vec<f64>,
    next_index: usize,
}

impl Simple {
    pub fn new(num_samples: usize) -> Self {
        if num_samples == 0 {
            panic!("Must have a window of at least 1");
        }
        Self {
            output: 0.0,
            prev_inputs: vec![0.0; num_samples],
            next_index: 0,
        }
    }

    fn get_num_samples(&self) -> usize {
        self.prev_inputs.len()
    }
}

impl Filter for Simple {
    fn setup(&mut self, starting_val: f64) {
        self.output = starting_val;
        for prev_input in &mut self.prev_inputs {
            *prev_input = starting_val;
        }
        self.next_index = 0;
    }

    fn update(&mut self, input: f64) -> f64 {
        self.output -= self.prev_inputs[self.next_index] / (self.get_num_samples() as f64);
        self.output += input / (self.get_num_samples() as f64);
        self.prev_inputs[self.next_index] = input;
        self.next_index += 1;
        if self.next_index >= self.prev_inputs.len() {
            self.next_index = 0;
        }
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
    #[should_panic]
    fn exponential_invalid_ratio() {
        let _filter = Exponential::new(10.0);
    }

    #[test]
    fn exponential_10_90() {
        let mut filter = Exponential::new(0.1);
        assert_eq!(10.0, filter.update(100.0));
        assert_eq!(19.0, filter.update(100.0));
        assert_eq!(27.1, filter.update(100.0));
    }

    #[test]
    fn exponential_50_50() {
        let mut filter = Exponential::new(0.5);
        assert_eq!(50.0, filter.update(100.0));
        assert_eq!(75.0, filter.update(100.0));
        assert_eq!(87.5, filter.update(100.0));
    }

    #[test]
    fn simple() {
        let mut filter = Simple::new(10);
        assert_eq!(10.0, filter.update(100.0));
        assert_eq!(20.0, filter.update(100.0));
        assert_eq!(30.0, filter.update(100.0));
        assert_eq!(40.0, filter.update(100.0));
        assert_eq!(50.0, filter.update(100.0));
        assert_eq!(60.0, filter.update(100.0));
        assert_eq!(70.0, filter.update(100.0));
        assert_eq!(80.0, filter.update(100.0));
        assert_eq!(90.0, filter.update(100.0));
        assert_eq!(100.0, filter.update(100.0));
        assert_eq!(100.0, filter.update(100.0));
    }
}
