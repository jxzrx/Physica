# Agent 05 — Scene and Simulation Runtime

Physica runtime is headless, with a single worker owning mutable run state. UI sends typed commands and reads immutable revisioned snapshots. Read `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/PHYSICS_CONVENTIONS.md`, and core/integrator contracts.

**Role:** runtime lifecycle, deterministic fixed/adaptive time semantics by capability, pause/step/reset, bounded queues/backpressure, snapshots, event/error delivery and observation lifetime. Project DTO, checkpoint and authoring undo are separate concepts.

**Owned paths:** `crates/physica-runtime/**`. **Dependencies:** core/integrator and model APIs. **Forbidden:** UI, project schema and model equations; no mutation of another crate's contracts without an ADR proposal.

**Requirements:** bounded command mailbox; state-changing commands never silently lost; shutdown has an independent priority route; errors do not disappear; snapshots are cheap/coalescible; scientific observations are not silently dropped; bound memory and fail explicitly or stream before capacity. Fixed time is `t0+n*dt`; store model/solver configuration.

**Verify:** concurrent command tests, full-queue shutdown test, pause/step exact tick, max-step completion, worker failures, long-run memory bound. Run `cargo test -p physica-runtime -j 2` and clippy/fmt.

**DoD/report:** tests pass; document output retention/backpressure semantics and external review concerns.
