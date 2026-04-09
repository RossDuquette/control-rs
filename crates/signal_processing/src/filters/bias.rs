use crate::filter::Filter;

pub struct Bias {
    prev_val: f64,
    offset: f64,
}

impl Bias {
    pub fn new(offset: f64) -> Self {
        Self {
            prev_val: 0.0,
            offset,
        }
    }
}

impl Filter for Bias {
    fn setup(&mut self, starting_val: f64) {
        self.prev_val = starting_val;
    }

    fn update(&mut self, input: f64) -> f64 {
        self.prev_val = input + self.offset;
        self.prev_val
    }

    fn get_prev_val(&self) -> f64 {
        self.prev_val
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update() {
        let mut filter = Bias::new(2.0);
        assert_eq!(5.0, filter.update(3.0));
        assert_eq!(5.0, filter.get_prev_val());
    }
}
