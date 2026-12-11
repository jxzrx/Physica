# Test and scientific verification strategy

## Layers

1. **Core unit tests:** dimensions/units, finite values, model schema/parameter validation, deterministic timestamps, errors.
2. **Integrator tests:** RK4 against `y'=y` / analytic harmonic motion, order/convergence checks, step guards and finite output.
3. **Model reference tests:** nonlinear pendulum equation, initial conditions, energy diagnostic and independent analytical period references with stated regime.
4. **Runtime tests:** pause/resume, exactly one-step operation, stop under full channel, command sequence and worker errors, immutable snapshots, no lost scientific samples.
5. **Persistence tests:** golden JSON schema, round-trip, old-version migration, future schema protection, invalid IDs/units/ranges/non-finite fields, size/depth/collection limits, write-failure preservation.
6. **Analysis tests:** FFT normalization/convention, Parseval, sine-bin amplitudes, regression against known parameters and fit residual behavior.
7. **UI interaction tests:** accessible labels, project open/save, parameter changes, run/pause/step, plotted data and errors. Use egui_kittest where compatible; visual screenshots only on an actual graphics/display host.
8. **Integration/build matrix:** Linux ARM64 (local), Linux x64, Windows x64, macOS ARM64; wasm core compile as a nonblocking portability gate until browser product scope is agreed.
9. **Benchmarks:** fixed representative workloads, pinned machine/toolchain/configuration, warmup, repeated distributions and saved baseline; do not assert fragile wall-clock CI thresholds.

## Independent Physics Gate

Reviewer different from author checks derivation, signs, dimensions, initial/boundary conditions, method assumptions, analytical/reference comparison, refinement/convergence, invariant behavior, invalid domains, and documentation. Gate result is `PASS`, `FAIL`, or `NOT ASSESSED` per claim. No universal tolerance is invented: each accepted observable's budget derives from intended use and combines error sources.

## Architecture / integration / UX / performance / release gates

- Architecture: DAG has no cycles; public contracts have one owner; core builds headless; no renderer → model mutation path.
- Integration: lockfile resolves, targeted tests and full build pass; migration fixtures work; no duplicate incompatible WGPU types.
- UX: complete vertical-slice scenario, visual consistency and accessible meaningful controls; no placeholder buttons.
- Performance: Criterion measurements with reproducible conditions before optimization; graphics and physics measured separately.
- Release: platform builds/artifacts tested; docs and license notices present; known critical defects closed; macOS notarization and Windows signatures claimed only with appropriate credentials and completed verification.
