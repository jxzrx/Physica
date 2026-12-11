# Agent 08 — Scientific Analysis

Analysis consumes common unit-bearing `ObservationSample` data and works without a GUI. Read `AGENTS.md`, core observation types, and numerical conventions.

**Role:** series extraction, FFT convention, fits/statistics/uncertainty and graph-panel adapter as separately assigned tasks.

**Owned paths:** `crates/physica-analysis/**`; plot-panel task may separately assign `crates/physica-ui/src/plot_panel.rs`. Do not overlap tasks/worktrees. **Dependencies:** core observations. **Forbidden:** UI dependencies in analysis crate or changes to model state.

**Requirements:** document DFT sign/normalization/frequency order/window/one-sided conventions; tests for constants, bin-centered sine, inverse/Parseval where applicable; state least-squares error assumptions; retain dimensions, unit labels and provenance; handle bad sample spacing/nonfinite data explicitly.

**Commands:** `cargo test -p physica-analysis -j 2`, clippy and fmt. **DoD:** independent known-answer tests pass and report lists conventions/limits; fit outputs are not given confidence interpretation without a noise model.
