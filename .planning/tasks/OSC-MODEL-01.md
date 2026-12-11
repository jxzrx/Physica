# OSC-MODEL-01 — Harmonic, damped and driven spring oscillator

Owner: Agent03. Wave 3, priority P1. Status: verified for the documented headless model scope, 2026-12-11. Implementation `eeb6750`; 38 classical package tests pass (22 oscillator); independent Agent12 scientific/source review integrated as `49ed37f`. See `.planning/reports/oscillator-science-review.md` and `oscillator-integration-gate.md` for source identities, errors, conditions and limits. Complete UI scenario acceptance is tracked separately as OSC-SCENARIO-01.

## Inputs and owned paths

Read `AGENTS.md`, `.planning/contracts/oscillator.md`, `.planning/contracts/experiment-catalog.md`, `docs/PHYSICS_CONVENTIONS.md`, core model/observation contracts and existing pendulum tests. Own only `crates/physica-classical/src/oscillator.rs`, the module/reexports in `crates/physica-classical/src/lib.rs`, `docs/experiments/oscillator.md`, and `.planning/reports/oscillator-model.md`. Agent00 controls task state, shared manifests/contracts and integration. Do not alter core/runtime/project/UI or dependencies.

## Deliverable

Implement `OscillatorParameters` and `OscillatorModel`, stable model ID `classical.spring-oscillator`, version 1. Reuse OdeModel and typed SI ParameterSet. Equation, supported parameter box, twelve observables, stable state ordering and signs are specified in the input contract. The unforced, damped and driven scenarios are presets of this one model. The model has no hidden history, cumulative-work accumulator or UI dependency.

Reject malformed parameter/time/state/output buffers and nonrepresentable outputs. Permit finite evolved positions beyond authored initial-position bounds. A zero drive must not evaluate an irrelevant overflowing phase. Validate candidates before returning updates. All published data are simulated.

## Required checks

Use the contract's independent closed forms for both state components, all damping regimes, near-criticality, constant force, driven transient and undamped resonance. Measure fixed-endpoint RK4 refinement and separate numerical drift from continuous conservation. Verify energy/power force-balance identities, schema, 128 parameter-box corners, immediately outside-domain values, units, NaN/Inf, overflow and zero solution. Record errors/ratios/horizons and reference provenance. Do not weaken a budget to make a test pass; report a disputed budget to Agent00.

Only Agent00 runs serialized Cargo. The implementation agent may format its source. Local verification after handoff:

```sh
cargo test -p physica-classical --locked -j 2
cargo clippy -p physica-classical --all-targets --locked -j 2 -- -D warnings
```

Commit only owned files. Return commit hash, paths, equations/assumptions, actual commands versus checks not run, measured results available, and limitations. An independent Agent12 must review dimensions, closed forms, finite boundaries and numerical evidence before Physics Gate approval. Full scenario completion additionally requires UI/project/CSV acceptance.
