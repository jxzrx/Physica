# Spring oscillator: harmonic, damped and driven experiments

## Status and purpose

The headless `OscillatorModel` and `OscillatorParameters` are implemented in `physica-classical` under the approved [model contract](../../.planning/contracts/oscillator.md). All 22 oscillator tests passed, and the [independent scientific review](../../.planning/reports/oscillator-science-review.md) accepted the documented headless scope using separate derivations and a high-precision matrix-exponential reference. The three entry templates below share model `classical.spring-oscillator` v1. Their UI/project/CSV workflow is accepted on the tested native Linux/Wayland host after final independent source review and actual full-horizon desktop exports; evidence and limits are in the [integration report](../../.planning/reports/oscillator-integration-gate.md). All trajectories, plots, readouts and exported data are **simulated**.

The experiment asks: how do mass and spring stiffness set the oscillation period, how does viscous damping remove mechanical energy, and how does a periodic external force supply or recover work?

## Model and supported inputs

Displacement `x` is positive right from the unforced equilibrium, and `v=dx/dt`. At simulation time zero, `x=x0`, `v=v0`, and the prescribed drive points right with magnitude `F0`:

\[
m\ddot x+c\dot x+kx=F_0\cos(\Omega t),\quad
K=\tfrac12mv^2,\quad U=\tfrac12kx^2,\quad E=K+U.
\]

The idealization is a point mass on a horizontal rail with a massless Hooke spring and linear viscous damper, constant coefficients, no collisions/stops or dry friction. The actuator is an external energy source with prescribed force; its own dynamics are excluded. Physical spring/damper linearity is not established by a simulation. The drawing is schematic.

Supported inclusive SI input intervals are `m=0.1…10 kg`, `k=0.1…100 N/m`, `c=0…20 N*s/m`, `F0=0…10 N`, `Ω=0…50 rad/s`, `x0=-2…2 m`, `v0=-10…10 m/s`. Nonfinite, dimensionally incompatible and out-of-range input is rejected with a recoverable error; values are never silently clamped. `Ω=0` is constant force; `F0=0` disables driving. Angular frequency is not frequency in Hz (`f=Ω/(2π)` when a frequency conversion is explicitly offered).

`OscillatorModel::new(OscillatorParameters)` validates all seven values and returns a `Result`; `Default` on the parameter value supplies the harmonic starting configuration. `parameters_typed()` returns validated authored values, and the existing `OdeModel::with_parameters` validates a complete typed SI parameter set before returning a replacement model. State order is permanently `[position_x, velocity_x]` in `[m,m/s]`. The model publishes all twelve contract observables in order, including zero drive/dissipation channels. It holds no numerical history and calculates no cumulative work.

Direct model queries accept finite negative simulation time and finite evolved states outside the initial-position/velocity intervals, provided force/observable arithmetic remains finite. An active drive rejects overflowing `Ωt` before cosine; an inactive drive skips that irrelevant phase. Failed derivative queries leave the supplied output buffer untouched. Observation construction succeeds only after all twelve values pass finite checks. There is no accuracy claim for enormous finite phases, and no accuracy guarantee over the supported parameter box for an arbitrary timestep.

## Templates and reproducible starting runs

Preset IDs are application template keys, not different model IDs or new project-schema fields. Every template populates all seven model parameters.

| Template key / title | `m` kg | `k` N/m | `c` N*s/m | `F0` N | `Ω` rad/s | `x0` m | `v0` m/s | RK4 step / horizon / steps |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `oscillator.harmonic` / Harmonic oscillator | 1 | 16 | 0 | 0 | 0 | 0.25 | 0 | `0.005 s / 10 s / 2000` |
| `oscillator.damped` / Damped oscillator | 1 | 16 | 0.8 | 0 | 0 | 0.25 | 0 | `0.005 s / 10 s / 2000` |
| `oscillator.driven` / Driven oscillator | 1 | 16 | 0.8 | 0.8 | 4 | 0 | 0 | `0.005 s / 20 s / 4000` |

These are instructional values, not measured constants. Their output has 2001, 2001 and 4001 samples including `t=0`. Fixed-step timestamps derive from the integer tick. Suggested resolution is `h*max(√(k/m),c/m,Ω)≤0.05`, followed by a timestep refinement check for the chosen horizon; satisfying it does not certify an accuracy tolerance. Strong damping and high drive frequency may require a smaller step. Recording remains subject to the runtime memory limit, which must be visible when reached.

