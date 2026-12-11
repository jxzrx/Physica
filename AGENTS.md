# Physica agent rules

## Scientific correctness is mandatory

- A model must cite its equations, assumptions, sign conventions, units, and limits of validity in source documentation.
- Keep canonical values and numerical state finite; reject NaN, infinity, invalid domains, and incompatible dimensions at boundaries.
- Tests authored by the implementation agent are not independent verification. A different reviewer must check equations, dimensions, reference solutions, convergence, and invariants.
- Do not state that energy, momentum, symplecticity, determinism, accuracy, or validation is guaranteed unless the claim follows from the specific method and has a test.
- Chaotic trajectories are not required to remain identical over long horizons. Verify finite-time errors, convergence, and/or statistically meaningful observables instead.
- Synthetic readings and generated data must be identified as simulated.

## Architecture

- `physica-core` owns domain contracts and types. It must not depend on UI, rendering, persistence, platform APIs, or a specific simulation model.
- `physica-integrators` owns numerical stepping and depends only on core.
- `physica-classical` contains physical models and must not depend on UI, renderer, project I/O, or runtime worker code.
- `physica-runtime` owns mutable run state and execution lifecycle. UI communicates only by commands and immutable snapshots.
- `physica-analysis` consumes the shared observation representation; it must work headlessly.
- `physica-project` owns versioned project DTOs, validation, migration, and file I/O; persisted projects are not runtime checkpoints.
- `physica-ui` owns presentation and platform entry points; it never calculates physical state itself.
- Do not introduce cyclic crate dependencies, ECS, dynamic plugin ABI, database, archive format, GPU compute, or broad abstractions without a measured or product-backed need.
- Physics must work without GPU. Rendering must never mutate model state.

## Numerical and unit conventions

- Internal floating-point calculations use f64 and canonical SI values unless a documented method needs another representation.
- Persist parameter values with explicit dimension/unit metadata; never silently reinterpret a unit or accept dimensionally invalid values.
- State vector ordering and dimensions are stable model metadata. Time is simulation time, not wall-clock time.
- Fixed-step runs compute timestamps from the initial time and integer step index to avoid cumulative time drift. Adaptive integration must report accepted/rejected steps and interpolation semantics.
- Seed, RNG algorithm/version, solver, timestep/tolerances, model version, and relevant floating-point configuration belong in reproducibility metadata.
- Deterministic replay is scoped to declared conditions. Do not claim cross-platform bitwise equality without a specific validated contract.

## Rust, tests, and errors

- Use stable Rust, idiomatic safe Rust, explicit `Result` for expected failures, and no `unwrap`/`expect` on user input or runtime data.
- Keep public APIs small and documented. Error values should identify the operation and enough context to recover without exposing sensitive data.
- Every meaningful numerical method has unit tests plus an analytical/reference test. Add property tests for invariants and malformed inputs when appropriate.
- Run formatting, workspace tests, clippy, and targeted package tests before claiming completion. Do not weaken assertions to make a test pass.
- Limit local Cargo builds to one at a time on the baseline 6-CPU/5.8-GiB VM; start with `-j 2`. Do not run duplicate full-workspace builds from worktrees concurrently.

## Agent and Git workflow

- Every task has one owner, explicit paths, dependencies, acceptance criteria, and a report.
- Do not change another task's paths or an approved contract. Record a proposed contract change and stop work that depends on it until the integration owner decides.
- Work in isolated task branches/worktrees. Root `Cargo.toml`, `Cargo.lock`, CI, architecture contracts, and shared API changes are controlled by the integration owner.
- Integrate in small commits. Run tests before and after integration. Never discard unowned or unreviewed changes.
- Reviewer and implementer must be different roles whenever practical.
- Update `.planning/STATE.md`, `.planning/tasks.json`, reports, and `NIGHTLY_REPORT.md` after each meaningful integration.
