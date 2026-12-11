# Changelog

All notable changes to Physica are recorded here. This project has not made a release.

## Unreleased

- Fit long pendulums, refit accepted length changes and adapt fitted views to canvas resizing while preserving manual navigation.
- Added selectable angle/angular-velocity and energy plots with the model-published small-angle analytical comparison.
- Moved native dialogs and project I/O to background workers; preserve drafts across delayed acknowledgements and preserve loaded identity and optional step limits.
- Reject invalid CSV reproducibility metadata and unresolved linear-fit covariance underflow; close the five recovery review findings.
- Created the Rust workspace and initial architecture/scientific quality contracts.
- Added the native pendulum workbench, parameter/timestep editing, run controls, pan/zoom/trail, separate angle and energy plots, model notes and JSON project workflow.
- Added full-recording CSV export with units, dimensions, simulated provenance, solver/model versions and SI parameters.
- Hardened runtime transactions, command acknowledgements, reset generations, recording limits, project replacement and bounded loading.
- Corrected pendulum reference precision near the separatrix, extreme scale handling, small-angle energy evaluation and RK4 stage-time validation.
- Added numerical/reference, file failure/concurrency and UI/headless workflow tests. Independent gate status is tracked in `.planning/tasks.json` and `NIGHTLY_REPORT.md`.
