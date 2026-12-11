# Current project state

**Updated:** 2026-12-11. **Phase:** Wave 2 final acceptance / user-reported camera correction. **Git:** `integrate/wave3-completion` in `/tmp/opencode/physica-wave3-completion`; original worktree and its README edit preserved. **Build:** Rust 1.100.1; 100 workspace tests, formatting and clippy passed at the recovered plot checkpoint. Native debug UI executed; camera correction pending.

## Environment

- Linux aarch64, 6 CPUs, 5.8 GiB RAM, about 45 GiB free at session start; Wayland + X11. Vulkan and GTK4 pkg-config entries exist.
- No passwordless sudo; do not expect to install host packages through pacman in an unattended run.
- `/home/convulsive/Documents/Default Project` started empty, with no pre-existing user source to preserve.

## Verified research

- Published egui manifests: eframe 0.38 requires egui 0.38; egui_plot 0.39 requires egui 0.38; egui-wgpu 0.38 expects WGPU 30.x. Workspace compilation and native Linux execution have passed.
- Rapier 0.36.1 has distinct dimension/precision crates and uses nalgebra 0.35; only rigid body/contact role in product.
- Independent scientists recommend separate capabilities for ODE/PDE/contact/stochastic, scoped reproducibility and analytical/convergence tests.
- Independent architecture review recommends one owner worker, bounded channels, no UI blocking, separate checkpoint/project/undo, JSON v1 and optional GPU/WASM.

## Current implementation

- `physica-core`: typed parameter/model metadata, each parameter carries SI value + canonical unit + seven-base-dimension exponents, ODE/observable/provenance contracts and finite/domain validation.
- `physica-integrators`: fixed-step RK4, typed diagnostics, exponential analytic refinement test.
- `physica-classical`: nonlinear simple pendulum with energy observables and AGM finite-amplitude period reference.
- PEND-COMP-01 integrated as `e44d56a`: sixth `small_angle_reference` observable is computed in the model. Plot selectors/overlay integrated as `0ddfae0`. Independent scoped science/source review `7e67159` recovered and integrated as `9a76f2d`; no blocker found in its tested scope.
- `physica-runtime`: transactional configuration and observations, shared immutable state/samples, bounded queues, request/completion IDs, reset generations, 64 MiB retained-output budget and a full-recording request separate from previews.
- `physica-analysis`: common observation extraction, linear least-squares and RustFFT amplitude spectrum tests.
- `physica-project`: strict versioned JSON DTO, 8 MiB input cap, model validation, sibling-temp save, round-trip/unknown-field tests.
- `physica-ui`: native workbench with parameter/timestep editing, worker controls, pan/zoom/grid/trajectory, separate angle/energy plots, model notes, JSON open/save and full-recording CSV. Dialogs and disk work run off the UI thread; open commits identity/path only after worker acknowledgement. Optional step limits and loaded project identity survive save/reopen.

## Current contracts / ownership

See `docs/ARCHITECTURE.md`, `docs/PHYSICS_CONVENTIONS.md`, `docs/NUMERICAL_METHODS.md`, `.planning/tasks.json`. Root workspace/lockfile/API contract integration owner: Agent 00. Model: Agent 03. Integrators/core: Agent 02. Runtime: Agent 05. Project schema: Agent 10. UI: Agent 07/06 only through data contract. Physics review: Agent 12 independent from model author.

## Immediate next steps

1. Finish VIEW-FIT-01: user reports L=100 m does not fit. Confirmed camera floor of 8 points/m and fit-once state. Approved correction: `.planning/contracts/pendulum-view-fit.md`; isolated Agent06 owns scene/report. No concurrent Cargo builds.
2. Verify corrected long/short-length native rendering and record Wave 2 acceptance; then implement the spring oscillator using the prepared contract.
3. CI definitions are integrated; remote runners, other native platforms and release artifacts remain untested.
4. Cooling is a separate proposed contract; avoid starting multiple unfinished scenarios.

## Recovery checkpoint

- Latest integrated reports: `30b41db` final independent review; `544b572` follow-up. UI fix integrated as `f281521`; oscillator research as `27cd30c`.
- REC-01–05 are closed for their concrete reproductions. Source hashes, independent reasoning and limitations are in `.planning/reports/recovery-final-review.md`.
- Actual Wayland save, reopen, CSV success and dialog cancellation passed. The UI and plots continued updating with Open visible (32.58 → 61.05 simulated seconds). Export parsed independently: 1473 samples, 7365 rows, 0–14.72 s, correct SI parameter JSON and simulated labels.
- Detailed acceptance: `.planning/reports/pendulum-integration-gate.md`. A later maximized capture showed another terminal and is not accepted as Physica visual evidence. The app exited successfully during server restart.
- Current plot checkpoint: 99 unit tests + 1 integration test pass, as do formatting and workspace clippy. Live native curve comparison and angular-velocity selection were displayed; independent comparison report is integrated. New camera defect blocks final Wave 2 exit.
- Next-wave oscillator work remains a contract until the camera correction and remaining Wave 2 user-facing criteria pass.

## Known blockers / claims

- System package installation is blocked by sudo authentication. Avoid asserting a UI dependency failure until Cargo says what is missing.
- Non-UI command passed after explicit-dimension DTO and pendulum-period convergence changes: `CARGO_BUILD_JOBS=2 cargo test -j 2 -p physica-core -p physica-integrators -p physica-classical -p physica-runtime -p physica-analysis -p physica-project` (15 unit tests plus doctests).
- Non-UI clippy passed: `CARGO_BUILD_JOBS=2 cargo clippy -j 2 -p physica-core -p physica-integrators -p physica-classical -p physica-runtime -p physica-analysis -p physica-project --all-targets -- -D warnings`.
- Native debug UI and the tested Wayland file workflow pass. Plot selection and analytical comparison are integrated; 100 m camera fitting is being corrected. No release artifact, other-OS execution or signing has been verified.
- Worktree parallelism should be limited to at most 2 active code agents, no concurrent Cargo compilation. Leave wide review/research tasks independent.
