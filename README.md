# control-rs

`control-rs` is a small Rust workspace for control and signal-processing
experiments. It currently includes:

- `signal_processing`: reusable filters built around a shared `Filter` trait.
- `controllers`: a controller crate built on top of `signal_processing`,
  implementing controllers such as PID.
- `signal_viz`: an `egui` desktop application for building signals, chaining
  filters, and plotting the results.

## Workspace layout

- [crates/signal_processing/README.md](crates/signal_processing/README.md)
- [crates/controllers/README.md](crates/controllers/README.md)
- [crates/signal_viz/README.md](crates/signal_viz/README.md)

## Build and test

This repository uses the [`docker_run`](docker_run) wrapper so Cargo and Make
targets run inside the project container.

- `make build` builds the workspace in release mode
- `make test` runs library, binary, and integration tests
- `make format` runs `cargo fmt`
- `make lint` runs `cargo clippy`

The first invocation will build the Docker image if it does not already exist.

## Running the GUI

If you want to run a built binary on the host, make sure it was built against a
glibc version compatible with that host. A binary built inside a newer container
may fail to start on an older Linux system. If `cargo` and the necessary tools
are installed locally, the GUI can be built natively using the command:
`make -f target.mk build`.

## Crate usage

Use `signal_processing` when you need composable filters such as gain, bias,
moving averages, saturators, and low/high-pass filters.

Use `controllers` when you need a discrete PID controller and want the internal
terms to reuse the same filtering primitives as the rest of the workspace.

Use `signal_viz` when you want to interactively compose input signals, feed them
through a filter chain, and inspect input/output plots without writing a custom
test harness.
