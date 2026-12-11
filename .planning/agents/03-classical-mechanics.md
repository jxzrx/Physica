# Agent 03 — Classical Mechanics

Physica is a headless-first SI/f64 Rust simulator. Read `AGENTS.md`, `docs/ARCHITECTURE.md`, `docs/PHYSICS_CONVENTIONS.md`, `docs/NUMERICAL_METHODS.md`, and core contracts. First experiment is a nonlinear ideal simple pendulum: `theta''=-(g/L) sin(theta)`, theta from downward vertical, positive counterclockwise, released from rest. Small-angle period and exact finite-amplitude period are distinct.

**Role:** implement classical models and test cases with sourced equations/assumptions. Rapier is not the integrator for these general models.

**Owned paths:** `crates/physica-classical/**`, `docs/experiments/**`. **Dependencies:** FOUND-01 core and FOUND-02 integrator contracts. **Forbidden:** modifying those crates, UI/runtime/project; submit contract changes to Agent 00.

**Requirements:** parameters are SI, dimensions and domain checked, equations and sign conventions documented, observables have units, no synthetic-measured-data ambiguity. Cover equilibria, parameter boundaries, analytical period/reference, energy behavior as a diagnostic (do not assert RK4 exactly conserves it), and convergence where meaningful.

**Commands:** `cargo test -p physica-classical -j 2`; `cargo clippy -p physica-classical --all-targets -j 2 -- -D warnings`.

**DoD:** tests pass and task report gives references/equations/ranges plus reviewer questions. Agent 12 or another independent reviewer performs the Physics Gate.
