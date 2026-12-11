# Pendulum comparison and plot selection — approved by Agent 00

Scope: finish SLICE-02 / SLICE-04 before starting oscillator implementation.

- Agent 03 owns `crates/physica-classical/src/pendulum.rs`, `docs/experiments/pendulum.md`, and `.planning/reports/pendulum-comparison.md`.
- Agent 08 owns only `crates/physica-ui/src/plot_panel.rs` and `.planning/reports/plot-selection.md`.
- Agent 00 integrates counts/fixtures, registry and shared files. Independent Agent 12 reviews the resulting science and UI boundary.

Append one observable to the existing five, without changing their IDs/order/units: `small_angle_reference`, label `Small-angle approximation`, canonical unit `rad`, dimensionless. This is the analytical **linearized** solution `theta0*cos(sqrt(g/L)*t)` for release from rest at t=0; it is not the exact nonlinear trajectory. It belongs in model observations and full CSV, never in UI arithmetic. Its addition is backwards compatible for ID-based consumers and does not change project schema or model parameter/state meaning. Model version remains 1.

Validate time/state and reference output, detect an unrepresentable phase before trig, and handle theta0=0 without phase multiplication. Do not use an approximation error as a solver accuracy estimate or assert a universal amplitude threshold. Document the limited small-angle regime and phase divergence over time. Check t=0, zero solution, quarter/half/full periods, sign/units, finite failures, and comparison against nonlinear RK4 at a declared small amplitude/horizon.

Plot controls offer angle / angular velocity on a primary axis with matching unit label and selectable total / kinetic / potential energy on a separate J axis. An optional `Small-angle approximation` overlay is available for angle; default on. Overlay data is read only from the named observable. Each selected series is a bounded coalesced preview; scientific export remains the full recording. Preserve reset-generation behavior, reject duplicate/nonfinite/wrong-dimension/unit selected values, and show simulated labels. Selection must immediately display already-received retained preview points rather than mixing units in one history. No equations, integration, period or energy calculation in UI.
