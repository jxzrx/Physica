# Physica

Physica is an interactive environment for scientifically grounded physical simulations. The current native workbench runs a nonlinear pendulum with editable SI parameters, worker controls, a pan/zoom view, separate angle/energy plots, JSON projects and CSV scientific output. Verification and further experiments are in progress.

## Goals

- Physics and numerical methods run without a GUI or GPU.
- A simulation worker owns mutable run state; the UI sends commands and displays immutable snapshots.
- Models expose explicit parameter, state, observable, unit, and numerical-method metadata.
- Results record the model and solver configuration and are labelled as simulated data.
- Scientific claims are supported by independent verification, analytical references, and documented error budgets.

## Development

Install the stable Rust toolchain listed by `rust-version` in the root `Cargo.toml`. Then run:

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p physica-ui
```

On Linux, the native UI uses eframe/winit; Wayland and X11 development packages and a usable graphics driver are required. Headless tests do not require a display or GPU.

## Project status

See [`DEVELOPMENT.md`](DEVELOPMENT.md), [`NIGHTLY_REPORT.md`](NIGHTLY_REPORT.md), and [`.planning/STATE.md`](.planning/STATE.md). No release, platform, or visual test is claimed until it has actually run.

See the [workbench guide](docs/USER_GUIDE.md) for controls, project semantics and
the difference between graph previews and complete scientific recordings.
