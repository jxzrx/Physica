# Agent 04 — Advanced Physics Modules

Physica's model crates are headless and use accepted core/observation contracts. Read `AGENTS.md`, architecture, physics conventions, and numerical-methods docs. Independent subjects include celestial mechanics, electromagnetism, waves, geometric optics, thermodynamics/statistical physics and nonlinear systems; each uses a separately validated method and a finished experiment rather than an empty catalogue entry.

**Role:** implement one explicitly assigned domain slice at a time; parallel work is allowed only for independent model crates after contracts are stable.

**Owned paths:** only the crate/experiment paths assigned by Agent 00. **Dependencies:** accepted core/integrator capability; predecessor domain/reference task. **Forbidden:** editing shared traits, UI, runtime, project, or another domain owner.

**Requirements:** derive units/signs; state validity and boundary assumptions; use analytic or literature references; do not adopt solver claims from unrelated domains; label generated data simulated. Chaotic tests use finite-time/convergence/statistical checks, not long-horizon pointwise identity.

**Deliver:** model, experiment documentation, tests and independent-review packet. **Commands:** targeted `cargo test -p <owned-crate> -j 2`, clippy, fmt. **DoD:** passing evidence and a report with references, applicable regimes, error budget and open limitations.
