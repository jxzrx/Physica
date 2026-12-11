# Spring oscillator v1 — approved implementation contract

Status: approved for OSC-MODEL-01 implementation by Agent00 after the documented local SLICE-04 acceptance, 2026-12-11. This document is not an independent scientific signoff of an implementation. Implementation ownership and checks are in `.planning/tasks/OSC-MODEL-01.md`; the earlier research produced this contract and `docs/experiments/oscillator.md`. Agent00 maintains shared task/state/nightly records.

## Scope and existing contracts

Inspected baseline `cbe6886`: `physica-core/src/{model,units,observation}.rs`, `physica-integrators/src/lib.rs`, `physica-runtime/src/{session,worker}.rs`, `physica-project/src/lib.rs`, and the pendulum model/scene. Paths are relative to `crates/`.

- Propose one `OscillatorModel` in `physica-classical`, model ID `classical.spring-oscillator`, version `1`, title `Spring oscillator`. One small typed `OscillatorParameters` plus the existing `OdeModel`/`ParameterSet` is sufficient. Harmonic, damped and driven experiments are parameter presets, not model subclasses or solver modes.
- Reuse `ModelMetadata.parameters` (inclusive `min_si`/`max_si`), stable `state`, existing errors and `with_parameters`. No new core traits, enum of damping regimes, plugin registry, dependencies, Cargo changes or production analytical solver is required.
- `ObservationSample.values` already carries IDs, labels, units and dimensions. `ModelMetadata` currently has no observable catalogue: future common plot controls discover the table below from the initial sample; parameter controls use metadata. Do not silently assume an unimplemented metadata field.
- Runtime owns state, integer-step timestamps, commands, reset generations and full recordings. `SimulationSnapshot` exposes immutable metadata, parameters and latest observation; UI must not advance equations. Parameter configuration resets to `t=0` and creates a new generation. A model change needs a new session through the existing application entry point; `configure` only updates the same model schema.
- Existing project schema v1 already stores `model_id`, `model_version`, typed SI parameters, `dt_s`, `max_steps` and simulated provenance. Presets are not a new persisted field. Model selection/dispatch in UI/project entry points is a separate integration task; the current pendulum UI is not already generic.

## Equation, assumptions and parameter metadata

In an inertial frame, displacement `x` is measured from the **unforced** equilibrium, positive right; `v=dx/dt`. Time is simulation seconds; initial conditions and drive phase are defined at `t=0`:

\[
\dot x=v,\qquad \dot v=a(t,x,v)=\frac{F_0\cos(\Omega t)-cv-kx}{m}.
\]

`m,k` are positive, `c,F0,Ω` nonnegative. `Ω` is angular frequency, not Hz. The force starts at `+F0`; no phase parameter or arbitrary forcing is included. `Ω=0` means constant force, including with damping. If `F0=0`, drive frequency has no dynamical effect.

Assume one translational degree of freedom, point mass, massless ideal Hooke spring and linear viscous damper with constant coefficients, prescribed external force and no back reaction. Horizontal support cancels weight. No collisions, stops, dry friction, nonlinear spring, spring mass or relativistic effects. Real spring/damper linearity must be established separately; the following bounds are a supported educational input domain, not empirical material limits.

Dimensions below follow existing `Dimension([L,M,T,I,Θ,N,J])`; all unlisted four exponents are zero. Unit strings are exact canonical storage strings, including ASCII `*` and `^`.

| Parameter ID | Meaning | Unit | Dimension `[L,M,T,0,0,0,0]` | Default SI | Supported inclusive interval |
| --- | --- | --- | --- | ---: | --- |
| `mass` | `m`, moving mass | `kg` | `[0,1,0,0,0,0,0]` | 1 | `[0.1,10]` |
| `spring_constant` | `k`, restoring force per displacement | `N/m` | `[0,1,-2,0,0,0,0]` | 16 | `[0.1,100]` |
| `damping_coefficient` | `c`, resisting force per velocity | `N*s/m` | `[0,1,-1,0,0,0,0]` | 0 | `[0,20]` |
| `drive_amplitude` | `F0`, force magnitude | `N` | `[1,1,-2,0,0,0,0]` | 0 | `[0,10]` |
| `drive_angular_frequency` | `Ω`, radians per second | `rad/s` | `[0,0,-1,0,0,0,0]` | 0 | `[0,50]` |
| `initial_position` | `x0=x(0)` | `m` | `[1,0,0,0,0,0,0]` | 0.25 | `[-2,2]` |
| `initial_velocity` | `v0=v(0)` | `m/s` | `[1,0,-1,0,0,0,0]` | 0 | `[-10,10]` |

