# Physica development report

**Run started:** 2026-12-11. **Status:** implementation in progress; no release claim.

## Current verified checkpoint

- B1 app-only correction keeps drafts independent of preview snapshots. Its deterministic real-worker-ack / stale-preview regression failed on the original behavior, then passed with parameters/timestep/None/Some/path/identity and actual save/reload preserved. All 144 workspace tests, formatting, workspace clippy and native build pass. Final independent reassessment and rebuilt native acceptance are pending.
- UI candidate `bc7635c` passed all 143 workspace tests, formatting, clippy and native build. Actual native driven project opened, completed 20 s and exported 4001 samples / 48,012 rows independently parsed for finite values, SI/reproducibility metadata and simulated provenance. Compact-title fix `88be05b` passes thirteen plot tests and UI clippy/build. Independent UI review `8001afe` identified B1, an inherited same-model ack/stale-snapshot authoring race; Agent00 is adding a deterministic regression and app-only fix before acceptance.
- OSC-SCENARIO-01 UI source `d9a0cf3` integrated for acceptance: all 45 UI unit tests and three workflow integration tests pass. The catalog, generic drafts, transactional model opens/switches, read-only spring schematic and unit-separated motion/energy/power selectors are implemented. Independent source review, full-workspace checks and actual native acceptance remain pending.
- OSC-MODEL-01 independent Agent12 science/source review integrated as `49ed37f` (source evidence `80bda96`): no blocker; 75-digit Decimal matrix-exponential reference independently confirms closed forms, finite-horizon RK4 budgets, corner/sign checks and project ID/version dispatch. Reviewed production blobs match integration. Model task is verified for that headless scope; complete UI/native scenario acceptance remains pending.
- Wave 3 recovery: spring oscillator model from Agent03 `3d59628` integrated as `eeb6750`. All 38 classical tests passed, including 22 new oscillator tests without budget changes; unforced endpoint ratios 15.98–17.36, resonant 20 s maxima 1.30e-7 m / 5.26e-7 m/s. Independent Agent12 science review and Agent07 complete UI scenario are active in isolated worktrees. No oscillator scenario acceptance yet.
- Agent00 added exact ID/version supported-model project dispatch; all 25 project tests passed with strict schema/unit/provenance and 8 MiB limits retained. Full-preset project/worker/CSV checks are being added. Only Agent00 runs serialized Cargo builds with `-j 2`.
- Both full-horizon oscillator workflow tests now pass using three hand-authored runnable examples: 2001/2001/4001 retained samples, twelve SI channels per sample, actual project save/reopen and complete CSV encoding. Rejected runtime configuration preserves recording. Classical/project Clippy and updated core/integrator/classical WASM compile checks pass; native UI and independent review are pending.
- Final local Wave 2 checkpoint: 104 workspace tests (103 unit + 1 integration), formatting, workspace clippy and native debug build passed after the camera correction. Independent comparison/source report `7e67159` is integrated as `9a76f2d`.
- User-reported L=100 m camera defect fixed by `6794291`; independent camera report integrated as `a35eba4`. Native 100 m scene fits narrow and wide windows; opening 0.5 m refits automatically. Actual egui regression inputs cover manual drag/zoom, Fit and canvas resizing. Original worktree's README edit is preserved.
- Analytical reference integration `e44d56a` and plot selection `0ddfae0` publish the sixth full-recording observable and use separate bounded histories with matching axes.
- Task registry validation is now reproducible with `python3 scripts/check_planning.py`: 23 unique tasks, required ownership/acceptance fields and acyclic dependencies. Manual malformed-registry probes rejected cycles, unknown/duplicate IDs, missing owners and path traversal.
- Final recovery integration: 87 workspace tests (86 unit + 1 integration), formatting, clippy with warnings denied and native debug UI build passed. Core/integrators/classical/analysis also compiled for wasm32-unknown-unknown.
- Independent final review closed REC-01–05 for their named reproductions. See `.planning/reports/recovery-final-review.md`; earlier FAIL reports are historical and superseded only for those rechecked claims.
- Native Wayland project save/reopen and CSV export succeeded through actual dialogs. CSV independently parsed as 1473 samples / 7365 rows over 0–14.72 s. With Open still visible, simulation/plots advanced from 32.58 to 61.05 s. Cancellation returned control; no unresponsive warning occurred in this run.
- Background file workflow, project identity and exact optional step limits are integrated. Wave 2 is accepted for the documented native Linux scenario. Agent03 has started OSC-MODEL-01 in its isolated worktree after contract approval `70ce940`; its code/tests are not yet integrated or verified. Cooling remains a separate proposed scenario.
- This section supersedes stale next-action/build-status statements in the historical log below. Detailed evidence: `.planning/reports/pendulum-integration-gate.md`.

## Session recovery / Wave 2 integration

