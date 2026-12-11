# Changelog

All notable changes to Physica are recorded here.

## Unreleased

## 0.1.0 — First preview

- Added harmonic, damped and driven spring oscillators with seven typed SI parameters and twelve observables, independently reviewed analytical references and finite-horizon numerical checks.
- Added experiment selection, transactional model/project switching, observation-driven spring visualization, and separate motion, energy and power plot choices.
- Fixed an acknowledgement/stale-preview race that could replace accepted project inputs before saving.
- Supplied three runnable oscillator projects, full-recording project/worker/CSV integration tests and actual native Linux acceptance evidence.
- Prepared an unsigned Linux ARM64 prerelease package with guides, examples, dependency notices and SHA-256 checksums. Other-platform and stable-release gates remain open.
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