All seven values are required in an external `ParameterSet`; preset creation supplies all of them. Constructors and `with_parameters` use the same validation. Reject unknown/missing IDs, nonfinite values, incompatible dimension or canonical unit, and values outside these intervals. No silent clamping, conversion, damping/drive disabling, or support claim for every finite `f64`.

These bounds keep `k/m ≤ 1000 s^-2`, `c/m ≤ 200 s^-1`, `F0/m ≤ 100 m/s²` and finite initial energy. They do not bound future displacement in a resonantly driven run or make an arbitrary timestep accurate. Initial-position/velocity bounds do not clamp evolving state. Direct `derivative`/`observe` accept exactly two finite state entries and finite time, subject to finite intermediate/results checks. Check `Ωt` before evaluating cosine when the drive is active; return an error on overflow. There is no accuracy claim for huge times/phase arguments. Product runs start at zero; pure model queries may use finite negative time. Reject invalid output buffer length and every nonfinite derivative/observable without publishing partial scientific output.

## Stable state and observation schema

State vector ordering is permanently `[position_x, velocity_x]` for v1, units `[m,m/s]`, dimensions `[L,L/T]`. `initial_state()` returns `[initial_position,initial_velocity]`. Work accumulators are not hidden state. Emit all 12 observables at every sample, including zero-valued drive/dissipation channels, in this order; consumers look up IDs rather than infer semantics from indices or labels.

| Observable ID | Label | Value | Unit | Dimension |
| --- | --- | --- | --- | --- |
| `position_x` | Displacement x | `x` | `m` | `[1,0,0,0,0,0,0]` |
| `position_y` | Position y | `0` | `m` | `[1,0,0,0,0,0,0]` |
| `velocity_x` | Velocity x | `v` | `m/s` | `[1,0,-1,0,0,0,0]` |
| `acceleration_x` | Acceleration x | `a(t,x,v)` | `m/s^2` | `[1,0,-2,0,0,0,0]` |
| `kinetic_energy` | Kinetic energy | `K=mv²/2` | `J` | `[2,1,-2,0,0,0,0]` |
| `potential_energy` | Spring potential energy | `U=kx²/2` | `J` | `[2,1,-2,0,0,0,0]` |
| `total_energy` | Mechanical energy | `E=K+U` | `J` | `[2,1,-2,0,0,0,0]` |
| `drive_force` | Driving force | `Fd=F0 cos(Ωt)` | `N` | `[1,1,-2,0,0,0,0]` |
| `damping_force` | Damping force | `-cv` | `N` | `[1,1,-2,0,0,0,0]` |
| `drive_power` | Power into oscillator from drive | `Fd v` | `W` | `[2,1,-3,0,0,0,0]` |
| `dissipated_power` | Power dissipated by damper | `cv² ≥ 0` | `W` | `[2,1,-3,0,0,0,0]` |
| `net_power` | Rate of mechanical energy change | `Fd v-cv²` | `W` | `[2,1,-3,0,0,0,0]` |

Potential zero is the unforced equilibrium, even when `Ω=0`. Mechanical energy excludes the external actuator and dissipated heat. From the equation, exactly

\[
\frac{dE}{dt}=mv\dot v+kxv=F_dv-cv^2,\quad
W_d(t)=\int_0^t F_dv\,ds,\quad D(t)=\int_0^t cv^2\,ds,\quad
E(t)-E(0)-W_d(t)+D(t)=0.
\]

`Wd` is signed work into the oscillator; `D≥0` for forward time. For `c=F0=0` the continuous equation conserves `E`; with damping alone it is nonincreasing, and with driving its instantaneous change can have either sign. A damped trajectory's instantaneous energy is not generally a pure exponential. RK4 is not symplectic and does not conserve this energy exactly.

