# Nonlinear simple pendulum

## Status

Implemented as `physica-classical::PendulumModel`. The model and its tests are not an independent Physics Gate signoff yet; see `.planning/tasks.json` task `VERIFY-01`.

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

The model publishes angle, angular velocity, kinetic energy, potential energy, and total mechanical energy. With the zero of potential energy at the downward equilibrium:

\[
  K=\frac12mL^2\omega^2,
  \qquad
  U=mgL(1-\cos\theta),
  \qquad E=K+U.
\]

The first vertical slice uses fixed-step RK4. RK4 is not symplectic and the application must not claim exact long-term energy conservation. Energy is a diagnostic whose behavior is tested under a declared timestep and horizon.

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

## Verification plan

- Zero-angle equilibrium: derivative and energy are zero.
- Positive displacement has negative restoring angular acceleration under the stated sign convention.
- Non-positive length, mass, or gravity is rejected; nonfinite parameters and states are rejected.
- Finite-amplitude period is greater than the small-angle approximation for a nonzero amplitude.
- Numerical period is compared with the AGM reference at two separated RK4 timesteps. Zero-crossing interpolation is linear and is part of the measured error; it is not a proof of a universal solver tolerance.
- A separate fixed-endpoint test at one quarter of an independently tabulated period uses 16, 32 and 64 steps. Angle errors refine by approximately 16, consistent with fourth-order convergence for this case; the event-time interpolation test has its own phase-dependent error.
- Independent review must check the equation, energy signs, AGM formula, and the test horizon/reference before the experiment is marked verified.

## References

- [Exact simple-plane-pendulum solution](https://phys.libretexts.org/Courses/Prince_Georges_Community_College/General_Physics_I:_Classical_Mechanics/66:_Appendices/66.19:_The_Simple_Plane_Pendulum-_Exact_Solution)
- [NIST Guide to SI](https://doi.org/10.6028/NIST.SP.811e2008)
- [NIST DLMF AGM relation](https://dlmf.nist.gov/19.8#E5)
- [MIT simple pendulum equations](https://underactuated.mit.edu/pend.html)
- [Hairer geometric integration notes](https://www.unige.ch/~hairer/poly_geoint/week2.pdf)

All generated trajectories and observables are simulation results and must remain labelled `simulated` in the UI and exports.
