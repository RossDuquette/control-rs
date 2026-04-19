# controllers

`controllers` contains control algorithms built on top of the
`signal_processing` crate.

## What it contains

The crate currently exports:

- `Pid`

### PID controller

`Pid` is a discrete controller with proportional, integral, and derivative
terms. Internally it uses `Gain` and `Saturator` filters from
`signal_processing`.

## Example

```rust
use controllers::Pid;

let mut pid = Pid::new(2.0, 0.5, 0.1, 100.0);

pid.config_error_saturator(-10.0, 10.0);
pid.config_integral_saturator(-5.0, 5.0);
pid.config_derivative_saturator(-20.0, 20.0);

let target = 1.0;
let measurement = 0.8;
let control_effort = pid.update(target, measurement);
```

## API summary

- `Pid::new(p, i, d, fs)`: creates a controller with the given gains and sample
  frequency
- `config_error_saturator(min, max)`: clamps the error term
- `config_integral_saturator(min, max)`: clamps the accumulated integral term
- `config_derivative_saturator(min, max)`: clamps the derivative term
- `update(target, measure)`: computes the next controller output

## When to use this crate

Use `controllers` when you want a reusable PID implementation without wiring
the proportional, integral, derivative, and anti-windup style saturation logic
yourself.
