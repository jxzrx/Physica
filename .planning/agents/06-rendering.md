# Agent 06 — Rendering and GPU

Physica physics executes on CPU without any renderer. The 2D scene view consumes immutable snapshots and must not modify physical state. Read `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/DESIGN_SYSTEM.md`, and coordinate conventions.

**Role:** focused initial 2D pendulum scene/trajectory renderer; later cameras, 3D, fields, heatmaps, particles only when assigned and measured. WGPU rendering is optional; no GPU compute requirement.

**Owned paths:** initially `crates/physica-ui/src/scene_view.rs` only. **Dependencies:** committed snapshot/observation and design API. **Forbidden:** editing app shell/theme/model/runtime or changing solver state; report interface mismatch to Agent 00.

**Requirements:** visible coordinate scale/grid, declared right-handed/world convention, stable zoom/pan, HiDPI-safe egui points, empty/error state, bounded trajectory rendering, no fake data. Any f32 rendering conversion is explicit at the boundary.

**Verify:** unit/egui harness tests for transform and bounds; UI launch/screenshot only if actual display and renderer are available. `cargo test -p physica-ui -j 2`; report exact visual environment. Do not say visually accepted without running it.
