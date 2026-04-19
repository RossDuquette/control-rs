# signal_processing

`signal_processing` provides a small set of reusable signal-processing filters
with a common `Filter` trait.

## What it contains

The crate currently exports:

- `Filter`
- `Bias`
- `Gain`
- `Saturator`
- `MovingAverage`
- `ExpMovingAverage`
- `Biquad`
- `LowPass`
- `HighPass`

## Core trait

All filters implement the same interface:

```rust
pub trait Filter {
    fn setup(&mut self, starting_val: f64);
    fn update(&mut self, input: f64) -> f64;
    fn get_prev_val(&self) -> f64;
}
```

`setup` seeds internal state before the first update, `update` processes the
next sample, and `get_prev_val` returns the most recent output.

## Basic example

```rust
use signal_processing::{Filter, Gain};

let mut gain = Gain::new(2.0);
gain.setup(0.0);
assert_eq!(gain.update(3.0), 6.0);
```

## Chaining filters

Filters are intended to be composed in sequence:

```rust
use signal_processing::{Bias, Filter, Gain, Saturator};

let mut chain: Vec<Box<dyn Filter>> = vec![
    Box::new(Bias::new(1.0)),
    Box::new(Gain::new(2.0)),
    Box::new(Saturator::new(-10.0, 10.0)),
];

let mut output = 3.0;
for filter in &mut chain {
    output = filter.update(output);
}
```

## Filter overview

- `Bias`: adds a constant offset
- `Gain`: multiplies the signal by a scalar
- `Saturator`: clamps the signal to a minimum and maximum
- `MovingAverage`: simple moving average with a fixed sample window
- `ExpMovingAverage`: exponential moving average with a ratio from `0.0..=1.0`
- `Biquad`: generic second-order IIR filter from raw coefficients
- `LowPass`: biquad-based low-pass filter
- `HighPass`: biquad-based high-pass filter

## Notes

- Several constructors validate their inputs and will panic on invalid
  parameters.
- For user-driven configuration, validate filter settings before constructing
  them. The `signal_viz` crate does this in its UI layer.
