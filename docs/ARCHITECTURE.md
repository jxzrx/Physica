# Architecture

## Principles

1. Physics models do not depend on the UI, rendering, project format, OS, or runtime worker.
2. The runtime is headless and owns mutable state; the UI sends commands and reads immutable, revisioned snapshots.
3. A model declares its mathematical capability. Not every model is an ODE: PDE, contact, discrete, and stochastic models use distinct capabilities and steppers.
4. Observations are the shared, unit-bearing boundary for rendering, analysis, labs, and export.
5. The CPU path is authoritative. Graphics/GPU failure must not prevent numerical execution.
6. Reproducibility is an explicit metadata contract and a tested scope, not a broad promise.

## Workspace / crate DAG

```text
physica-core  ← no internal dependencies
  ↑       ↑       ↑
  │       │       └──────────── physica-project
  │       ├──────────────────── physica-analysis
  ├──────────── physica-integrators
  ├──────────── physica-classical
  └──────────── physica-runtime ← physica-integrators, physica-classical
                    ↑                         
                    └──────────── physica-ui ← physica-project, physica-analysis
```

The UI depends on runtime/core but physical models never depend on UI. No cycles. `physica-classical` must not depend on `physica-runtime`. Runtime's first model registry is explicit and closed; do not build dynamic plugin loading before a real need exists.

## Contracts

### Model

- Stable model ID and semantic version.
- Typed parameter schema: stable parameter ID, display label, description, explicit physical dimension, SI canonical unit, defaults/ranges/constraints.
- State schema: stable component IDs, meaning, dimension, canonical unit, initial value.
- Output schema: observable IDs, dimension/unit, display category, allowed range where known.
- Initialization validates parameters and returns finite state or typed error.
- ODE capability evaluates derivative into caller-owned output at `(time_s, state_si)`; no UI, I/O, hidden global RNG, or wall-clock access.
- Domain assumptions, limitations, and references appear in model docs and UI.

### Numerical stepper

- Pure step API receives immutable model/configuration and current state, time and step; returns new state plus typed diagnostics.
- Explicit method ID/version, precision, fixed/adaptive semantics, tolerances and error-control details.
- Never mutate model parameters or process-global state.
- Rejected adaptive trial steps do not publish partial state; events and interpolation are explicit.
- RK4 is appropriate for first slice only, not a universal production solver. Verlet is separate and requires its own model capability/preconditions.

### Observation data

An observation sample carries simulation time in seconds, stable variable ID, SI value, dimension/unit, and optional uncertainty. Series carry model/run IDs and provenance (simulated/experimental/imported). Missing values/errors are explicit, not NaN sentinels. All plot/analysis/export paths consume this representation.

### Runtime ↔ UI

- Single worker owns current model, mutable state, simulation clock, solver and run history.
- Typed commands have request IDs: start, stop, pause, resume, step, reset, parameter update, snapshot/export requests.
- Bounded command queue never silently drops a state-changing command; full queue returns `Busy` or blocks only the sending UI operation for a short bounded timeout.
- Separate nonblocking latest-value snapshot channel can coalesce visual states. It cannot be the only delivery path for scientific observations/results/errors.
- UI consumes `Arc<Snapshot>` (state, model metadata, parameters, latest observation) and cannot mutate model state. Render cadence is independent from solver cadence. Preview snapshots may coalesce points; retained scientific output has a separately bounded/exportable contract and must never silently lose rows.
- Worker shutdown is explicit and cannot be blocked forever by a full observation queue.

### Time and deterministic scope

- Simulation time is f64 seconds; wall-clock/UI frame time is separate.
- Fixed mode computes `t_n = t_0 + n * dt`, not repeated additions. Each run stores exact initial state, `dt`, count, solver ID/version, parameters, model version and seed/RNG where applicable.
- Same build, same platform, same input and same command ordering should replay reproducibly unless a model documents stochastic/nondeterministic operations. Cross-platform bitwise equality is not promised by default.
- For chaotic models, replay verification compares finite-horizon observables and convergence/statistical results, not unbounded pointwise trajectory identity.

### Scene/editor model

v1 uses explicit typed entities and stable IDs; not a universal ECS. Authoring scene/project data is distinct from runtime state. Renderer reads world-space positions, vectors, trajectories and field samples from a snapshot; it cannot change the physical model.

### Persistence

- `.physica` v1 is a UTF-8 JSON document with `format`, `schema_version`, project ID, metadata, model ID/version, SI-validated parameters, scene/authoring state, solver configuration, and explicit simulated-data/provenance fields.
- A project is not a checkpoint. Checkpointing needs a separate schema for dynamic state, event queue, RNG and integrator internals; do not claim exact resume using only authored parameters.
- Validate byte size, nesting, arrays, finite values, parameter ranges, IDs/references, enum tags and schema version before activation.
- Migrate through explicit version-to-version functions. Unknown future schema: refuse destructive write; open read-only only if safe. Save to same-directory temp, flush and replace; preserve original on all failures.
- `Cargo.toml`, `Cargo.lock`, workspace feature policy and CI have a single integration owner.

### Errors and threading

Use typed errors for invalid dimensions/values, unsupported model/method combinations, numerical failure, command busy/closed, project parse/schema/migration/I/O and rendering unavailable. No panics for user input. Native worker threads communicate only through owned values/Arc snapshots and bounded channels. Avoid shared mutable cross-thread simulation state.

## Initial implementation boundary

Vertical slice: nonlinear pendulum model (`theta'' = -(g/L) sin(theta)`), checked parameter editing, fixed-step RK4, worker pause/step/resume, theta(t)/energy(t) observation, time graph, educational explanation with small-angle reference, JSON save/open, analytical period/energy/convergence tests. The small-angle reference is `T0=2π√(L/g)` and applies only when amplitudes are small; the exact finite-amplitude period is documented separately.
