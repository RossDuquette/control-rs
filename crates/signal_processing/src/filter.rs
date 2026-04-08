pub trait Filter {
    fn setup(&mut self, starting_val: f64);
    fn update(&mut self, input: f64) -> f64;
    fn get_prev_val(&self) -> f64;
}
