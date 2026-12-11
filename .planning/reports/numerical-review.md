# Independent numerical architecture review

**Role:** independent reviewer of mathematical core, classical mechanics, advanced physics, analysis and verification. **Status:** recommendations inform initial contracts; no source tree or implemented pendulum received this review at creation time. The present pendulum still requires an independent task-specific signoff.

## Recommendations

- f64 and canonical SI at boundaries; validate finite values, dimensions and meaningful ranges. Keep units and model metadata, scale very different magnitudes where conditioning warrants it, and version external physical constants/source year.
- Use seven SI exponent dimensions; radians are dimensionless in SI but remain explicitly labelled as radians in user data. Celsius is an affine offset unit, not a simple factor.
- General ODE, separable Hamiltonian, PDE, contact, discrete and stochastic models should use separate capabilities. Common output should be named, unit-bearing observations with simulation time and uncertainty/provenance.
- Fixed RK4 for an initial smooth non-stiff ODE is a teachable vertical-slice choice, not a universal method. Adaptive ODE methods need per-component tolerance scaling, accepted/rejected-step diagnostics and documented dense-output semantics.
- Störmer/velocity Verlet applies under symplectic/separable assumptions such as `H(q,p)=T(p)+V(q)`; it does not exactly conserve the original energy. Momentum/moment conservation require the actual force symmetry and physical boundary assumptions.
- Rapier is suitable as a rigid-body/contact engine adapter; it is not a blanket scientific time integrator.
- Never promise long-horizon chaotic path equality. Validate finite-time convergence, appropriate statistics, and bounded physical observables.

## Physics Gate

Use per-observable budget and states `PASS`, `FAIL`, `NOT ASSESSED`. Review independently: derivation, sign conventions, units, domains, boundary/initial conditions, solver preconditions, analytical or validated reference, convergence under relevant refinement, invariant preconditions, floating point and interpolation errors, and educational language. Sum conservative deterministic error bounds; combine uncertainty components statistically only when independence/correlation is justified. A test with an arbitrary tiny epsilon is not an error budget.

For sufficiently resolved monotone three-grid convergence, one may estimate observed order with `p=ln((Q3-Q2)/(Q2-Q1))/ln(r)` and error by Richardson extrapolation. If the values do not show asymptotic behavior, report inconclusive rather than force an estimate. For chaotic models use finite horizon/statistics.

## First-release candidate experiments

1. Small/nonlinear mathematical pendulum, exact elliptic-integral period and energy diagnostic.
2. Harmonic oscillator analytic trajectory and energy behavior.
3. Damped/free-driven oscillator with closed-form cases.
4. Two-body Kepler orbit via eccentric anomaly and conservation checks.
5. Three-body Lagrange equilateral solution for pairwise gravity.
6. 1D wave eigenmode with explicit boundary conditions and refinement/CFL analysis.
7. Geometric refraction/reflection with Snell/Fresnel reference, not wave optics.
8. Newton cooling and ideal-gas isochoric/isothermal laws with sign/units.
9. Bin-centered sinusoid, FFT amplitude/Parseval and fit reference.
10. Geometric Brownian motion with a common Brownian path, fixed RNG metadata and statistical confidence.

Treat collision contact, large N-body, full wave optics, hydrodynamics and chaotic statistical experiments as separate expansions rather than claiming them complete from stubs.

## Sources

[BIPM SI Brochure](https://www.bipm.org/en/publications/si-brochure); [NIST SI Guide](https://doi.org/10.6028/NIST.SP.811e2008); [CODATA](https://physics.nist.gov/cuu/Constants/); [Hairer geometric integration notes](https://www.unige.ch/~hairer/poly_geoint/week2.pdf); [SciPy ODE solver](https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.solve_ivp.html); [Rapier guides](https://rapier.rs/docs/user_guides/rust/getting_started/); [NASA-STD-7009B](https://standards.nasa.gov/standard/nasa/nasa-std-7009); [NASA grid convergence](https://www.grc.nasa.gov/www/wind/valid/tutorial/spatconv.html); [NIST least squares](https://www.itl.nist.gov/div898/handbook/pmd/section4/pmd431.htm); [RustFFT](https://docs.rs/rustfft/latest/).
