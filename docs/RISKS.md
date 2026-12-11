# Risk register

| ID | Risk | Likelihood / impact | Mitigation and trigger |
|---|---|---|---|
| R01 | Models appear credible but contain wrong equations/signs/dimensions | High / critical | Independent physics reviewer; derive expected solution separately; dimensional and conservation tests. Block each experiment lacking references. |
| R02 | Generic integrator trait cannot express PDE/contact/stochastic behavior | High / high | Capability-based contracts and separate stepper families; no forced universal ODE abstraction. |
| R03 | egui stack version/API churn; egui_plot maintenance gap | Medium / high | Align by manifests; UI plot adapter; lockfile, wrapper and migration option. |
| R04 | Renderer feature/driver unavailable, making app unusable | Medium / high | Physics headless; test CPU paths; confirm WGPU fallback; avoid GPU compute requirement. |
| R05 | Worker backpressure drops scientific data or freezes UI | Medium / critical | Bounded command queues, separate coalescing snapshots and non-droppable observation/error semantics; full-buffer tests. |
| R06 | Floating point/platform math undermines overbroad reproducibility claims | High / high | Scope reproducibility; record solver/seed/build; compare observable error budgets; no long chaotic trajectory equality guarantee. |
| R07 | v1 scope expands into universal editor and 80 incomplete demos | High / high | 8–12 polished experiments, single vertical slice gates, explicit P0/P1/P2/P3. |
| R08 | Save/load corruption, unsafe archive or schema compatibility failures | Medium / high | JSON v1; bounded parsing; typed validation; golden migration tests; preserve future-version files. |
| R09 | Rust dependency MSRV/edition/feature drift | Medium / medium | Stable Rust 1.100.1 host; declare minimum 1.95 for current egui metadata; Cargo.lock committed; verify resolver/tree and CI. |
| R10 | Build resource pressure on VM | High / medium | Baseline 6 CPU/5.8GiB; one Cargo build at a time with `-j 2`; no parallel full-workspace builds. |
| R11 | Lack of sudo blocks missing native package install | High / medium | Prefer existing system libs; identify errors; use user-space install only if safe and documented; record blocked native targets. |
| R12 | macOS/Windows signing or browser headers unavailable | High / medium | Release credentials/hosted runners are separate release inputs; unsigned build checks only; WASM threads nonblocking. |
| R13 | Simulation app falsely labels synthetic data as measured | Medium / high | Provenance field in observation schema and UI; export labels; QA checklist. |
| R14 | Naive user equations permit unbounded work or dimensional errors | Medium / high | P2 only; safe AST not script, dimensions, node/depth/op limits and finite checks. |