## User journeys and expected observations

1. **Find the natural period.** Open Harmonic oscillator, inspect the equation and SI controls, run, pause and single-step. With `ω0=√(k/m)=4 rad/s`, the exact trajectory is `x=0.25 cos(4t) m`, `v=-sin(4t) m/s`, and `T0=π/2 s`. Initially `K=0`, `U=E=0.5 J`; kinetic/potential energies exchange. Doubling mass increases the period by `√2`; quadrupling stiffness halves it. Changing initial velocity changes amplitude and phase, not the ideal unforced period. The numerical energy plot may drift with RK4; exact numerical conservation is not promised.
2. **Compare damping regimes.** Start Damped oscillator. Its oscillatory envelope decays and `dE/dt=-cv²≤0`. With the same `m,k`, change only `c` to `8 N*s/m` for critical damping and `10 N*s/m` for overdamping; apply/reset, then rerun. Each change begins a new run at `x0/v0,t=0`. There is no oscillatory period for critical/overdamping, and arbitrary initial velocity can initially move the mass away from equilibrium or produce a crossing. Do not label every such trajectory “monotone return.”
3. **See transient and driven response.** Open Driven oscillator. Initial acceleration is `+0.8 m/s²` because the cosine drive starts positive. At `Ω=4 rad/s`, the eventual particular response is `x=0.25 sin(4t) m`, with a `π/2` phase lag relative to force; the initial transient enforces `x0=v0=0`. Compare separate reset runs at `Ω=3,4,5 rad/s`. Finite-time peaks include transients; they are not automatically the steady amplitude. For `c>0`, the displacement-amplitude peak is at `√(k/m-c²/(2m²))` when that is positive, while peak mean absorbed power is at `√(k/m)`. For this preset the amplitude peak is about `3.9598 rad/s`, not exactly `4`.
4. **Inspect energy transfer.** Plot `drive_power`, `dissipated_power` and `net_power` on a W axis separate from energies in J. Driving can add or take back energy instantaneously; dissipation is nonnegative. Open the balance explanation below. Cumulative work plots require the later headless analysis task in the contract; no placeholder work button is part of the first model integration.
5. **Reproduce and export.** Edit both initial position and initial velocity, save a `.physica` project, reopen and check model/version, parameters with dimensions/units, timestep and step limit. Opening restarts an experiment rather than restoring a runtime checkpoint. Export the full retained recording with the same observable IDs and `simulated` provenance; a decimated or coalesced on-screen trail is not the exported scientific record. Failed load/reconfiguration preserves the current run and shows its error.

Default plots are displacement versus simulation time (`position_x`, m), velocity (`velocity_x`, m/s), and a separate energy panel (`kinetic_energy`, `potential_energy`, `total_energy`, J). Power channels are selectable and always exist, including when zero. A phase portrait may plot `velocity_x` against `position_x` from paired observations; the UI computes no velocity, energy, acceleration or reference solution. Exact-reference comparisons for acceptance run headlessly; a future reference overlay must obtain values from the domain/analysis layer.

## Read-only scene contract

The model publishes the moving centre as `position_x=x m`, `position_y=0 m` in the shared observation sample. Render that centre on a horizontal rail with an origin/equilibrium tick at `(0,0)`, a fixed-size mass glyph, a schematic spring tether to a decorative support at the left of the displayed range, and the label `+x → · displacement from equilibrium (m)`. Support/coil layout and glyph radii are presentation choices, not spring rest length, additional physical state or collision geometry. Negative displacement is valid; never clamp the mass to the support.

Geometry comes only from finite, dimension-checked position observables. State-vector indices and oscillator equations are not renderer inputs. UI may transform world to screen (`screen_x=origin_x+scale*x`, `screen_y=origin_y-scale*y`), pan/zoom, clip and draw a bounded preview trail. It must not integrate motion, infer a position from velocity, derive `√(k/m)`, compute forces/energies, or write back a position from a drag. Any later force arrow consumes `drive_force`/`damping_force`; no force law is evaluated in UI.

At `x=+0.25 m` the glyph is right of origin; at `x=-0.25 m` it is left; changing only `v0` does not change the initial rendered centre. Empty/invalid samples show an unavailable state. Reset, model change and runtime generation changes clear the trail. Trail joins are visual guides between received snapshots, not solver interpolation; show simulated provenance and the visible metre scale. A resonance run can grow beyond the current view without a physical collision: Fit view changes framing only.

