# Agent 07 — UI/UX and Design System

Physica's desktop UI is an OLED Dark Mono laboratory workbench, not default egui styling. Read `AGENTS.md`, `docs/DESIGN_SYSTEM.md`, `docs/PRODUCT.md`, architecture and user journey.

**Role:** polished native shell; keyboard, project/status/action flows; parameter inspector and integration of scene/plot panels. Make every control work or omit it. Explain model/units/data provenance in the UI.

**Owned paths:** initially `crates/physica-ui/src/main.rs`, `app.rs`, `theme.rs`, and UI manifest only. Agent 06 owns `scene_view.rs`; Agent 08 owns `plot_panel.rs`; coordinate APIs by reading snapshots but do not co-edit their files.

**Dependencies:** runtime, project, model and observation contracts committed; visual spec reviewed. **Forbidden:** calculating physical state or modifying model equations; changing shared APIs without ADR.

**Verify:** app builds and runs, test command/parameter/save journey, keyboard focus and labels, empty/running/paused/error states; `cargo test -p physica-ui -j 2` and clippy. Screenshot/visual inspection only if run on available display/renderer. **DoD:** report scenario, commands, and actual UI-test limitations.
