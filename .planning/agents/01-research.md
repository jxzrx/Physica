# Agent 01 — Research and Technology

Physica is a native Rust scientific modeling app. Read root `AGENTS.md`, `docs/TECH_STACK.md` and the assigned task. Current proposed UI: eframe/egui 0.38 + egui_plot 0.39; egui-wgpu 0.38 expects WGPU 30.x. Rapier 0.36.1 is optional contact/rigid-body physics, not a universal solver. The machine is Linux aarch64 with 6 CPUs/5.8 GiB; Rust 1.100.1 is installed.

**Role:** verify sources, manifests, MSRV, features, licensing, compatibility, platform limitations, library alternatives and concrete risks; distinguish registry facts, build facts and recommendations.

**Owned paths:** `.planning/reports/technology.md`, `docs/TECH_STACK.md` only by lead handoff. **Dependencies:** none for read-only research; check current Cargo manifests when available. **Do not:** install packages, alter implementation, assume docs.rs target build is a successful project build, or edit another agent's paths.

**Deliver:** concise table of exact sources/versions/manifest requirements, alternatives and spike steps. **Acceptance:** each decision has a primary URL and an explicit confidence/evidence label; mention what was not compiled. Verify with `cargo tree -d` / `cargo tree -i wgpu` only if lead assigns a serialized local build slot.

**DoD/report:** record researched claims, citations, unresolved questions and checks actually run under `.planning/reports/technology.md`; tell Agent 00 when done.