## Energy, power and work

For the mechanical subsystem,

\[
P_d=F_0\cos(\Omega t)v,\qquad P_{\rm loss}=cv^2\ge0,\qquad
\dot E=P_d-P_{\rm loss}.
\]

Over a full run starting at zero,

\[
W_d=\int_0^tP_d\,ds,\qquad D=\int_0^tP_{\rm loss}\,ds,\qquad
E(t)-E(0)=W_d-D.
\]

Energy belongs to the mass and spring; heat and actuator energy are outside `E`. Potential zero remains the unforced equilibrium, including for constant forcing. In the driven periodic steady state, mean supplied power equals mean dissipation; instantaneous powers and energy can vary. With damping alone `E` decreases, but its instantaneous values are not generally exactly `E0 exp(-ct/m)`.

The later work analysis uses the full retained observations with declared trapezoidal quadrature. It has its own second-order sampling error, distinct from fourth-order RK4 state error. UI/export must name the integration origin and quadrature method and must not present a balance residual as a conservation guarantee.

## Scientific acceptance before implementation can be marked verified

The [contract's test matrix](../../.planning/contracts/oscillator.md#numerical-acceptance-and-boundary-matrix) is authoritative. Passing model tests cover nonzero initial `x0/v0` in the undamped and all three damped closed forms, both sides of criticality, forced transient/DC cases, exact undamped resonance, every public parameter boundary, all 128 input-box corners, invalid state/domain input, fixed-time RK4 refinement, energy/power identities and same-build reset replay. Their finite-horizon assertions preserve the approved budgets. The independent reviewer checked the reference formulas against a separate 75-digit matrix-exponential oracle; its Python calculations are distinct from the integration owner's executed Rust tests. Work-quadrature refinement belongs to the separate headless analysis task.

One useful independent resonant case is `m=1 kg,k=16 N/m,c=0,F0=1 N,Ω=4 rad/s,x0=v0=0`. Then `x=(t/8)sin(4t) m`, `v=sin(4t)/8+(t/2)cos(4t) m/s`; at `t=π/4 s`, `x=0`, `v=-π/8 m/s`. The envelope grows linearly in time. No finite steady-amplitude formula applies at undamped exact resonance.

The implementation report records the author's checks; the independent review and integration report record subsequent scientific approval, executed Rust errors/refinement and workflow evidence. Headless approval covers the named cases, source and limits in those reports; complete UI acceptance is separate. Same-build replay tests are scoped to one process/build, identical model/solver versions and identical fixed-step inputs; there is no cross-platform bitwise claim.

## Textbook references read for this proposal

Opened 2026-12-11:

- Ling, Sanny and Moebs, *University Physics Volume 1*, OpenStax: [§15.1 Simple Harmonic Motion](https://openstax.org/books/university-physics-volume-1/pages/15-1-simple-harmonic-motion), [§15.5 Damped Oscillations](https://openstax.org/books/university-physics-volume-1/pages/15-5-damped-oscillations), [§15.6 Forced Oscillations](https://openstax.org/books/university-physics-volume-1/pages/15-6-forced-oscillations).
- Douglas Cline, *Variational Principles in Classical Mechanics*, University of Rochester, author-attributed LibreTexts edition: [§3.5 Linearly-damped Free Linear Oscillator](https://phys.libretexts.org/Bookshelves/Classical_Mechanics/Variational_Principles_in_Classical_Mechanics_(Cline)/03%3A_Linear_Oscillators/3.05%3A_Linearly-damped_Free_Linear_Oscillator), [§3.6 Sinusoidally-driven, linearly-damped, linear oscillator](https://phys.libretexts.org/Bookshelves/Classical_Mechanics/Variational_Principles_in_Classical_Mechanics_(Cline)/03%3A_Linear_Oscillators/3.06%3A_Sinusoidally-driven_linearly-damped_linear_oscillator).

Use Cline §3.6 equations 3.68–3.70 to distinguish the three characteristic frequencies. OpenStax §15.6's prose identifying the damped displacement-amplitude peak exactly with the natural frequency is an introductory simplification; it is not the exact result for finite damping. The contract gives the force equation, consistent notation and explicitly derived initial-condition solutions used for verification.