`observe(t,state)` has no numerical history and must not maintain hidden work accumulators. A later small headless analysis function may integrate full, ordered `ObservationSample` records with composite trapezoids, producing analysis IDs `drive_work`, `dissipated_energy`, `energy_balance_residual` (all `J`, energy dimension, simulated provenance). These are reserved analysis outputs, absent from v1 model observations. Validate matching units/dimensions, finite values and strictly increasing times; require the initial `t=0` sample for work since reset. The caller supplies one recording's samples and generation identity; `ObservationSample` alone does not carry a generation, and analysis must not acquire a runtime dependency. A sliced interval must name its own integration origin. State error and quadrature error must be reported separately. Never integrate coalesced viewport samples or reconstruct work/energy in UI. Until this separate analysis task lands, expose powers and the balance equation only, without a cumulative-work control.

## Exact references for tests, not a new runtime abstraction

Let `ω0=√(k/m)`, `β=c/(2m)` and `H(t;q,u)` be the unforced solution with `H(0)=q`, `H′(0)=u`. The following are exact solutions of the ideal equation for arbitrary initial displacement/velocity, with dimensional coefficients. Set `q=x0,u=v0` for an unforced run.

| Regime | `H(t;q,u)` | `H′(t;q,u)` |
| --- | --- | --- |
| Undamped `c=0` | `q cos(ω0 t)+(u/ω0) sin(ω0 t)` | `-q ω0 sin(ω0 t)+u cos(ω0 t)` |
| Underdamped `0<β<ω0`, `w=√(ω0²-β²)`, `B=(u+βq)/w` | `e^(-βt)[q cos(wt)+B sin(wt)]` | `e^(-βt)[u cos(wt)-(βu+ω0²q)sin(wt)/w]` |
| Critical `β=ω0`, `B=u+βq` | `(q+Bt)e^(-βt)` | `[u-βBt]e^(-βt)` |
| Overdamped `β>ω0`, `s=√(β²-ω0²)`, `r_p=-β+s`, `r_m=-β-s` | `A_p exp(r_p t)+A_m exp(r_m t)` | `r_p A_p exp(r_p t)+r_m A_m exp(r_m t)` |

For the last row, `A_p=(u-r_m q)/(r_p-r_m)`, `A_m=(r_p q-u)/(r_p-r_m)`. Both roots are negative. Root-form reference evaluators at very large damping should use `r_p=-ω0²/(β+s)` to avoid cancellation. A stable near-critical reference uses `z=(β²-ω0²)t²`, `C(z)=Σ z^n/(2n)!`, `S(z)=Σ z^n/(2n+1)!` (sums from `n=0`): `H=e^-βt[q C+(u+βq)t S]`, `H′=e^-βt[u C-(ω0²q+βu)t S]`. At `z=0` these give the critical row; for the near-critical boundary fixture below, `abs(z)<4e-7`, so terms `n=0…3` suffice well below the state error budgets. Production RK4 uses the single ODE throughout and has no regime branch. Nonoscillatory critical/overdamped motion need not have monotone displacement for arbitrary `q,u`; avoid a universal no-overshoot assertion.

For a force with `d=k-mΩ²`, `b=cΩ`, `Δ=d²+b²>0`, a particular solution and velocity are

\[
x_p(t)=\frac{F_0[d\cos(\Omega t)+b\sin(\Omega t)]}{\Delta},\qquad
v_p(t)=\frac{F_0\Omega[-d\sin(\Omega t)+b\cos(\Omega t)]}{\Delta}.
\]

The full reference is `x=xp+H(t;x0-xp(0),v0-vp(0))`, `v=vp+H′` with those same shifted initial data. This includes forced under/critical/overdamping and the constant-force case `Ω=0`, where `xp=F0/k`. At `F0=0` use `H` directly, including at `Δ=0`; do not evaluate `0/0`.

For **undamped exact resonance** `c=0, Ω=ω0`, the finite-time reference replaces the singular particular expression:

\[
x=x_0\cos(\omega_0t)+\frac{v_0}{\omega_0}\sin(\omega_0t)
 +\frac{F_0}{2m\omega_0}t\sin(\omega_0t),
\]
\[
v=-\omega_0x_0\sin(\omega_0t)+v_0\cos(\omega_0t)
 +\frac{F_0}{2m\omega_0}[\sin(\omega_0t)+\omega_0t\cos(\omega_0t)].
\]

