# PLOT-SELECT-01 — Agent08

Date: 2026-12-11. Implementer: Agent08. Branch: `task/plot-selection`, base `af4f6c8`. Worktree: `/tmp/opencode/physica-plot-selection`.

Owned changes: `crates/physica-ui/src/plot_panel.rs` and this report. Read root `AGENTS.md` and approved `.planning/contracts/pendulum-comparison.md`. No changes to app/model/theme/manifests, shared contracts, or integration tracking files.

## Behavior

- Primary controls select angle (`angle`, rad, dimensionless) or angular velocity (`angular_velocity`, rad/s, inverse time); the primary axis and legend change with the selection. Separate energy controls select total, kinetic, or potential energy on a J plot. Existing five observable IDs and their units remain unchanged.
- The `Small-angle approximation` overlay defaults on for angle and is hidden for angular velocity. It reads only the sixth named observable `small_angle_reference` (rad, dimensionless). The UI performs no integration, energy, period, reference-solution, or physical-state calculation. The tooltip identifies the linearized approximation, its small-angle regime and possible phase divergence, and states that its difference from the nonlinear trajectory is not a solver-accuracy estimate.
- Each of the six typed series retains its own bounded deque of at most 2,000 received preview points, even while unselected or hidden. Selection and overlay changes immediately use retained history and reset plot bounds. Values are copied directly from observations and never share buffers across units.
- Repaints of one revision add no points. Coalesced revisions contribute only the latest received observation; no missing samples are reconstructed. Generation changes clear every history, including hidden series, even when the t=0 reset snapshot was skipped and the next received timestamp/count are greater than the old run's. Revision/count regression, parameter/metadata changes, and nonincreasing observation time retain the existing fallback reset behavior. Resets preserve display choices.
- Each series independently rejects absent IDs, duplicate matching IDs, nonfinite values, incompatible dimensions, and incompatible canonical units. Its latest validation issue is retained and displayed when that series is active. A bad series does not prevent valid series from updating; earlier valid preview points remain available. A subsequent valid observation clears the issue. Missing samples, nonfinite observation times, and unsimulated sample/run provenance produce a panel notice and append no data.
- The heading and trace legends label data simulated. Text distinguishes the bounded/coalesced preview from scientific CSV export of the full runtime recording. The original five series remain available if the sixth observable is absent, with an explanation for the enabled overlay.

## Authored regression coverage

Nine tests use actual `SimulationSession` snapshots; malformed-boundary cases mutate copies. Reference transport uses deliberately distinctive fixture values under the approved sixth ID, so these tests work before and after the independently implemented observable lands and do not duplicate its equation.

1. Two received revisions versus eleven retained runtime observations; duplicate repaint suppression, shuffled observable order, and exact timestamp/value copying for all six IDs.
2. Default angle/total/on selections; immediate retained data for both primary variables and all energy choices, explicit ID/axis/unit expectations, angle-only overlay, and toggle preservation without a new snapshot.
3. Capacity eviction for all six histories using more than 2,000 received runtime snapshots.
4. Coalesced generation reset whose new time/count/revision exceed the old run's; every series clears while display choices persist.
5. Revision/count regression, changed parameters/metadata, and time rewind clear every history.
6. Each series crossed with missing/duplicate/nonfinite/wrong-dimension/wrong-unit input; independent rejection, cached issue after selection, immutable-revision suppression, and recovery preserving previous valid points.
7. Missing optional reference leaves the existing five series usable.
8. Missing sample, NaN/infinite observation time, and unsimulated run/sample provenance are rejected with notices.
9. Positive and negative infinite values cannot enter any history.

## Verification and handoff

Completed: direct `rustfmt --edition 2024 crates/physica-ui/src/plot_panel.rs`, direct rustfmt check, and `git diff --check`. Formatting and whitespace checks pass.

Cargo, compilation, Rust tests, clippy, and live GUI checks were **not run**, as explicitly instructed: the integration lead serializes builds. Authored tests have not been executed or typechecked. Independent scientific verification is **pending** Agent12; implementer tests are not independent verification. Actual reference equations/limits belong to the model owner and that review.

Lead should integrate the model's sixth observable, run targeted `cargo test -p physica-ui -j 2` and required workspace checks serially, then inspect the controls/axes, overlay, notices, and history switching in the live UI. Until the sixth observable is integrated, its enabled overlay intentionally reports absence. Integration owner retains responsibility for shared fixtures/counts and STATE/tasks/NIGHTLY_REPORT updates.
