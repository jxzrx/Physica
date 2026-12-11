# Current project state

**Updated:** 2026-12-11. **Phase:** Wave 2 integration and independent verification. **Git:** `integrate/session-recovery`, based on `d3df57c`; prior uncommitted work preserved. **Build:** Rust 1.100.1; full workspace has compiled and 34 tests passed before the latest CSV/UI integration; final checks pending.

## Environment

- Linux aarch64, 6 CPUs, 5.8 GiB RAM, about 45 GiB free at session start; Wayland + X11. Vulkan and GTK4 pkg-config entries exist.
- No passwordless sudo; do not expect to install host packages through pacman in an unattended run.
- `/home/convulsive/Documents/Default Project` started empty, with no pre-existing user source to preserve.

## Verified research

- Published egui manifests: eframe 0.38 requires egui 0.38; egui_plot 0.39 requires egui 0.38; egui-wgpu 0.38 expects WGPU 30.x. Cargo resolved the workspace lockfile, but the UI package still needs an actual build.
- Rapier 0.36.1 has distinct dimension/precision crates and uses nalgebra 0.35; only rigid body/contact role in product.
- Independent scientists recommend separate capabilities for ODE/PDE/contact/stochastic, scoped reproducibility and analytical/convergence tests.
- Independent architecture review recommends one owner worker, bounded channels, no UI blocking, separate checkpoint/project/undo, JSON v1 and optional GPU/WASM.

## Current implementation

- `physica-core`: typed parameter/model metadata, each parameter carries SI value + canonical unit + seven-base-dimension exponents, ODE/observable/provenance contracts and finite/domain validation.
- `physica-integrators`: fixed-step RK4, typed diagnostics, exponential analytic refinement test.
- `physica-classical`: nonlinear simple pendulum with energy observables and AGM finite-amplitude period reference.
- `physica-runtime`: transactional configuration and observations, shared immutable state/samples, bounded queues, request/completion IDs, reset generations, 64 MiB retained-output budget and a full-recording request separate from previews.
- `physica-analysis`: common observation extraction, linear least-squares and RustFFT amplitude spectrum tests.
- `physica-project`: strict versioned JSON DTO, 8 MiB input cap, model validation, sibling-temp save, round-trip/unknown-field tests.
- `physica-ui`: native workbench with parameter/timestep editing, worker controls, pan/zoom/grid/trajectory, separate angle/energy plots, model notes and JSON open/save. CSV export and responsive layout are being integrated.

## Current contracts / ownership

See `docs/ARCHITECTURE.md`, `docs/PHYSICS_CONVENTIONS.md`, `docs/NUMERICAL_METHODS.md`, `.planning/tasks.json`. Root workspace/lockfile/API contract integration owner: Agent 00. Model: Agent 03. Integrators/core: Agent 02. Runtime: Agent 05. Project schema: Agent 10. UI: Agent 07/06 only through data contract. Physics review: Agent 12 independent from model author.

## Immediate next steps

1. Integrate `task/ui-file-workflow`: real Wayland testing found synchronous native dialogs block the UI event loop. A background file workflow and draft/ack fix are in progress in `/tmp/opencode/physica-ui-file-workflow`.
2. Integrate independent repeat review, close remaining findings and update gate statuses.
3. Integrate prepared native CI workflows (execution on other platforms remains untested).
4. After the vertical-slice gate, add independently tested oscillator/cooling scenarios.

## Recovery checkpoint

- Last integrated commit: `cbe6886` (native workbench, safe persistence/analysis, full recording CSV, CI definitions). 72 workspace tests, clippy with warnings denied and native debug build passed there.
- Subsequent targeted model/runtime checks passed (17 tests), including oversized-capacity transaction rejection and tiny-angle/large-mass energy. Full workflow integration test also passed: JSON reopen, 100 worker steps while snapshots coalesce, exact same-build replay and 101 samples/505 CSV data rows.
- Independent report `.planning/reports/recovery-independent-review.md` confirms period/stage-time fixes; REC-01 and REC-03 were fixed after it, REC-02 is assigned with the nonblocking file workflow. Follow-up review underway.
- UI screenshot actual running/paused state showed a real pendulum/trail and angle/energy plots at about 20 simulated seconds. Project save triggered compositor unresponsive dialog; the test process/chooser were terminated for replacement. No successful interactive project save/export claim yet.
- Next-wave oscillator work is documentation/reference research only until pendulum gate passes (`/tmp/opencode/physica-oscillator-contract`).

## Known blockers / claims

- System package installation is blocked by sudo authentication. Avoid asserting a UI dependency failure until Cargo says what is missing.
- Non-UI command passed after explicit-dimension DTO and pendulum-period convergence changes: `CARGO_BUILD_JOBS=2 cargo test -j 2 -p physica-core -p physica-integrators -p physica-classical -p physica-runtime -p physica-analysis -p physica-project` (15 unit tests plus doctests).
- Non-UI clippy passed: `CARGO_BUILD_JOBS=2 cargo clippy -j 2 -p physica-core -p physica-integrators -p physica-classical -p physica-runtime -p physica-analysis -p physica-project --all-targets -- -D warnings`.
- Native debug UI build and Wayland window launch succeeded; initial screenshot was inspected at narrow and maximized sizes. Narrow layout needed improvement. The updated binary still needs interactive run/pause/project/export verification. No release artifact, other-OS execution or signing has been verified.
- Worktree parallelism should be limited to at most 2 active code agents, no concurrent Cargo compilation. Leave wide review/research tasks independent.