Growth is secular, not an infinite state at a finite time. At `c>0`, steady amplitude is `F0/√Δ`, phase lag is `atan2(b,d)` for `F0>0`. The nonzero-frequency **displacement-amplitude** maximum is at `√(ω0²-2β²)` only if `β<ω0/√2`; otherwise there is no such peak. Free damped frequency is `√(ω0²-β²)`. Mean absorbed power in periodic steady state is `cΩ²(F0²/Δ)/2`, maximized at `Ω=ω0` for `c,F0>0`. These frequencies must not be conflated. Steady-state formulas alone do not meet arbitrary initial conditions.

## Numerical acceptance and boundary matrix

These are proposed budgets for the listed reference cases, not measured results or a tolerance guarantee over the parameter box. Use existing `rk4-fixed` v1, `f64`, no interpolation, time `n*h` and observations at every accepted tick. Reference computations must be independent of `derivative`/`observe`.

| Case | Exact fixture and horizon | Required check |
| --- | --- | --- |
| Zero solution | Any valid `m,k,c,Ω`; `F0=x0=v0=0` | State, derivative, energies and powers stay zero; schema remains complete. |
| Unforced family | `m=1,k=16,x0=1/4,v0=1/2,F0=0`; `c=0,2,8,10`; `0≤t≤4 s`, `h=0.005 s` | Compare **both** state components at every tick with the four exact rows: max `abs(δx)≤1e-7 m`, max `abs(δv)≤5e-7 m/s`. Critical solution is `(1/4+3t/2)e^-4t`; overdamped is `(5/12)e^-2t-(1/6)e^-8t`. |
| Order of stepping | Same four fixtures, endpoint `t=1 s`; `h=0.02,0.01,0.005 s` | Let `e_h=max(abs(δx)/(1 m),abs(δv)/(1 m/s))`. Both successive error ratios must be in `[12,22]`, approaching RK4's factor 16. A ratio is not evidence once error is at the roundoff floor (`≤1e-12`); choose a documented alternate finite endpoint/coarser grid in that case, never weaken assertions silently. |
| Resonant drive | `m=1,k=16,c=0,F0=1,Ω=4,x0=v0=0`; `0≤t≤20 s`, `h=0.005 s` | Exact `x=(t/8)sin(4t)`, `v=sin(4t)/8+(t/2)cos(4t)`; max `abs(δx)≤2e-6 m`, `abs(δv)≤1e-5 m/s`. Also integrate to `t=π/4` with steps `π/(4N)` and check `x=0,v=-π/8` with refinement; do not interpolate an event. |
| Driven transient / DC | `m=1,k=16,c=0.8,F0=0.8,Ω=0,3,4,5`, `x0=1/4,v0=1/2`; `0≤t≤10 s`, `h=0.005 s` | Full `xp+H` reference, max `abs(δx)≤1e-6 m`, `abs(δv)≤5e-6 m/s`; verify drive phase at `t=0`. |
| Conservative diagnostic | Unforced `c=0` fixture, `0≤t≤10 s`, `h=0.005 s` | Max `abs(E(t)-E(0))/E(0)≤1e-7`; refine once to establish improvement. For zero initial energy use an absolute zero check. Do not infer exact or long-term conservation. |
| Energy / power signs | Any valid finite moderate `t,x,v`, include positive/negative `v` | Check `ma+kx+cv=Fd`, `mv*a+kxv=net_power`, `net_power=drive_power-dissipated_power`, `K,U,Ddot≥0`. For each identity allow `64*f64::EPSILON*max(1 SI unit,sum of absolute term magnitudes)` in its own dimension. For `F0=0,c>0`, powers satisfy `net_power≤0`; no universal monotonicity assertion for driven `E`. |
| Work quadrature (separate analysis task) | Unforced `c=2` fixture to `4 s`; trapezoids at `h=0.01,0.005,0.0025 s` on full output | At finest grid `abs(E-E0-Wd+D)≤1e-5 J`; successive residual ratios in `[3,5]` while resolved. Demonstrate order two for quadrature, separately from order four state stepping. Independently integrate exact powers as a reference; `D=E0-E` is a comparison, not the implementation. |

