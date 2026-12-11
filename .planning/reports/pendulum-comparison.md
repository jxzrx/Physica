# PEND-COMP-01 — Agent 03

Owner: Agent 03 (implementation). Branch: `task/pendulum-comparison`; base: `af4f6c8024151355ecaf5f63876c81c0a1f6248e`. Approved contract: [pendulum comparison](../contracts/pendulum-comparison.md). Owned paths are `crates/physica-classical/src/pendulum.rs`, `docs/experiments/pendulum.md`, and this report. No subagents were used.

Status: implemented and formatted; Rust compilation/test execution and independent scientific review are pending integration.

## Change

Appended sixth observable `small_angle_reference`, label `Small-angle approximation`, dimension `DIMENSIONLESS`, canonical unit `rad`. The original five observable IDs/order/units and model version 1 remain unchanged. There are no changes to equations, parameters, state, dependencies, project schema, UI, runtime, or shared fixture/count assumptions; Agent 00 owns integration updates outside these paths.

The analytical release-from-rest solution of `theta''=-(g/L)theta` is `theta0*cos(sqrt(g/L)*t)`. It is evaluated in the model using the configured initial amplitude and simulation time from the original release at `t=0`, independent of instantaneous nonlinear state. `sqrt(g)/sqrt(L)` avoids premature overflow/underflow in `g/L`. Time and state validation precede observations; nonzero-amplitude phase overflow or underflow to zero is rejected before trig, and finite output is checked. Exactly zero amplitude returns zero without forming phase. Existing energy validation still applies to the whole observation.

Dimensional check: `g/L` is inverse time squared; multiplying its square root by time yields a dimensionless phase. The output is dimensionless angle with explicit `rad`. The reference does not depend on mass. It solves the linearized model, not the nonlinear equation; the nonlinear derivative remains unchanged.

## Tests and budgets

New tests cover signed release angle at `t=0` independently of current state; stable six-output schema and version 1; cosine quadrant oracles through two reference periods for both amplitude signs and finite negative times; known `cos(1)` at extreme representable scales; phase overflow/underflow errors; zero amplitude with otherwise overflowing phase; and nonfinite time/state and wrong state lengths. Pointwise oracle tolerance is `2e-15 rad` for these declared values, not a universal trigonometric or phase error guarantee.

The nonlinear comparison uses model v1 / `rk4-fixed` v1, `theta0=0.01 rad`, `L=1 m`, `g=9.80665 m/s²`, `m=1 kg`, horizon `2 T0` (~`4.012818585178081 s`), 512 coarse and 1024 fine steps. At 513 shared sample times, maximum fine nonlinear/linearized angle discrepancy must be in `[1e-7,1e-6) rad`. The lower bound resolves a real difference between models. Separately, the maximum coarse/fine angle difference must be `<1e-9 rad`; it is a grid resolution diagnostic, not a certified bound on true numerical error. Neither budget transfers to arbitrary amplitudes, scales, steps or horizons. There is no universal amplitude threshold or accuracy claim.

A standalone Python binary64 calculation using the stated equation and RK4 arithmetic sized these test budgets: horizon `4.0128185851780813 s`, maximum nonlinear/linearized difference `6.8846317205452021e-7 rad`, maximum coarse/fine difference `3.1356327278610208e-10 rad`. Extreme-scale control phases both evaluated to `1 rad`. This calculation is implementation-author evidence, not execution of Rust tests or independent verification.

## Validation and handoff

- Read repository `AGENTS.md`, the approved task contract, architecture/physics/numerics conventions, core time/state/parameter boundaries, RK4 implementation, and the earlier independent recovery review.
- No Cargo commands or builds were run, as explicitly directed so Agent 00 can serialize builds. Package tests, workspace tests, clippy and build checks remain for integration.
- Required integration commands include `cargo test -j 2 -p physica-classical` and `cargo clippy -j 2 -p physica-classical --all-targets -- -D warnings`, followed by the integration owner's relevant workspace checks and CSV/count updates. These are **not run** in this task.
- `rustfmt --edition 2024 crates/physica-classical/src/pendulum.rs` and `rustfmt --edition 2024 --check crates/physica-classical/src/pendulum.rs`: passed. This parses/formats source; it does not type-check or execute tests.
- `git diff --check`: passed. Static Python ownership/source comparisons confirmed exactly the three owned files changed and byte-identical parameter definitions/defaults, initialization, derivative and metadata blocks. Relative documentation/report links resolve.
- Python arithmetic controls confirmed phase overflow/underflow reproductions and the cosine quadrant oracle values (largest control discrepancy `8.5725275940314732e-17 rad`). No Rust test results are inferred from those checks.

Earlier independent review closed REC-01–05 for their specific reproductions, including the existing pendulum energy correction; see [recovery final review](recovery-final-review.md). Experiment status wording now reflects those closures while marking this new derived observable and its new tests as awaiting independent scientific review. Agent 12 must independently assess the linearized initial-value solution, dimensions/signs, phase guards, oracle constants and finite-horizon budgets. Full six-variable CSV export and UI consumption remain integration checks, not claims made by this task.

## References

- [OpenStax University Physics, section 15.4](https://openstax.org/books/university-physics-volume-1/pages/15-4-pendulums): nonlinear and linearized pendulum equations, angular frequency and small-oscillation period. The release-from-rest cosine follows from the linear ODE and stated initial conditions; no textbook amplitude cutoff is adopted as a universal error budget.
- [MIT Underactuated Robotics pendulum](https://underactuated.mit.edu/pend.html): pendulum dynamics and linearization context.
- [Exact nonlinear pendulum solution](https://phys.libretexts.org/Courses/Prince_Georges_Community_College/General_Physics_I:_Classical_Mechanics/66:_Appendices/66.19:_The_Simple_Plane_Pendulum-_Exact_Solution) and [DLMF 19.8.5](https://dlmf.nist.gov/19.8#E5): existing nonlinear period reference and AGM, unchanged.
- [NIST SP 811](https://doi.org/10.6028/NIST.SP.811e2008): SI angle/unit conventions.
