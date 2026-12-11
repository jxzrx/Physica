# OSC-SCENARIO-01 — Agent07 UI implementation report

Owner: Agent07. Branch: `task/oscillator-ui-01`; worktree: `/tmp/opencode/physica-oscillator-ui-01`. Owned paths are `crates/physica-ui/src/**` and this report. Implementation is ready for the integration owner's serialized Rust checks and independent review; it is not a scientific validation or Physics Gate claim.

## Delivered behavior

- Added the closed `Experiment` catalog: pendulum, harmonic, damped and driven. Oscillator templates instantiate all seven typed SI parameters through `OscillatorModel::new`, with the documented `0.005 s` timestep and `2000/2000/4000` step limits. Template identity remains presentation state and is absent from persisted projects.
- Replaced pendulum-specific numeric fields with a separately retained map of authored values. Parameter controls use metadata IDs, labels, units, descriptions and bounds. Validation constructs a complete typed `ParameterSet`; rejected/nonfinite drafts remain available for correction. Existing submitted-value acknowledgement correlation and newer-draft protection remain.
- Model changes and cross-model opens construct and validate a candidate model, project DTO, initial session/observation and worker before replacing the current worker, metadata, scene, draft, identity or path. Same-model opens retain the existing request/acknowledgement flow. Selecting any template makes a fresh paused run. Opened projects retain their authored identity and exact `None`/`Some` step limit.
- File loading now resolves both supported model metadata entries in the background file worker and calls the additive `physica_project::load_supported`. Existing save and full-recording CSV workers, cancellation/error recovery and file/configuration serialization remain. No project implementation or manifest was changed.
- Added a read-only oscillator schematic: rail, decorative support/coil, fixed-size mass, unforced equilibrium and metre grid/scale. Coordinates come only from unique finite `position_x`/`position_y` observables with `Dimension::LENGTH` and canonical `m`; no oscillator state-vector indexing, integration, force calculation or reconstructed observable is used. Pan/zoom/Fit affect only presentation. The existing pendulum camera and tests remain.
- Added position, velocity and acceleration selectors, and energy/power selectors with J/W axis labels and matching dimensions. Each rendered axis displays one selected unit. All histories are bounded/coalesced observations; neither preview nor UI calculates cumulative work. Pendulum primary/energy/comparison choices are retained across oscillator visits.
- Explicitly clear scene/plot samples on candidate-session activation, including equal generation/revision numbers, and detect new metadata Arcs in standalone preview use. Model-specific empty states and notes cover signs, rad/s, damping/driving, energy versus power, assumptions, RK4/timestep limits and sources. Simulated provenance remains visible.

## Tests authored and retained

All tests are inside owned `src` files. Existing pendulum regression cases were adapted to generic drafts, not removed. The final source contains 16 app tests, 13 plot tests and 16 scene tests (45 total).

New cases exercise actual simulation workers for every template and parameter configuration; selector clicks through headless egui; narrow/wide frames; cross-model file opening with identity and `None` step-limit preservation; rejected unsupported IDs/versions, malformed JSON, wrong units and numerical initial-observation overflow while preserving the prior draft/path/worker; oscillator draft rejection; finite signed geometry from observations with deliberately unrelated/unusable state; malformed positions; finite extreme camera geometry; pan/zoom/Fit with no state mutation; bounded histories; separate units; session/generation resets and preservation of pendulum comparison selections.

Existing asynchronous file/configuration/CSV cases still cover pending-operation exclusion (now including template changes), delayed acknowledgements, rejected/newer drafts, cancellation/disconnection/errors, exact optional/large step limits, save retry, identity and full-recording export instead of coalesced UI data.

## Actual checks

Executed successfully in this worktree:

```text
rustfmt --edition 2024 crates/physica-ui/src/app.rs crates/physica-ui/src/catalog.rs crates/physica-ui/src/education_panel.rs crates/physica-ui/src/main.rs crates/physica-ui/src/plot_panel.rs crates/physica-ui/src/scene_view.rs
rustfmt --edition 2024 --check crates/physica-ui/src/app.rs crates/physica-ui/src/catalog.rs crates/physica-ui/src/education_panel.rs crates/physica-ui/src/main.rs crates/physica-ui/src/plot_panel.rs crates/physica-ui/src/scene_view.rs
git diff --check
```

Formatter: `rustfmt 1.11.0-stable (20ddd01716 2026-11-25)`. Static inspection checked the model/runtime/core/project boundaries and documented catalog values.

No Cargo/build/test/clippy command was executed by Agent07, as required by the integration owner's build serialization. Therefore the 45 tests above are authored coverage, not passing-test evidence. Agent00 must supply the additive `load_supported` API, compile and execute package/workspace tests and clippy, run project/CSV integration journeys, and obtain Agent12's independent review before acceptance. No cross-platform, release, exact-conservation or independent-verification claim is made.

## Compact axis-title follow-up

Agent00 reports integration as `bc7635c`, with 45 UI unit tests, three integration tests, 143 workspace tests, formatting, clippy and build passing. Native inspection at 717 × 926 logical points found that the rotated `Displacement x (m)` axis title overlapped the selector row above the compact plot.

The focused presentation patch shortens oscillator axis titles to `x (m)`, `v (m/s)`, `a (m/s^2)`, `Drive (W)`, `Loss (W)` and `Net (W)`. Full names remain in selectors/legends; units, dimensions and numerical behavior are unchanged. Existing unit assertions remain valid, so no tests were added or weakened.

Agent07 ran `rustfmt --edition 2024 --check crates/physica-ui/src/plot_panel.rs` and `git diff --check` successfully for this follow-up. No Cargo/build command or native visual verification was run by Agent07. Agent00 will submit this small diff to the active independent reviewer.
