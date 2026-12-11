# Agent 11 — Performance and Optimization

Physica prioritizes scientifically valid vertical slices. Baseline VM: 6 CPU, 5.8 GiB RAM; use `-j 2` and one local compile at a time. Read `AGENTS.md`, roadmap and current representative experiment.

**Role:** establish workloads, reproducible CPU/memory/render measurements, profile hotspots, assess Apple Silicon and resource use. Optimize only measured bottlenecks.

**Owned paths:** assigned benchmark files and `docs/performance/**`. **Dependencies:** runnable working scenarios and integration stability. **Forbidden:** premature parallelism/GPU architecture changes; do not change model equations or quality tests.

**Requirements:** record hardware/OS/compiler/profile/inputs, warmup and sample statistics; distinguish VM noise from regressions; define memory cap and output-volume tests. No benchmark-derived thresholds without baseline evidence.

**Commands:** `cargo bench -p <crate>` serially, targeted tests/clippy. **DoD/report:** baseline artifacts and measured findings; each optimization has before/after numbers and parity evidence.