- Recovered the exported session and preserved all unfinished source changes on `integrate/session-recovery`.
- Full workspace `cargo check` and native debug UI build succeeded; 34 tests including 10 rendering/plot tests passed before subsequent additions. Native Wayland window opened and screenshots were actually inspected. The narrow window needed responsive layout changes.
- Fixed pendulum finite-period domain, complementary-modulus precision near pi, representable extreme period scales, small-angle potential cancellation, and RK4 stage-time validation. Added a three-resolution fixed-endpoint convergence check distinct from event interpolation.
- Runtime now validates candidates before committing, correlates command completions, identifies resets by generation, shares immutable state, and exposes retained scientific output independently of coalesced previews. Added transactional/backpressure regression tests.
- Delegated persistence and analysis fixes to isolated worktrees. Imported reports and source from `bb05aba` and `4cadc70`; final Rust checks for this integration are underway. A repeat independent reviewer is checking model/integrator/runtime/UI.
- Added CSV export of full retained observations with time, units/dimensions, provenance, model/solver versions and SI parameters. UI formatting/writes use a background thread. Final interactive export verification is pending.
- Corrected an earlier review claim: current Rust `std::fs::rename` documents replacement of existing files on Windows as well as Unix. Windows execution is still untested; no custom unsafe replacement code was added.

### Verified integrations

- `cbe6886`: native pendulum workbench, hardened persistence/analysis, CSV recording export and CI workflow definitions. All 72 workspace unit tests, workspace clippy with warnings denied, and native debug UI build passed.
- `ecb165c`: repeat review findings REC-01/03 addressed with candidate capacity validation and scaled energy amplitudes; 17 targeted model/runtime tests passed. Scientific workflow integration test passed (100 steps, 101 full observations, 505 CSV data rows, same-build replay). Old reports remain available and are superseded only for explicitly rechecked claims.
- Actual Wayland run/pause interaction and moving pendulum/trail/plots observed near t=20.27 s. Synchronous file picker caused an unresponsive-app warning; this is an open UI defect assigned to an isolated file-workflow agent, not a GPU or build failure. The test app and chooser were stopped cleanly for replacement.
- Registry check: 21 unique task IDs, required fields present, no dependency cycles. CI YAML parsed; each pinned action SHA was successfully fetched from its upstream repository. Hosted CI and other-platform tests have not run.

## Initial environment and repository

- Started from an empty, non-Git project folder; initialized a local `main` Git repository.
- Rust was absent initially. Installed stable Rust 1.100.1 from the official rustup distribution for aarch64 Linux.
- Machine: 6 CPUs, about 5.8 GiB RAM. Wayland/X11, Vulkan and GTK4 libraries are present. Passwordless sudo is unavailable. No GPU rendering test has run.

## Research completed

- Independent metadata review confirmed the published egui group: eframe/egui/egui-wgpu 0.38.0, egui_plot 0.39.0, WGPU 30.x constraint; do not add WGPU 31 directly.
- Rapier 0.36.1 publishes separate f32/f64 and 2D/3D packages and is a rigid-body/contact engine, not a universal scientific integrator.
- Independent numerical review recommended separated model/stepper/observable capabilities, scoped reproducibility, analytical references, and convergence/error budgets.
- Independent runtime/review study recommended a headless core, single authoritative simulation worker, bounded command channel, latest-value immutable UI snapshots, separate project/checkpoint/undo semantics, JSON v1, and GPU/WASM as non-blocking extensions.
- Sources and repository paths: see `docs/TECH_STACK.md`, `docs/PHYSICS_CONVENTIONS.md`, and `.planning/reports/`.

## Delivered / underway

- Created workspace manifests, repository rules, development guide, architecture/product/design/numerical/test/risk documentation, task registry, and 15 self-contained agent role prompts.
- Implemented headless core, fixed-step RK4, nonlinear pendulum with finite-amplitude AGM reference, runtime session/worker, FFT/linear analysis and versioned JSON project crate.
- Next: independent physics/code review in isolated worktrees; then native shell/2D view/plot/education/project controls as a complete vertical slice.

## Tests and builds

- Non-UI foundation tests passed: `CARGO_BUILD_JOBS=2 cargo test -j 2 -p physica-core -p physica-integrators -p physica-classical -p physica-runtime -p physica-analysis -p physica-project` (15 unit tests plus doctests).
- Non-UI clippy passed: `CARGO_BUILD_JOBS=2 cargo clippy -j 2 -p physica-core -p physica-integrators -p physica-classical -p physica-runtime -p physica-analysis -p physica-project --all-targets -- -D warnings`.
- Initial test/build found and fixed a missing core re-export, latest-snapshot queue drain issue, test trait import, and a runtime test state expectation. Clippy findings were fixed, not suppressed.
- Strengthened serialized parameters to include explicit dimension exponents and canonical SI units, with transactional validation. UI snapshots now carry metadata/parameters/latest observation rather than cloning an ever-growing history.
- A first period-refinement test was too strict at adjacent steps because event-time interpolation error is nonmonotone with crossing phase; the test now compares separated step sizes (0.04 s and 0.01 s) against the finite-amplitude AGM reference and passes. This is a regression test, not independent signoff.
- Cargo dependency resolution produced a lockfile; eframe/UI package still requires compile and runtime validation. Rust install succeeded. System package installation and notarized distribution are not attempted.

## Known risks and next actions

1. First Cargo resolution/build is the first actual test of dependency compatibility and may need lockfile adjustment.
2. Keep Cargo builds serialized (`-j 2`) to respect RAM limits.
3. Resolve native Linux dependencies only when a concrete build error identifies a missing requirement; no sudo is available.
4. Independent physical review must remain separate from model implementation.
5. Update this report and `.planning/STATE.md` after each verified integration.
