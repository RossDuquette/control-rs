# signal_viz

`signal_viz` is a desktop GUI for interactively exploring the
`signal_processing` crate.

It lets you build an input signal from multiple stages, run that signal through
a chain of filters, and inspect the resulting waveforms on a single overlay
plot.

## What the GUI is for

Use `signal_viz` when you want to:

- prototype signal-processing chains without writing code
- compare raw input and filtered output visually
- tune filter parameters interactively
- combine multiple waveform sources into one test signal

## Input chain

The input side supports multiple stages, each of which can be reordered,
removed, or added to the chain. Each stage contributes one component to the
final input signal.

Available input stages:

- `Sine`
- `Square`
- `Triangle`
- `Step`

Per-stage controls include:

- amplitude
- offset
- frequency for periodic waves
- step time for step inputs

The current implementation sums all configured input stages to produce the final
input waveform.

## Filter chain

The output side supports chaining filters from `signal_processing` in sequence.
The output of one filter becomes the input to the next.

Available filter stages:

- `Bias`
- `Gain`
- `LowPass`
- `HighPass`
- `MovingAverage`
- `ExpMovingAverage`
- `Saturator`
- `Biquad`

The GUI validates user-entered parameters before constructing filters so common
invalid settings are reported in the UI instead of crashing the app.

## Plot

The app renders one overlay plot that includes:

- the raw input signal
- one line for each filter stage output in the chain

Sampling rate and signal duration are configurable from the side panel.

## Runtime note

If you build the binary inside Docker and then run the produced executable on
the host, the host system must provide a compatible glibc version. If not, run
the app in a matching environment or rebuild it against an older libc target.
