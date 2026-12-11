# Agent12 independent oscillator scientific and dispatch review

Date: 2026-12-11. Reviewer: Agent12, distinct from implementation Agent03.

**Result: PASS for the reviewed headless model physics/source and the additive project-dispatch source review. No actionable blocker or numerical-budget failure was found.** This recommendation is limited to the source identities below. Active UI implementation, rendering, application replacement/draft handling and complete scenario approval remain separate reviews. No production change or contract change is proposed.

Owner/paths: Agent12 owns this report and the optional `scripts/verification/oscillator_reference.py` evidence script. Worktree `/tmp/opencode/physica-oscillator-science`, branch `review/oscillator-science`, base `90e5c9f3b2c715fcac7e92cab4f42abd0a61fdf9`. Acceptance: independently derive/check equations, dimensions, reference initial conditions, convergence, finite arithmetic and publication boundaries; report defects without repairing production code; commit only owned evidence. Agent00 owns shared state/task/nightly updates and integration. No Cargo, installation, dependency addition or subagent was used by this reviewer.

## Reviewed source identities

The oscillator under review is implementation commit `eeb6750cce9339985f7d7cd7b34ecdf3bed325b2`. Its oscillator blob is identical at the review base and at the separately inspected integration commit. Git blob IDs identify the exact reviewed text:

| Path at review base | Git blob |
| --- | --- |
| `.planning/contracts/oscillator.md` | `c41a3ff9f32ab81d0cad407449430dc01a8c0087` |
| `crates/physica-classical/src/oscillator.rs` | `05682a725069d354c2172c9b8ff668c9dba094b3` |
| `crates/physica-classical/src/lib.rs` | `ab6afb6c9885d7a6441665fd071fe12085c977d7` |
| `crates/physica-core/src/model.rs` | `f3aecdf4101acca45845d209f6039e4d3d7e6478` |
| `crates/physica-core/src/units.rs` | `b6043e5d051cfa9d5cbd4c2c9d5aabfc040baeb3` |
| `crates/physica-core/src/observation.rs` | `366442c1afb79487fbe77e9f9ab0328edb51a64e` |
| `crates/physica-core/src/error.rs` | `b9563af2179483c98587ab2f0629434eb2302164` |
| `crates/physica-integrators/src/lib.rs` | `418faa2162676a57259d1bb1b0138a572bb1050c` |
| `crates/physica-runtime/src/session.rs` | `d4d6f31d72177edac9c30ef705cadf0ba4bc0a28` |
| `docs/experiments/oscillator.md` | `6b18bc8d24beda0f0dd3690665870302550f3409` |
| `.planning/reports/oscillator-model.md` | `4f11ad1ae5d2f2e2453a11acc75f4febe931870d` |

Also read the repository/user AGENTS instructions, `docs/PHYSICS_CONVENTIONS.md`, `.planning/contracts/experiment-catalog.md`, and `.planning/tasks/OSC-MODEL-01.md`. Runtime source was inspected for observation provenance, integer-step time and candidate-before-publication behavior; this is not a new comprehensive runtime review.

Additional scope explicitly assigned after the model review: commit `9db9e3d77462dfebb96c516036d37183812b6a41`, read using `git show` in `/tmp/opencode/physica-oscillator-integration`, without merging or modifying that worktree:

| Path at `9db9e3d` | Git blob |
| --- | --- |
| `crates/physica-project/src/lib.rs` | `13cc7e5949ee7c04d7c85164fc9ededb4fa51135` |
| `crates/physica-ui/tests/oscillator_workflow.rs` | `ab87ebc269ac185d46039c09fe5dabd1a5ea60d1` |

The model, core model-validation, integrator and runtime-session blobs at `9db9e3d` match the corresponding rows above.

## Independent physical derivation and formula checks

Newton's equation for displacement rightward from the unforced equilibrium is

`m*x'' = F0*cos(Omega*t) - c*x' - k*x`.

