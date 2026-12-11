# Technology stack and evidence

## Evidence status

Published registry metadata and official documentation were reviewed on 2026-12-11. This verifies declared versions/features/manifest constraints only; the workspace lockfile, compilation, platform runtime, and release artifacts are separately tested and must not be inferred from metadata.

The recovered workspace has now passed Linux aarch64 native compilation and a Wayland window launch on Rust 1.100.1. `cargo tree -i wgpu --locked --offline` resolves one WGPU 30.0.2 through egui-wgpu/eframe 0.38.0. Workspace tests and clippy have passed at integration `cbe6886`. The declared Rust 1.95 floor, X11 launch, WASM, Windows and macOS still require their own checks. Native rfd dialogs initially blocked the UI event loop; the file workflow is being moved to background execution.

## Current workspace selection

| Role | Selection | Rationale / evidence |
|---|---|---|
| Rust toolchain | stable; workspace minimum 1.95 pending dependency check | Stable toolchain installed in this environment is Rust 1.100.1. Current eframe 0.38, egui_plot 0.39 and egui-wgpu 0.38 declare Rust 1.95. Source: [stable releases](https://doc.rust-lang.org/stable/releases.html), [eframe metadata](https://crates.io/api/v1/crates/eframe/0.38.0), [egui_plot metadata](https://crates.io/api/v1/crates/egui_plot/0.39.0). |
| Native GUI | eframe + egui 0.38, WGPU renderer | Same egui major/minor API family; WGPU UI renderer is supported on native and web. eframe also reexports egui/WGPU. [eframe 0.38](https://crates.io/api/v1/crates/eframe/0.38.0), [source reexports](https://raw.githubusercontent.com/emilk/egui/0.38.0/crates/eframe/src/lib.rs). |
| Plot widget | egui_plot 0.39 | Manifest requires egui ^0.38; this is the matching plot line. Its crate page currently says it is looking for a maintainer, so wrap its usage behind Physica plotting types and keep migration possible. [metadata](https://crates.io/api/v1/crates/egui_plot/0.39.0/dependencies). |
| Graphics API | eframe's WGPU 30.x dependency/re-export | egui-wgpu 0.38 requires wgpu ^30.0; newest wgpu 31.x is not compatible with this UI renderer. Avoid a duplicate direct wgpu dependency; use `eframe::wgpu` only if custom GPU integration is needed. [egui-wgpu manifest](https://crates.io/api/v1/crates/egui-wgpu/0.38.0/dependencies), [wgpu 30 metadata](https://crates.io/api/v1/crates/wgpu/30.0.2). |
| Math | Small explicit f64 core; defer nalgebra from P0 | The first vertical slice is 1D and does not need a matrix dependency. Consider nalgebra 0.35 for later 2D/3D model math, but do not expose its types as an unreviewed public file format. Rapier 0.36 independently requires nalgebra ^0.35. [nalgebra metadata](https://crates.io/api/v1/crates/nalgebra/0.35.0), [Rapier metadata](https://crates.io/api/v1/crates/rapier3d-f64/0.36.1/dependencies). |
| Units | Physica-owned seven-base-dimension exponent and canonical-unit DTO in core | Explicit dimension and SI unit metadata are serialized with each parameter; uom 0.38 is a future option if broad compile-time quantity arithmetic becomes valuable. [uom](https://crates.io/api/v1/crates/uom). |
| Contact physics | Rapier 0.36.1, only in an optional classical contact adapter | Explicit separate 2D/3D and f32/f64 packages; contact/rigid-body engine rather than universal ODE/PDE method. [Rapier guide](https://rapier.rs/docs/user_guides/rust/getting_started/), [Determinism](https://rapier.rs/docs/user_guides/rust/determinism). Do not put all four variants in the first binary. |
| FFT | rustfft 6.4.1 | Pure Rust; FFT transforms, not analysis policy/units/windowing. [manifest](https://crates.io/api/v1/crates/rustfft/6.4.1). |
| Persistence | serde 1 + serde_json 1, typed versioned DTO | Human-readable portable v1. Bound input sizes, preserve JSON parser recursion limits, validate DTOs. Archive/HDF5 only after real data-size evidence. |
| Native file dialog | rfd 0.18, target-specific adapter | Native and async browser paths differ; keep behind platform interface. Linux portal requirements must be tested. [rfd](https://crates.io/api/v1/crates/rfd/0.18.0). |
| Error handling | thiserror 2 | Typed library/application errors; avoid panic paths for user-controlled inputs. |
| Channels/logging | crossbeam-channel bounded channels; tracing | Worker commands need explicit backpressure; UI snapshots coalesce independently. Native Rust threads now; browser worker adapter later. |

## Compatibility findings

- eframe/egui/egui-wgpu 0.38.0 manifest requirements agree on egui 0.38.0. egui_plot 0.39.0 depends on egui ^0.38.0. This was checked through published crates.io dependency JSON, not `cargo tree`.
- eframe pulls `wgpu ^30.0` on its WGPU path; do not manually pin `wgpu = 31`. Direct API needs should use the renderer re-export or the exact same compatible 30.x family after a Cargo resolution check.
- Rapier 0.36.1 requires nalgebra ^0.35; f64 packages are distinct crates. Cross-platform deterministic mode has explicit conditions, including enabled feature and deterministic caller math/order.
- eframe defaults include WGPU, X11, Wayland and accessibility support. Keep default native rendering initially; gate browser-target-specific dependencies and validate actual feature trees.
- Edition 2024 and the displayed crate MSRVs permit a 1.95 floor for these UI libraries; the full lockfile could require more. Re-run resolution on every dependency update.

## Platform constraints

- **macOS ARM64:** Rust target is Tier 1; native Metal/runtime testing and Apple code signing/notarization require actual macOS and Apple developer credentials. Linux cannot validate this.
- **Windows:** WGPU exposes D3D12 and Vulkan. Windows build needs MSVC toolchain and native runtime testing. Authenticode signing needs release credentials and must be release-only.
- **Linux:** WGPU Vulkan/GLES; eframe supports X11/Wayland feature paths. Native dependencies and display-server behavior need target runner checks. Current environment has both displays and Vulkan runtime packages but no sudo to repair packages.
- **Browser/WASM:** `wasm32-unknown-unknown` has no working `std::fs`, and `std::thread::spawn` panics. Shared memory requires cross-origin isolation headers; worker setup has tooling constraints. Browser file storage and file pickers are capability adapters. WASM is not a native parity claim. Sources: [Rust target support](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html), [wasm-bindgen threading caveats](https://wasm-bindgen.github.io/wasm-bindgen/examples/raytrace.html), [MDN SharedArrayBuffer](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/SharedArrayBuffer).

## Delegation boundary

Delegate linear algebra, matrix decompositions, FFT kernel, collision broad/narrow phase, windowing, native event loop, GPU API safety, serde encoding and OS dialog mechanics to libraries. Implement Physica-specific equations, dimensional validation, integration policy, model/observation contracts, project schema/migrations, user-visible provenance, educational explanations and scientific verification in this repository.

## Required build spikes

1. `cargo tree -d` and `cargo tree -i wgpu` after lockfile resolution; ensure one eframe-compatible WGPU family on UI path.
2. `cargo check --workspace -j 2` on Linux ARM, build and launch UI under X11 and Wayland.
3. Build/test core on `wasm32-unknown-unknown` as a nonblocking portability check; do not require threaded WASM.
4. Native macOS ARM and Windows CI; manifests alone are not target build evidence.
5. Check runtime `rfd` portal behavior on a clean Linux desktop.
