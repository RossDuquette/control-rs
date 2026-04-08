use crate::filter::Filter;

pub struct Gain {
    output: f64,
    scale: f64,
}

impl Gain {
    pub fn new(scale: f64) -> Self {
        Self { output: 0.0, scale }
    }
}

impl Filter for Gain {
    fn setup(&mut self, starting_val: f64) {
        self.output = starting_val;
    }

    fn update(&mut self, input: f64) -> f64 {
        self.output = input * self.scale;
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
    fn update() {
        let mut filter = Gain::new(2.0);
        assert_eq!(6.0, filter.update(3.0));
        assert_eq!(6.0, filter.get_prev_val());
    }
}