With `v=x'`, the implementation's `x'=v` and acceleration `(drive + damping + restoring)/m` have the correct signs. Positive `v` produces negative damping force, positive `x` negative restoring force, and the force at `t=0` is `+F0`. `Omega=0` is constant force; `F0=0` removes all frequency dependence. The assumptions and physical limits are stated in source/module metadata: inertial horizontal one-degree-of-freedom motion, point mass, ideal massless Hooke spring, linear viscous damping, constant coefficients, prescribed forcing, no stops/collisions/nonlinearity/back reaction. No material-validity or arbitrary-timestep accuracy claim is inferred from the parameter box.

Dimensional audit: `[m]=M`, `[k]=M/T^2`, `[c]=M/T`, `[F0]=ML/T^2`, `[Omega]=1/T`, `[x]=L`, `[v]=L/T`. Thus every force term has force dimension, acceleration is `L/T^2`, energies are `ML^2/T^2`, and powers are `ML^2/T^3`. All seven parameter metadata entries and all twelve observable entries have the contract's exact dimensions and canonical strings (`N/m`, `N*s/m`, `rad/s`, `m/s^2`, `J`, `W`). SI angle is dimensionless; the explicit `rad/s` string correctly prevents silent interpretation as Hz. Stable state order is `[position_x,velocity_x]`, not momentum. The model emits `position_y=0` with length dimension, consistent with a horizontal schematic.

For the free motion, define `omega0^2=k/m`, `beta=c/(2*m)`. The characteristic equation is `r^2+2*beta*r+omega0^2=0`. The four contract/source test references follow from its roots:

- Undamped: `q*cos(omega0*t)+(u/omega0)*sin(omega0*t)`, with derivative `-omega0*q*sin+u*cos`.
- Underdamped: write `x=exp(-beta*t)*(q*cos(w*t)+B*sin(w*t))`, `w^2=omega0^2-beta^2`. Enforcing `v(0)=u` gives `B=(u+beta*q)/w`; differentiation gives exactly the source's `u*cos-(beta*u+omega0^2*q)*sin/w` velocity bracket.
- Critical: the repeated root gives `x=(q+B*t)*exp(-beta*t)`, `B=u+beta*q`, and `v=(u-beta*B*t)*exp(-beta*t)`.
- Overdamped: `rp=-beta+s`, `rm=-beta-s`, `s^2=beta^2-omega0^2`. The source's rationalized `rp=-omega0^2/(beta+s)` is algebraically equal and avoids subtractive cancellation. Its coefficients satisfy both `Ap+Am=q` and `rp*Ap+rm*Am=u`. For the fixture, the roots are `-2,-8`, coefficients `5/12,-1/6`; for critical damping the fixture is `(1/4+3*t/2)*exp(-4*t)` with derivative `(1/2-6*t)*exp(-4*t)`. Nonzero initial velocity can cause an initial outward motion/crossing; no universal monotone-displacement assertion is present.

Near criticality, set `delta=beta^2-omega0^2`, `z=delta*t^2`, `C=sum(z^n/(2n)!)`, `S=sum(z^n/(2n+1)!)`. Then `dC/dt=delta*t*S`, `d(t*S)/dt=C`. Differentiating `exp(-beta*t)*(q*C+(u+beta*q)*t*S)` yields the test's velocity `exp(-beta*t)*(u*C-(omega0^2*q+beta*u)*t*S)`. At `delta=0` this is the critical solution. For `|z|<4e-7`, the first omitted C term is at most `6.35e-31`, so the four retained terms are adequate for these fixtures. Production has no damping-regime branch or parameter snapping; `c=8*(1±1e-8)` remains distinct in its initial acceleration.

For forcing, use an independently substituted ansatz `xp=A*cos(Omega*t)+B*sin(Omega*t)`. With `d=k-m*Omega^2`, `b=c*Omega`, substitution gives `d*A+b*B=F0`, `-b*A+d*B=0`; hence `A=F0*d/(d^2+b^2)`, `B=F0*b/(d^2+b^2)`. Differentiating gives the stated velocity. The homogeneous initial data must be `q=x0-A`, `u=v0-Omega*B`; both shifts are present in the source references. This covers forced under/critical/overdamped transients. For DC, `A=F0/k`, `B=0`, and the equilibrium shift is correct while the reported spring potential remains `k*x^2/2` relative to the unforced equilibrium.

At undamped resonance, the zero-initial-condition response can instead be derived from the impulse-response convolution

`(F0/(m*omega0))*integral_0^t sin(omega0*(t-s))*cos(omega0*s) ds`

`= F0*t*sin(omega0*t)/(2*m*omega0)`.

Its derivative is `F0*(sin(omega0*t)+omega0*t*cos(omega0*t))/(2*m*omega0)`. Adding the arbitrary-initial-condition homogeneous solution gives the contract/source formulas, without a singular steady-state denominator. For `m=1,k=16,F0=1,x0=v0=0`, at `t=pi/4` these give `x=0`, `v=-pi/8`. The response grows secularly, with no finite-time infinite state. The `F0=0` reference path avoids `0/0` at resonance.

Energy follows by multiplying Newton's equation by `v`:

`d(m*v^2/2+k*x^2/2)/dt = drive_force*v - c*v^2`.

The source's `damping_force=-c*v`, `dissipated_power=-damping_force*v`, `drive_power=drive_force*v`, `net_power=drive_power-dissipated_power` match this identity for either velocity sign. Potential is unshifted under DC force. The damper removes mechanical energy, whereas driving can supply or recover it. The documentation correctly avoids universal instantaneous exponential energy decay, exact RK4 energy conservation, or a symplecticity claim.

The documented resonance-frequency distinctions also check algebraically. Minimizing `Delta=(k-m*Omega^2)^2+c^2*Omega^2` gives a nonzero displacement-amplitude peak only when `Omega^2=k/m-c^2/(2*m^2)>0`. Maximizing mean absorbed power `c*F0^2*Omega^2/(2*Delta)` gives `Omega^2=k/m` for positive damping/drive. The free damped frequency is `sqrt(k/m-c^2/(4*m^2))`. These are correctly distinguished in the contract/experiment text.

These checks derive the formulas from the stated ideal equation. The cited OpenStax/Cline source identities were inspected in repository documentation; this reviewer did not reopen those web pages or independently attest the author's historical access claims.

## Independent executable evidence

Run [the reviewer oracle](../../scripts/verification/oscillator_reference.py) with:

```sh
python3 -u scripts/verification/oscillator_reference.py
```

Observed environment: CPython `3.14.10`, Linux `aarch64`. All numerical output is **simulated**. There is no RNG. The Python binary64 calculations emulate the audited arithmetic for oscillator v1 / `rk4-fixed` v1; they do not load a Rust binary or establish cross-platform bit equality.

The independent reference uses `z=(x/(1 m),v/(1 m/s),cos(Omega*t),sin(Omega*t))`, `tau=t/(1 s)`, and the constant numerical SI matrix

```text
dz/dtau = A*z,    z(0)=(x0,v0,1,0)

