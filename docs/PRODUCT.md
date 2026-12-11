# Physica product scope

## Product promise

Physica is a desktop-first, scientifically transparent environment for authoring, running, inspecting, and reporting interactive physical simulations. It is an educational/research tool, not a certified engineering solver. Every result must make the equations, assumptions, units, solver, sample provenance, and limitations discoverable.

## Release scope

### P0 — required foundation

- Headless model and numerical contracts, SI-facing parameters, validated values, explicit error reporting.
- Deterministic fixed-step runtime for the first ODE model, pause/resume/step, run metadata, and immutable snapshots.
- Native desktop app with a deliberate OLED dark design, two-panel visualization/inspector, meaningful parameter editing, and an actual result plot.
- One complete mathematical pendulum experiment with nonlinear equation, small-angle comparison, energy/period diagnostics, analytical reference tests, and a clearly labelled simulated experiment.
- Versioned JSON `.physica` project save/load, schema validation, limits, and failure-safe writes.
- Independent science/review gates, build/test CI, and useful documentation.

### P1 — first stable release target

Complete, independently reviewed vertical scenarios: nonlinear/simple pendulum, harmonic oscillator, damped oscillator, driven oscillator, two-body Kepler orbit, basic elastic collisions/contact experiment, 1D wave modes, geometric refraction/reflection, Newton cooling/ideal-gas cycle, and FFT/least-squares measurement analysis. Prefer 8–12 finished scenarios over a catalogue of empty shells.

### P2 — advanced

Coupled oscillators; rotation and gyroscopes; restricted N-body systems; vector fields and heatmaps; uncertainty propagation; virtual instruments/noise; experiment comparison; report-quality graph export; larger scientific analysis tools; richer 3D navigation/editing after the 2D slice is stable.

### P3 — experimental / not release blockers

GPU compute, user-defined differential equations, arbitrary plugins, hydrodynamics, massive N-body, wave optics, WASM deployment, PDF export, model exchange/import standards, general-purpose universal 3D authoring.

## Explicit scope choices

- **Universal 3D editor:** not for P0; expensive camera/picking/manipulation/accessibility scope. Start with a polished 2D editor and focused 3D viewport only when a finished v1 scenario needs it.
- **GPU compute:** not a physics prerequisite. Consider only after a representative CPU benchmark proves a bottleneck and a separate numerical parity gate exists.
- **User ODEs:** P2; requires expression parsing, dimensional/type validation, cost limits, solver events and safe failure handling. No arbitrary code execution.
- **Hydrodynamics / large N-body / wave optics:** P2/P3; each needs its own discretization, solver and verification program; not hollow feature toggles.
- **WASM:** retain portability-friendly core boundaries; deployment is non-blocking because browser filesystem, threading, COOP/COEP, storage and graphics differ materially.
- **PDF export:** not a blocker. Begin with CSV data and SVG/PNG publication graphs; add PDF only after report requirements and fonts/layout are specified.

## User journeys

1. Open a template, edit length/gravity/initial angle, run/pause/step, inspect trajectory and energy, and compare against the small-angle reference.
2. Add/remove plot series and select measured variables; units appear on axes and values.
3. Save/reopen a project and receive a typed validation/migration error without overwriting the original.
4. Export observations with solver/model/seed provenance and an explicit simulated-data label.