For normal experiment configuration recommend `h*max(ω0,c/m,Ω)≤0.05` and confirm with refinement on the intended horizon. This is a conservative resolution guideline, **not** an error estimator or sufficiency proof. Strong damping can create separated decay scales inside the supported box; explicit RK4 needs the fast scale resolved. The model cannot validate `dt` because its API does not receive it. Configuration-level enforcement/warnings need the integration owner; no new core policy is proposed. The [proposed presets](../../docs/experiments/oscillator.md#templates-and-reproducible-starting-runs) satisfy the guideline. Respect the runtime's 100,000-sample/64 MiB limits; 12 observables make byte budget relevant before the sample cap.

Boundary tests must be explicit:

1. For each parameter accept both listed endpoints (other values default) and reject the immediately adjacent representable value outside each endpoint. Accept zero `c,F0,Ω`; reject negative values; reject zero/negative `m,k`. Test all `2^7=128` parameter-box corners at initial state and a finite short derivative/observation query; this checks finite arithmetic, not trajectory accuracy.
2. Reject `NaN,±∞,±f64::MAX` for every parameter as applicable, and all positive subnormal values for `m,k`; reject missing/unknown IDs, wrong dimension, `Hz` for `rad/s`, `cm` for `m`, and malformed typed persisted values. Failed parameter/configuration updates preserve prior state/history.
3. Reject state lengths `0,1,3`, output lengths `0,1,3`, nonfinite time/state, overflowing phase/product/energy, and nonfinite outputs. Finite state outside the **initial** intervals is permitted if outputs remain representable; do not clip resonance growth. Check finite large inputs such as `x=1e200` fail observation energy cleanly.
4. Check exact schema IDs/order/units/dimensions across all presets and `t=0`/later samples. At `F0=0`, changing valid `Ω` leaves results unchanged. Check `Ω=0,F0>0` gives constant positive force and the correct shifted equilibrium. Check both sides of criticality (`c=8(1±1e-8)` with `m=1,k=16,x0=1/4,v0=1/2,F0=0`) against the stable series above on `0≤t≤1 s`, `h=0.005 s`, with the unforced state-error budgets. Check initial acceleration changes by `-(δc)v0/m`; never snap parameters to critical damping.
5. Keep IDs/state order stable through reset, `with_parameters`, project round trip and CSV export; all output remains `simulated`. Same-build fixed-step replay is checked under declared conditions only; no cross-platform bitwise claim.

Acceptance report must record actual errors/ratios, horizon, step count, reference provenance, solver/model versions, platform/toolchain and any failures. After implementation, a reviewer distinct from its author checks dimensions, signs, initial conditions, closed forms, boundary decisions and measured convergence before a Physics Gate pass. No such execution or gate is claimed by this research task.

## Textbook sources opened 2026-12-11

- Samuel J. Ling, Jeff Sanny, William Moebs, *University Physics Volume 1*, OpenStax: [§15.1](https://openstax.org/books/university-physics-volume-1/pages/15-1-simple-harmonic-motion), equations 15.9–15.10 (Hooke oscillator and period); [§15.5](https://openstax.org/books/university-physics-volume-1/pages/15-5-damped-oscillations), equations 15.23–15.26 (linear damping). Their `b` is this contract's `c`.
- Douglas Cline, *Variational Principles in Classical Mechanics*, University of Rochester textbook, author-attributed LibreTexts edition: [§3.5](https://phys.libretexts.org/Bookshelves/Classical_Mechanics/Variational_Principles_in_Classical_Mechanics_(Cline)/03%3A_Linear_Oscillators/3.05%3A_Linearly-damped_Free_Linear_Oscillator), equations 3.25, 3.31, 3.35–3.39 (force balance, characteristic roots, all damping regimes, energy); [§3.6](https://phys.libretexts.org/Bookshelves/Classical_Mechanics/Variational_Principles_in_Classical_Mechanics_(Cline)/03%3A_Linear_Oscillators/3.06%3A_Sinusoidally-driven_linearly-damped_linear_oscillator), equations 3.55–3.65, 3.68–3.70, 3.76–3.83 (cosine forcing, particular response, distinct resonance frequencies, work and power). Cline's `Γ=c/m=2β`, driving `ω=Ω`.

The references above were opened and read, not inferred from search snippets. Initial-condition coefficients and the undamped resonant limit here follow by substitution/differentiation of the force equation. Some displayed textbook/transcription formulas and broad prose simplify monotonicity, exponential energy decay or the amplitude-peak frequency; the explicit equations and stated conditions in this contract govern the proposed tests.