A = [   0       1       0         0     ]
    [ -k/m    -c/m     F0/m       0     ]
    [   0       0       0       -Omega  ]
    [   0       0     Omega       0     ]
```

Here the matrix coefficients are numerical values in the declared canonical coordinate units. `exp(A*tau)` is computed with 75-digit Decimal arithmetic, scaling until the numerical infinity norm is at most 1/4, a Taylor series cutoff below `1e-70`, then squaring. This has no resonance/DC/damping branch and does not use the author's closed forms. A high precision propagator generates every sample; a separate direct exponential at the endpoint checks accumulation. The maximum observed propagator/direct discrepancy was `4.9337e-70`. A Taylor correction accounts for the difference between exact `n*binary64(h)` and the actual once-rounded binary64 `n*h` query time.

The script extracts only the author's `homogeneous`/`exact` Python function definitions from the fixed implementation report as **subjects** of comparison. I inspected their algebraic correspondence to Rust `homogeneous`, `exact`, `near_critical_exact`, and the explicit Rust resonance closure. Across the acceptance fixtures, closed-form discrepancies from the independent matrix reference were at most `3.382387e-16 m` and `2.117222e-15 m/s`. The reference check includes initial and subsequent samples; no formula result is used to generate the oracle trajectory. Thirty additional reviewer-selected queries vary mass, stiffness and initial conditions, include nonzero-initial-condition resonance, critical forced/DC motion, strong overdamping and finite negative time; maxima were `[9.660919e-17 m,9.842455e-16 m/s]`.

The following RK4 errors are **reviewer-run Python arithmetic against the independent matrix reference**, not independently rerun Rust tests. Unless stated otherwise `m=1,k=16,x0=0.25,v0=0.5`. Both state components were checked at every tick including `t=0`.

| Unforced c (N*s/m), T=4 s, h=0.005 s, 800 steps | max abs dx (m) | max abs dv (m/s) |
| ---: | ---: | ---: |
| 0 | `5.460203e-9` | `2.342980e-8` |
| 2 | `6.218470e-10` | `2.341471e-9` |
| 8 | `6.489693e-10` | `3.327065e-9` |
| 10 | `1.345556e-9` | `1.080535e-8` |

All meet the original `[1e-7 m,5e-7 m/s]` budgets. Both near-critical cases at `T=1 s,h=0.005 s`, 200 steps, have maxima approximately `[6.489692e-10 m,3.327065e-9 m/s]`; their series discrepancies from the matrix result are below `1.74e-16` in the respective SI component units.

For endpoint order, `T=1 s`, steps 50/100/200, `h=0.02/0.01/0.005 s`, normalized error `max(|dx|/(1 m),|dv|/(1 m/s))`:

| Unforced c | coarse error | middle error | fine error | coarse/middle; middle/fine |
| ---: | ---: | ---: | ---: | --- |
| 0 | `1.444973e-6` | `8.924032e-8` | `5.541671e-9` | `16.191925; 16.103505` |
| 2 | `1.542989e-7` | `9.654474e-9` | `6.034804e-10` | `15.982117; 15.997991` |
| 8 | `5.614370e-8` | `3.312746e-9` | `2.011355e-10` | `16.947783; 16.470222` |
| 10 | `1.736049e-8` | `9.998669e-10` | `5.997110e-11` | `17.362801; 16.672479` |

Every error remains above the contract's `1e-12` floor; all ratios satisfy `[12,22]`. No assertion, endpoint or budget was weakened.

| Forced transient/DC, F0=0.8 N, T=10 s, h=0.005 s, 2000 steps | max abs dx (m) | max abs dv (m/s) |
| --- | ---: | ---: |
| c=0.8, Omega=0 | `1.207832e-9` | `4.857542e-9` |
| c=0.8, Omega=3 | `1.123285e-9` | `4.351931e-9` |
| c=0.8, Omega=4 | `3.118343e-9` | `1.268518e-8` |
| c=0.8, Omega=5 | `2.395679e-9` | `9.668506e-9` |
| c=0, Omega=0 | `1.253325e-8` | `4.816020e-8` |
| c=0, Omega=3 | `1.009161e-8` | `3.944450e-8` |
| c=8, Omega=0 | `5.705192e-10` | `2.916099e-9` |
| c=8, Omega=3 | `5.466178e-10` | `2.774632e-9` |
| c=10, Omega=0 | `1.211409e-9` | `9.725630e-9` |
| c=10, Omega=3 | `1.191773e-9` | `9.564840e-9` |

All satisfy the unchanged forced budgets `[1e-6 m,5e-6 m/s]`, including arbitrary-initial-condition transients and DC forcing.

At undamped resonance `F0=1,Omega=4,x0=v0=0`, `T=20 s,h=0.005 s`, 4000 steps, maxima are `[1.290177e-7 m,5.250735e-7 m/s]`, within `[2e-6,1e-5]`. At `T=pi/4`, step counts 16/32/64 give normalized endpoint errors `[1.258445e-5,7.577102e-7,4.629410e-8]`, ratios `16.608526,16.367318`. No event interpolation is involved. The independent exponential at the binary64 representation of `pi/4` gives `[1.202294e-17 m,-0.39269908169872414 m/s]`, consistent with `[0,-pi/8]` at that represented time.

For the unforced conservative fixture through `T=10 s`, energy computed independently as a Decimal quadratic form on the binary64 RK4 states gives maximum relative drifts `1.777684672e-9` at `h=0.005` (2000 steps) and `5.556188273e-11` at `h=0.0025` (4000 steps). This supports finite-horizon improvement, not exact/long-term conservation. The small difference from Rust's reported energy drift reflects arithmetic/energy-evaluation rounding, far below the `1e-7` coarse budget.

## Arithmetic, boundaries and atomicity

Inspected oscillator production lines 73–99, 106–129, 142–186, 190–228 and core `ModelMetadata::validate_parameters` / state/time validators. Findings:

- `new` and `with_parameters` both use the target's metadata validation; external sets must contain exactly all seven known IDs, finite values, exact dimensions/units and inclusive supported ranges. The immutable typed cache is populated only after validation. The public parameter struct's unvalidated nature is explicitly documented. Bounds exclude zero/negative/subnormal mass and stiffness. Core candidate updates assign only after validation. The author tests cover adjacent representable outside values at both entry points, nonfinite/extreme values, missing/unknown IDs and malformed typed values; lead-reported Rust execution is distinguished below.
- Time and the two finite state entries are validated before use. Derivative output length must be two. Active phase multiplication is checked before cosine; zero drive avoids irrelevant phase overflow. Finite negative-time direct queries are permitted. Every damping/restoring product, force sum and acceleration is checked before return. Conservative rejection when an intermediate overflows is part of the contract, even if a rearranged expression could cancel or rescale it.
- Derivative publication is a single `copy_from_slice` after all possible fallible operations. Thus a failing call leaves the caller's buffer untouched. Observation construction occurs only after all twelve computed values pass finite checks; no partial vector is returned. These are source control-flow conclusions, not claims that Python exercised Rust buffers. `with_parameters(&self,...)` constructs a replacement and does not mutate the original model.
- Energy uses `(sqrt(coefficient/2)*component)^2`, avoiding premature `component*component` overflow when coefficient is small. Reviewer arithmetic with `m=k=0.1,x=v=3e154` returned K/U/E of `[4.5e307,4.5e307,9e307]`; the component relative error against the Decimal quadratic form was `1.733129e-16`. The source checks component energies and their sum, plus all three power channels. Energy/power can fail while the derivative remains finite; that correctly makes observation fail rather than silently drop a channel.
- All 128 parameter-box corners had finite initial observations and finite short-step observations at `h=0.0001 s` in the reviewer arithmetic check. Independent one-step errors were at most `[2.556835e-12 m,4.982610e-10 m/s]`; these measurements are not a trajectory-accuracy guarantee over the box. Reviewer arithmetic also rejected examples of energy, damping-power, active-phase and total-force overflow. Initial bounds are not applied to evolving state, so large finite resonance displacement is not clipped.
- For 108 reviewer-selected signed state/time/coefficient combinations, Decimal evaluation of force balance, kinetic/potential definitions, the energy derivative and power definitions produced maximum residual divided by `max(1 SI unit,sum absolute terms)` of `4.475866e-16`, below `64*EPSILON`. K/U/dissipated power were nonnegative. These checks use rounded published force/acceleration values as inputs to independent higher precision polynomial identities.
- Runtime inspection confirms `DataProvenance::Simulated` is attached when `Observable` vectors become `ObservationSample`, integer-tick times are used, and observation success/budget checks precede a step's state publication. Model-level provenance documentation correctly reflects the core types. No hidden work accumulator or UI/runtime dependency was introduced into the model.

Strong damping can separate decay scales (`c/m` up to 200 s^-1), and supported values do not make an arbitrary RK4 step accurate or stable. The documented guideline and refinement requirement are appropriate; production model APIs have no `dt` argument to enforce a configuration policy. Subnormal underflow, relative accuracy at cancellation/representability edges and enormous finite phase accuracy are not certified. These are stated scope limitations, not newly found regressions.

## Additive project-dispatch review at 9db9e3d

**No blocker found.** I read both the `crates/physica-project/src/lib.rs` diff and the exact resulting source, plus all of `crates/physica-ui/tests/oscillator_workflow.rs` at the fixed commit/hash above.

`from_json_supported` (line 93) first uses shared `decode_project`, then filters supported metadata by **both exact ID and exact version**. Zero matches returns an unsupported-model error; a second exact match returns an ambiguity error rather than depending on registry order. It invokes the same `project.validate(metadata)` as the existing single-model API before returning a DTO. No parameter interpretation occurs before selecting the exact schema, and no model is constructed in the project crate.

`decode_project` (line 114) preserves the 8 MiB byte limit and default serde_json recursion guard. The unchanged `PhysicaProject`/`ParameterValue` `deny_unknown_fields` attributes remain effective. `PhysicaProject::validate` still checks format, schema v1, bounded textual fields, exact model identity/version, finite positive timestep, `None` or a positive `Some(max_steps)`, simulated provenance, and complete typed canonical parameter validation. Consequently switching IDs cannot reinterpret pendulum parameters as oscillator parameters; incompatible units such as Hz/cm, missing/unknown IDs, nonfinite/out-of-range values and mismatched dimensions still fail.

`load_supported` (line 218) shares `read_project` (line 222) with `load`; the bounded `take(MAX_PROJECT_BYTES+1)` read and over-limit rejection are retained. This refactoring does not weaken the old APIs. The new APIs return fresh values or errors and receive no runtime/app state to mutate. Preserving current UI path/draft/run when a load fails remains the caller's responsibility and was not signed off here.

Added project tests exercise pendulum/oscillator dispatch, missing supported schemas, unavailable versions, ambiguity, unknown fields, format/schema/provenance/timestep/step-limit rejection, malformed oscillator parameter unit/dimension/value fields, missing parameters, cross-model parameter rejection, and exact/over-size limits through memory and file entry points. These tests are author/integration-owner evidence; this reviewer inspected but did not execute them.

The workflow test `every_oscillator_preset_round_trips_and_exports_its_full_completed_worker_recording` (line 42) supplies all three approved parameter sets and horizons, saves/reopens through supported-model dispatch, reconstructs via validated parameters, and steps a worker while intentionally leaving preview snapshots undrained. It compares retained samples with a synchronous session of the same model/solver/build, checks expected 2001/2001/4001 samples, integer timestamps, simulated provenance, solver/model identities, finite twelve-channel observations, power/position units, complete CSV row count and expected per-channel counts. The comparison establishes recording/replay pipeline consistency under those conditions; it is not an independent physical reference solution. The second test (line 181) checks rejected parameter and NaN-timestep reconfiguration preserve recorded samples, parameters, generation, timestep and `max_steps=None`; reset restores the initial sample and advances the generation. `Some(steps)` is exercised by the completed full-horizon recordings. Neither test reviews the active application scene/controls/file-worker implementation.

## Execution record and limitations

Reviewer commands actually executed, with repeated metadata queries consolidated:

```text
git status --short --branch
git log -3 --oneline
git rev-parse HEAD eeb6750
git show --stat --oneline eeb6750
git ls-tree HEAD <reviewed source paths listed above>
git ls-tree eeb6750 crates/physica-classical/src/oscillator.rs
python3 --version
uname -sm
python3 -u scripts/verification/oscillator_reference.py
git show 9db9e3d -- crates/physica-project/src/lib.rs
git show 9db9e3d:crates/physica-project/src/lib.rs
git show 9db9e3d:crates/physica-ui/tests/oscillator_workflow.rs
git ls-tree 9db9e3d <dispatch and matching dependency source paths listed above>
git diff --check
```

The Python command passed twice: the first completed the contract-fixture review; a second run after adding the thirty varied-mass/initial-condition queries passed with the final script. File and symbol reads used the harness read/search tools; line-index queries used `git show ... | rg -n ...`. Git staging/whitespace/status checks and the final evidence commit are administrative operations, not numerical tests. The placeholder path lists above summarize the recorded `git ls-tree` argument groups; all exact resulting blob IDs needed to reproduce the review are recorded in the tables.

**Externally supplied execution evidence, not reviewer-run tests:** Agent00 reported serialized `cargo test -p physica-classical --locked -j 2 -- --nocapture` passing all 38 package tests, including 22 oscillator tests, on aarch64 / Rust `1.100.1`. Reported unforced maxima were `dx<=5.47e-9 m,dv<=2.35e-8 m/s`, endpoint ratios approximately `15.98..17.36`, resonant maxima `[1.290177e-7,5.250735e-7]` at `T=20,h=0.005`, resonant endpoint ratios `16.61/16.37`, and energy drifts `1.777685e-9/5.556213e-11`. The lead subsequently reported all 25 project tests, the two full-horizon project/worker/CSV workflow tests, and classical/project all-target Clippy with `-D warnings` passing. This reviewer did not rerun Cargo or independently inspect raw execution logs. These are execution results for implementer/integration-owner-authored tests; the separate derivation, source inspection and matrix-oracle evidence above are the independent scientific review.

No production code, UI implementation, shared contract, manifest, lockfile, state/task/nightly file or dependency was changed. No actual persisted-file, CSV, worker or Rust buffer operation was executed by the reviewer. Formatting, workspace tests, workspace Clippy, active UI correctness and final scenario integration remain Agent00's/assigned reviewers' responsibilities. There is no claim of uniform parameter-box accuracy, stiff-system safety, long-term/exact energy conservation, independent cumulative-work quadrature validation, cross-platform replay or complete UI/scenario approval.
