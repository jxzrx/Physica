# ADR 0002: egui native shell; CPU-first numerical execution

- Status: accepted provisionally; manifest compatibility researched, compile evidence pending.
- Date: 2026-12-11.

## Context

The product is a Rust cross-platform desktop authoring tool. Current crates.io manifests publish a matching eframe/egui/egui-wgpu 0.38 and egui_plot 0.39 family, with eframe's WGPU dependency in 30.x. The host is resource-limited and the physics stack must be testable headlessly.

## Decision

Use eframe+egui 0.38, egui_plot 0.39, WGPU renderer through eframe's compatible dependency/re-export. Make CPU the authoritative model solver. WGPU GPU compute is an optional future adapter; no direct WGPU 31 dependency. Theme and components are centralized rather than accepting default egui styling.

## Consequences

Rapid GUI iteration and native/WASM potential. Renderer/platform availability is not promised before actual tests; plots are wrapped behind app-level graph data. Crate manifest alignment has not yet been verified by actual Cargo resolution/build.
