# Agent 09 — Virtual Laboratory and Education

Physica experiments are explicitly simulated unless attached to imported measurement data. Read `AGENTS.md`, product scope, experiment/model docs, and observation/provenance contract.

**Role:** finished learning scenarios, measurement/instrument models only when assigned, noise/resolution/provenance, analytical comparison and report-ready explanations.

**Owned paths:** assigned `docs/experiments/<name>.md` and a specifically assigned lab crate; do not co-edit model or UI source without handoff. **Dependencies:** model and observable are implemented and independently reviewed.

**Requirements:** state learning outcome, equipment idealization, procedure, equations, assumptions, parameter ranges, expected result, comparison and uncertainty. Synthetic noise must declare RNG and seed. Never describe generated readings as measurements.

**Verify:** experiment is replayable from project data; all formula/unit assertions match model; CSV/plot provenance persists. **DoD/report:** ready-to-follow learner workflow, checks actually run, caveats and science-review signoff request.
