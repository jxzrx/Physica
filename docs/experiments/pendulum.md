# Nonlinear simple pendulum

## Status

Implemented as `physica-classical::PendulumModel`, model version 1. Earlier independent recovery reviews closed their concrete cases, including the pendulum energy range correction; see [recovery final review](../../.planning/reports/recovery-final-review.md) and [integration gate](../../.planning/reports/pendulum-integration-gate.md). Those conclusions retain the limits stated in those reports. The newly added `small_angle_reference` derived observable and its implementation-authored tests have **not yet received independent scientific review**; this addition does not inherit a signoff from earlier checks.

## Model

The pendulum is an ideal point-mass bob attached to a massless, inextensible rod of length `L`, in a uniform gravitational field `g`. Drag, pivot friction, rod mass, external drive and relativistic effects are excluded.

Angle `theta` is in radians, measured from the vertically downward equilibrium position. Positive angle is counterclockwise. Angular velocity is `omega = d theta / dt`. State order is `[theta, omega]`.

\[
  \dot{\theta}=\omega,
  \qquad
  \dot{\omega}=-\frac{g}{L}\sin(\theta).
\]

The bob mass cancels from the equation of motion, but remains a parameter because it determines energy observables and is needed for future instrument models.

## Observables

The model publishes the following observables in stable order. The sixth is an additive output; parameter meanings, state order, the nonlinear equation, and model version 1 are unchanged.

| ID | Label | Canonical unit | Dimension |
| --- | --- | --- | --- |
| `angle` | Angle | `rad` | dimensionless |
| `angular_velocity` | Angular velocity | `rad/s` | inverse time |
| `kinetic_energy` | Kinetic energy | `J` | energy |
| `potential_energy` | Potential energy | `J` | energy |
| `total_energy` | Total energy | `J` | energy |
| `small_angle_reference` | Small-angle approximation | `rad` | dimensionless |

With the zero of potential energy at the downward equilibrium:

\[
  K=\frac12mL^2\omega^2,
  \qquad
  U=mgL(1-\cos\theta),
  \qquad E=K+U.
\]

The first vertical slice uses fixed-step RK4. RK4 is not symplectic and the application must not claim exact long-term energy conservation. Energy is a diagnostic whose behavior is tested under a declared timestep and horizon.

## Small-angle comparison

Replacing `sin(theta)` with `theta` in the restoring acceleration gives the linearized equation `theta'' = -(g/L) theta`. For the configured release from rest at simulation time `t=0`, its analytical solution is

\[
  \theta_{\mathrm{lin}}(t)=\theta_0\cos\!\left(\sqrt{g/L}\,t\right),
  \qquad \theta_{\mathrm{lin}}(0)=\theta_0,
  \qquad \dot{\theta}_{\mathrm{lin}}(0)=0.
\]

The phase is dimensionless: `sqrt(g/L)` has dimension inverse time, and `t` is in seconds. Angle is dimensionless in SI, with `rad` retained to distinguish angle readings. Bob mass does not affect this reference. Its amplitude is the configured `initial_angle`, independent of the supplied instantaneous nonlinear state; it is anchored to the original release at `t=0` and is not refitted to a later state.

This is the exact solution of the **linearized equation**, an approximation to the nonlinear pendulum. The approximation is useful when angles remain small in radians and the observation horizon is short enough for the intended comparison. From `sin(theta) = theta - theta³/6 + ...`, the leading force discrepancy scales with amplitude cubed. That local expansion does not supply a uniform trajectory error bound. At nonzero oscillation amplitude the nonlinear period exceeds the linearized period, so their phases diverge over time. There is no universal amplitude cutoff, accuracy guarantee, or unrestricted horizon. For large angles and near the separatrix, treat the overlay as an illustration of the approximation's limits. The difference between the two trajectories includes a difference between physical models; it must not be displayed as a numerical solver error estimate.

The model publishes the analytical value as `small_angle_reference` in every successful observation, allowing plots and the full scientific CSV to consume the same named output without computing physics in the UI. ID-based consumers retain the original five IDs and gain this sixth observable; downstream count assumptions must accommodate the additive output. Full CSV integration is checked separately by the integration owner.

Observation calls validate finite time and the two finite state components before publishing any values. The reference forms `sqrt(g)/sqrt(L)` to avoid premature overflow or underflow in the ratio `g/L`. For nonzero initial amplitude, a phase that overflows or rounds a nonzero product to zero is rejected before cosine is called; finite reference output is also checked. At exactly zero initial amplitude the reference is identically zero and skips phase calculation, while time/state and energy validation still apply. A finite phase alone does not guarantee phase accuracy at extreme times or parameter scales: rounding of frequency/time and trigonometric argument reduction remain outside the limited comparison budgets below. Range rejection does not claim every mathematically finite combination is supported.

