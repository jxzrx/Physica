# VIEW-FIT-01 — Agent 06

Owner: Agent 06 (implementation). Branch: `task/pendulum-view-fit`; base: `ef07ad84a9dd301f26657c390386f58788c4678b`. Contract: [pendulum view fit](../contracts/pendulum-view-fit.md). Owned paths: `crates/physica-ui/src/scene_view.rs` and this report. No subagents, new dependencies, runtime changes, or physics changes.

Status: implemented and formatted; compilation, Rust test execution, native GUI checks, and Agent 14 independent review are pending integration by Agent 00.

## Behavior and representation

The camera now stores points/metre as `f64`, retains the existing 2000 points/metre upper limit, and has no artificial positive lower cutoff. The world-to-screen boundary still rejects nonfinite scales, nonpositive scales, nonfinite world/pan coordinates, and coordinates outside the existing finite renderer range. This fixes the old 8 points/metre floor that prevented both initial fitting and Fit view from recovering a 100 m pendulum.

An explicit fitted/manual flag replaces the one-time fit marker. First valid geometry, a numerically changed accepted length, and the actual Fit view button restore fitted mode. While fitted, the camera is recomputed from the current canvas each frame and its pivot remains centered; resizing therefore refits without separate canvas-size bookkeeping. Validated length values are tracked separately from parameter Arc identity and runtime generations, so ordinary ticks, resets, and changes to mass/initial angle preserve a manual camera. Invalid or absent snapshots do not supply a replacement length.

For shortest canvas side `s` points and accepted length `L` metres, the fitted radius is `min(0.38*s, 0.5*s - 16)` points, and scale is `min(radius/L, 2000)` points/metre when positive and finite. The 16 point margin encloses the existing 10 point bob radius plus its half-point stroke and the 7 point pivot outline. The centered circle's four cardinal extrema bound its whole swing. A canvas whose shortest side is at most 32 points cannot contain this glyph margin; the camera retains its previous finite scale until usable space returns. This is a canvas geometry limitation, not a lower scale limit.

Drag and nonzero accepted scroll select manual mode. Pointer-anchored zoom uses the new/old scale ratio in screen offsets instead of first dividing into world coordinates; this avoids overflow when a pointer corresponds to a world position outside representable `f64` range. Pan remains bounded by the existing point limit. Grid spacing remains in metres and its line count remains bounded. At extreme lengths, visible world bounds are restricted to representable coordinates and grid-spacing arithmetic avoids subtracting opposite large world bounds. Axes remain visible even when no finite nice tick interval is representable; redundant zero grid lines do not overwrite the stronger axes.

The position/sign convention, snapshot-only rendering, snapshot validation, simulated provenance label, 512-point trail bound, trail generation handling, and all physical state remain unchanged.

## Regression coverage added

- Actual `egui::Context::run_ui` frames at 320×480 and 1200×720 points configure accepted runtime lengths 1 → 100 → 0.5 m, including reconfiguration after manual zoom. Runtime configurations at 0, π/2, π, and −π/2 radians exercise painted bob positions around the full circle. Assertions inspect the painted canvas/pivot/bob, both axes, bounded grid counts, all four full-circle extrema, glyph clearance, finite transforms, and scales below 8 points/metre at 100 m.
- Actual canvas drag input verifies manual mode and displacement. Runtime ticks, reset, unrelated accepted parameter changes, and a narrow-to-wide resize preserve its camera. Actual Fit view pointer press/release restores fitting, and another resize refits it.
- Actual mouse-wheel input on a fitted 100 m narrow frame verifies that zoom selects manual mode and preserves a chosen world anchor within 0.001 egui point. Subsequent tick/reset/resize frames preserve that zoom after the pointer leaves the canvas.
- Empty/invalid frames followed by a first valid 100 m snapshot fit correctly. Accepted configurations at `1e100`, `1e200`, and `f64::MAX` metres verify finite full-swing geometry without an `f32` scale floor and retain pointer anchoring within 0.001 point. These extreme configurations use zero release angle so runtime energy remains finite; they test rendering limits, not long-horizon dynamics or physical applicability at such lengths.
- Existing convention, malformed-snapshot, finite-coordinate, trail-capacity, reset/coalescing, and normal-scale zoom tests remain.

## Checks and integration handoff

- Read repository `AGENTS.md`, approved contract, scene implementation, runtime `configure`/reset/snapshot APIs, parameter validation, pendulum metadata, and relevant installed egui 0.38 input/shape APIs.
- `rustfmt --edition 2024 crates/physica-ui/src/scene_view.rs`: passed. It parses/formats source only; it does not type-check or execute the regressions.
- `rustfmt --edition 2024 --check crates/physica-ui/src/scene_view.rs` and `git diff --check`: passed.
- No Cargo command, compilation, build, Rust test, native run, or independent review was performed, as explicitly required so Agent 00 can serialize builds. No test pass or native visual validation is claimed.
- Agent 00 should run `cargo test -j 2 -p physica-ui scene_view::tests`, package/workspace tests, workspace formatting and clippy as appropriate, then native 100 m → 0.5 m apply/Fit/resize checks. Agent 14 should independently review fit bounds, units/signs, finite arithmetic, manual camera lifecycle, regression sufficiency, and actual integration test results.
- Agent 00 owns registry/state/nightly updates and integration outside these two files.
