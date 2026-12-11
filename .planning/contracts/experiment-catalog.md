# Next-scenario UI contract — approved by Agent 00

Status: approved 2026-12-11 after local SLICE-04 acceptance; implemented and accepted for the documented native Linux workflow. OSC-SCENARIO-01 owns the complete UI scenario; Agent00 owns project dispatch and integration checks. Independent scientific and final UI source reviews pass; execution evidence and limits are in `.planning/reports/oscillator-integration-gate.md`.

Deliver three spring-oscillator templates as complete scenarios alongside the pendulum, using `.planning/contracts/oscillator.md`. Do not begin cooling in parallel.

- Agent03 owns oscillator model implementation and analytical/boundary tests in classical; lib.rs reexports are explicitly permitted. Integrator remains a test dependency.
- Agent07 owns app/experiment catalog, oscillator schematic, experiment-specific notes and plot integration. Agent00 owns shared project loading extensions, manifests, integration tests and task/state records.
- Agent12 independently reviews model physics, test references and UI read-only boundaries. Only Agent00 runs Cargo, one build at a time.

Use a small built-in enum/catalog of pendulum, harmonic, damped and driven templates. The last three share model ID `classical.spring-oscillator`, v1. Presets fully populate seven SI parameters; selecting one creates a fresh paused run only after candidate model/runtime creation succeeds. Project documents store model ID/version and authored parameters, not a template enum.

Parameter controls are generated from ModelMetadata and a separately retained authoring draft. They preserve values on rejected apply and correlate success with submitted values. No local UI equations. Keep pending file/configuration serialization and exact None/Some max_steps behavior. Changing model clears scene/plot previews even if both runtime generations start at zero. Creating a candidate runtime must succeed before replacing current model/project/path/draft. The file worker resolves supported model metadata before validating an opened project; unsupported IDs/versions fail without changing the current project.

Project crate will expose `load_supported(path, models: &[ModelMetadata])` and `from_json_supported(bytes, models)` through Agent00. Both retain the existing 8 MiB/unknown-field/provenance/schema checks; they match both model ID and version, validate all parameters and return a normal PhysicaProject. Existing single-model APIs remain supported. UI chooses the correct built-in constructor from that validated model ID and uses with_parameters. New session construction can still reject numerical initial observations; that rejection must preserve the previous application state.

The oscillator scene reads only finite `position_x`/`position_y` observables with LENGTH/m dimensions. Draw a schematic spring/rail/mass, equilibrium and metre scale; pan/zoom/fit only affect presentation. State indices, forces or physical coefficients must not be used to integrate/derive motion. Publish selection controls for position/velocity/acceleration and energy/power channels with separate matching units. Keep the existing pendulum comparison/selection behavior and bounded coalesced previews. No placeholder cumulative work control.

Notes explain force signs, damping/drive, rad/s, model assumptions, finite timestep limits and power/energy distinction. Expose harmonic/damped/driven presets with real effects; all outputs simulated. Full run CSV and project save/reopen must work for every preset. Meaningful tests include rejected cross-model open/configure preserving drafts/path, fresh model previews, actual worker parameter changes, all templates through project/CSV, and finite scene geometry. No cross-platform or release support claim without execution.
