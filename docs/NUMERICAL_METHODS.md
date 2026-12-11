# Numerical methods policy

## First ODE slice

Use classical explicit RK4 with fixed step for the first smooth, non-stiff pendulum experiment. This choice is instructional and easy to compare against analytical solutions; it is not an adaptive, symplectic, stiff, event-aware, or universal solver. Calculate time from `t0 + step_index * dt`. Reject non-positive/non-finite step size, invalid state, invalid derivative and non-finite output.

The first pendulum is `dtheta/dt = omega`, `domega/dt = -(g/L) sin(theta)`. Energy diagnostic is `E = 0.5*m*L^2*omega^2 + m*g*L*(1-cos(theta))`. Its small-angle analytical period `2π√(L/g)` is an approximation; finite-amplitude reference uses the elliptic-integral expression documented with the experiment.

## Method families

- General smooth non-stiff ODE: RK methods; adaptive control requires explicit scaled error tolerances and rejected-step diagnostics.
- Conservative separable Hamiltonian system: consider velocity/Störmer-Verlet only when `H(q,p)=T(p)+V(q)` and method assumptions hold. It does not exactly preserve original energy at every step.
- Stiff ODE/DAE: separate solver research/spike; do not claim suitability of explicit RK4.
- PDE: separate spatial discretization, boundary-condition schema, stability/CFL analysis, and mesh refinement.
- Contact/impulse systems: separate contact engine adapter; Rapier is a real-time rigid-body/contact library, not a scientific general ODE method.
- Stochastic processes: explicit RNG, seed, distribution and coupling across refinements; weak/strong convergence are distinct claims.

## Verification gates

For each observable, define the acceptable error from use-case requirements and the contributing error budget. Do not invent a universal tolerance. Verify equations and units independently; compare against analytical/reference cases; demonstrate convergence by refining relevant discretization variables where applicable; test invariants only under documented assumptions. If no defensible error budget/reference exists, mark `NOT ASSESSED`, not `PASS`.

Chaotic trajectory validation uses finite horizon, convergence and/or statistics; long-horizon pointwise equality is not required. Record solver, model, step/tolerances, random seed/RNG, output sampling, build version and platform assumptions with results.

References: [SciPy `solve_ivp` method/tolerance concepts](https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.solve_ivp.html), [Hairer geometric integration notes](https://www.unige.ch/~hairer/poly_geoint/week2.pdf), [NASA-STD-7009B](https://standards.nasa.gov/standard/nasa/nasa-std-7009), [NASA grid convergence](https://www.grc.nasa.gov/www/wind/valid/tutorial/spatconv.html), [Rust f64 guarantees](https://doc.rust-lang.org/std/primitive.f64.html).
