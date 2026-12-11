# Independent runtime/platform/code-review notes

## Proposed runtime contract

- One worker owns mutable state. Bounded typed command queue; explicit `Busy` on overflow; independent priority shutdown signal.
- UI state is an immutable revisioned snapshot with latest-value coalescing; it is not the reliable path for errors, command results or scientific samples.
- Scientific observation delivery is bounded but non-droppable: backpressure or explicit capacity failure, never silent loss. Plot-only preview may be downsampled/coalesced, with that policy stated.
- UI/renderer cadence is not solver cadence. Fixed time uses integer tick-derived timestamps. Adaptive methods document inner steps and sampling/interpolation.
- Reproducibility records initial state, parameters, model/solver versions, dt/tolerances, seed/RNG and command/update order. A seed alone does not promise portable identical results.

## Project, checkpoint and authoring history

- `.physica` v1 recommendation: plain UTF-8 JSON, `format`/schema version and stable IDs; no zip/archive until external assets or large arrays require them.
- Validate size, parser depth, finite values, reference IDs, parameter domains and enumerated variants. Do not enable unbounded JSON recursion for user files.
- Preserve future-version documents; migrate via explicit version steps; test golden fixtures and fault injection.
- Save a sibling temporary and replace only after successful write. Filesystem replace/crash behavior must be verified per OS.
- Project authoring state, exact runtime checkpoint (integrator internals/events/RNG), and undo history are different schemas and guarantees.

## Platform/CI

- Native desktop thread/OS I/O differs from browser `wasm32-unknown-unknown`. Use a worker/message adapter and async browser file API if web later becomes a shipping target. Shared WebAssembly threads need SharedArrayBuffer and cross-origin isolation/COOP/COEP, which can constrain third-party resources and hosting.
- WGPU adapter, formats and performance vary. Physics must continue headlessly/CPU-first. Custom GPU compute needs numerical parity and measured advantage before adoption.
- Root workspace shares Cargo.lock and target output. One owner controls root manifests, lockfile and CI; branches/worktrees are path-owned and integrated serially.
- 6 CPU/5.8 GiB host recommendation: max 2–3 concurrent code agents; exactly one Cargo build at a time with `-j 2`; separate research/review agents are okay without builds.

## Complexity challenge

Do not default to ECS; use explicit typed entities for initial fixed mechanics. Do not add native dynamic plugin ABI, GPU compute first, universal 3D editor, database, or zipped project format before real need. Start with complete vertical scenario and headless logic. `egui_plot` is maintainer-seeking; wrap plot data behind Physica types.

## Sources

[Rust WASM target support](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html); [wasm-bindgen threading caveats](https://wasm-bindgen.github.io/wasm-bindgen/examples/raytrace.html); [MDN SharedArrayBuffer](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/SharedArrayBuffer); [Rust fs::rename](https://doc.rust-lang.org/std/fs/fn.rename.html); [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html); [Rapier determinism](https://rapier.rs/docs/user_guides/rust/determinism); [Apple notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution).