## Period references

For small amplitude, the linearized reference is:

\[
  T_0=2\pi\sqrt{L/g}.
\]

For finite initial amplitude `theta0` released from rest, the exact ideal-pendulum period is:

\[
  T=4\sqrt{L/g}\,K(k),
  \qquad k=\sin(|\theta_0|/2),
\]

where `K` is the complete elliptic integral of the first kind. The implementation evaluates `K` using the arithmetic-geometric mean. The finite-amplitude reference is valid for `|theta0| < pi`; the separatrix limit has an unbounded period and is rejected by the finite-period query.

The numerical implementation uses the complementary modulus `cos(|theta0|/2)` directly in AGM, avoiding the cancellation in `sqrt(1-sin²(theta0/2))` near the separatrix. At zero amplitude the API returns the small-oscillation limit. Period queries reject unrepresentable results. Energy is evaluated through scaled amplitudes before squaring to avoid premature underflow in tiny angles; detected range failures are errors, not silent zero readings.

## Verification coverage and limits

The existing cases below have the review history recorded above. They do not establish universal tolerances or extend the earlier independent review to the new reference observable.

- Zero-angle equilibrium: derivative and energy are zero.
- Positive displacement has negative restoring angular acceleration under the stated sign convention.
- Non-positive length, mass, or gravity is rejected; nonfinite parameters and states are rejected.
- Finite-amplitude period is greater than the small-angle approximation for a nonzero amplitude.
- Numerical period is compared with the AGM reference at two separated RK4 timesteps. Zero-crossing interpolation is linear and is part of the measured error; it is not a proof of a universal solver tolerance.
- A separate fixed-endpoint test at one quarter of an independently tabulated period uses 16, 32 and 64 steps. Angle errors refine by approximately 16, consistent with fourth-order convergence for this case; the event-time interpolation test has its own phase-dependent error.

The new implementation-authored reference cases cover:

- Exact equality to the signed configured release angle at `t=0`, independent of the supplied current state; all six IDs/order/units/dimensions and version 1 are checked.
- Independent cosine quadrant identities for positive and negative amplitudes, quarter and half periods, and two complete reference periods using `L=2 m`, `g=8 m/s²`, hence `T0=pi s`. Negative times check the even release-from-rest extension. The case-specific absolute oracle tolerance is `2e-15 rad`, allowing binary64/trigonometric rounding; it is not a general phase-accuracy promise.
- A known `cos(1)` value at extreme `L/g` scales whose direct ratio overflows or underflows while the reference phase remains representable; phase overflow/underflow rejection, zero amplitude even when phase would overflow, nonfinite time, wrong state length, and nonfinite state components.
- A finite-horizon nonlinear RK4 comparison at `theta0=0.01 rad`, `L=1 m`, `g=9.80665 m/s²`, and `m=1 kg`, for `0 <= t <= 2 T0` (about `4.012818585 s`). The 1024-step trajectory is compared against the published reference at the 513 common sample times of 512- and 1024-step runs, including both endpoints. The maximum angle discrepancy must lie in `[1e-7, 1e-6) rad`, recording a resolved difference between the two models in this instructional case. Separately, the maximum angle difference between the two RK4 grids must remain below `1e-9 rad`. That refinement difference is a resolution diagnostic, not a certified error bound; neither budget applies to other amplitudes, horizons, timesteps, or parameter scales.

These new Rust tests have been authored but not run by this task: the integration owner serializes Cargo builds and executes package/workspace checks. Independent review must check the new reference's derivation, dimensions, phase/range handling, oracle values and comparison budgets before this addition receives scientific signoff. Broader numerical accuracy remains **not assessed** by these cases.

## References

- [Exact simple-plane-pendulum solution](https://phys.libretexts.org/Courses/Prince_Georges_Community_College/General_Physics_I:_Classical_Mechanics/66:_Appendices/66.19:_The_Simple_Plane_Pendulum-_Exact_Solution)
- [OpenStax University Physics 15.4: linearized pendulum equation and frequency](https://openstax.org/books/university-physics-volume-1/pages/15-4-pendulums) (the trajectory above follows from that equation and the stated initial conditions; no textbook amplitude rule is adopted as a universal tolerance)
- [NIST Guide to SI](https://doi.org/10.6028/NIST.SP.811e2008)
- [NIST DLMF AGM relation](https://dlmf.nist.gov/19.8#E5)
- [MIT simple pendulum equations](https://underactuated.mit.edu/pend.html)
- [Hairer geometric integration notes](https://www.unige.ch/~hairer/poly_geoint/week2.pdf)

All generated trajectories and observables are simulation results and must remain labelled `simulated` in the UI and exports.
