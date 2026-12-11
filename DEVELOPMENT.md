# Development guide

## Current baseline

- The workspace is bootstrapped on the stable toolchain and tracks manifest compatibility with Rust 1.95 (2026-12 ecosystem metadata). The host toolchain used in this environment is Rust 1.100.1 on aarch64 Linux.
- Local host: 6 logical CPUs, approximately 5.8 GiB RAM, Wayland/X11 session, Vulkan loader and GTK4 present. There is no passwordless sudo, so system package installation is not available unattended.
- Dependency versions are declared in the workspace manifest and must be resolved into the committed `Cargo.lock`. Published manifest compatibility is not equivalent to successful build or runtime support.

## Local quality loop

Run targeted checks during development and the full commands before integration:

```sh
cargo fmt --all -- --check
cargo test -p physica-core -p physica-integrators -p physica-classical
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p physica-ui
```

If a target is absent or a native system dependency cannot be installed, record the exact command and error, distinguish that limitation from a code failure, and use other independent/headless checks. Never report a check that did not run.

## Build-resource policy

Use one Cargo compilation at a time and `-j 2` by default. Share one `CARGO_TARGET_DIR` only when builds are serialized. Keep renderer/platform features explicit and avoid compiling alternate feature matrices on this 5.8-GiB machine until needed.

## Dependency policy

The root workspace owns dependencies and lockfile. UI-related versions must remain aligned: eframe/egui/egui-wgpu 0.38 and egui_plot 0.39; eframe's egui-wgpu dependency expects WGPU 30.x. Prefer eframe's WGPU re-export instead of declaring a second direct `wgpu` dependency. Keep physics crates independent of the renderer. Update the lockfile through the integration owner only.

## Running the desktop UI

`cargo run -p physica-ui` uses the active display. Test model/runtime behavior headlessly first. If graphical execution is unavailable, record it and do not claim visual acceptance.
