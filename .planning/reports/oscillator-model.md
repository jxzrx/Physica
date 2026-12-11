# OSC-MODEL-01 — Agent03 implementation handoff

Status: headless implementation and implementer-authored tests ready for Agent00's serialized Rust checks and Agent12's independent review. No Physics Gate pass or independent verification is claimed. Date: 2026-12-11. Base: `70ce9400cac3953644ad1aefb59ffb345bda6689`; task branch `task/oscillator-model-01`, isolated worktree `/tmp/opencode/physica-oscillator-model-01`.

## Ownership and delivered behavior

Only these owned paths changed:

- `crates/physica-classical/src/oscillator.rs`: the single model, typed parameters, metadata, finite boundaries and 22 tests.
- `crates/physica-classical/src/lib.rs`: module and public reexports.
- `docs/experiments/oscillator.md`: implementation status, API/boundaries, verification limits; retains the template/scene specification for integration.
- `.planning/reports/oscillator-model.md`: this report and executable Python numerical evidence.

Model ID `classical.spring-oscillator`, version 1, title `Spring oscillator`; stable state `[position_x,velocity_x]`, SI `[m,m/s]`. Parameter fields are `mass_kg`, `spring_constant_n_m`, `damping_coefficient_n_s_m`, `drive_amplitude_n`, `drive_angular_frequency_rad_s`, `initial_position_m`, `initial_velocity_m_s`. `Default` supplies the approved harmonic parameter values. `new(parameters) -> Result<Self>`, `parameters_typed()` and the existing `OdeModel` API are available. All seven external values, exact canonical units, dimensions and inclusive bounds are validated; replacement construction preserves the original model on error.

The equation is `x'=v`, `v'=(F0*cos(Omega*t)-c*v-k*x)/m`. Displacement is positive right from unforced equilibrium; drive phase and initial conditions refer to t=0. Mass and stiffness are positive; damping and drive magnitude/frequency are nonnegative. Omega is rad/s; Omega=0 means constant positive force. Assumptions: one horizontal translational degree of freedom, inertial frame, point mass, massless ideal Hooke spring, linear viscous damping, constant coefficients, support cancelling weight and prescribed force without back reaction. No collisions, stops, dry friction, spring mass, nonlinear elasticity or relativistic corrections. The supported input box is educational, not an empirical material domain.

Mechanical energy is `E=m*v²/2+k*x²/2`, potential zero at unforced equilibrium even for DC force. `E'=Fd*v-c*v²`; damping force is `-c*v`, dissipated power is nonnegative, and drive/net powers may have either sign. Twelve observations match the approved order, labels, SI units and dimensions. No hidden state, numerical solver, accumulated work, runtime, project, UI or rendering dependency was added. Observations are simulated; the enclosing core `ObservationSample`, owned by the caller/runtime, carries provenance because `Observable` has no such field.

Finite evolved states are not clipped to authored initial bounds. Active drive phase overflow, force products/sums, acceleration and nonfinite observations return contextual errors. Zero drive skips phase arithmetic even at finite times where Omega*t would overflow. Derivative output is copied only after all checks; observation values are checked before constructing the returned vector. Energies scale before squaring to accept representable results such as m=k=0.1 and x=v=3e154. Floating-point rounding/underflow and huge finite phase accuracy are not certified.

## Authored acceptance checks (Rust execution pending)

The 22 tests include exact metadata/state/observation schema across the three presets; accepted inclusive endpoints and immediately adjacent rejected values at both constructor/update boundaries; NaN, infinities and ±MAX in every parameter; zero/negative/subnormal mass and stiffness; missing/unknown IDs; wrong dimensions and canonical units including Hz and cm; rejected-update preservation; all 128 parameter-box corners at initial state and a 0.0001 s RK4 query; nonfinite/malformed time/state/output; atomic derivative failure; phase/force/sum/acceleration/energy/power overflow; finite evolved states outside initial ranges; zero solutions; force/energy/power signs and identities; shifted DC equilibrium with unshifted potential zero; four unforced closed forms; both near-critical sides with a stable series and no coefficient snapping; forced transients/DC in all damping regimes; resonance over 20 s and at the exact pi/4 endpoint; finite-horizon conservative energy drift/refinement; and same-build reset replay.

Malformed typed `ParameterSet` values are created through deliberately foreign metadata, exercising the model's boundary without adding a JSON dependency. Actual persisted-file parsing, runtime history preservation, project round trips, CSV/provenance integration and UI scenarios belong to Agent00/Agent07. Cumulative work quadrature is a separate analysis task and is absent from this model. Tests do not claim cross-platform replay, exact RK4 energy conservation, stiffness safety, or a uniform tolerance over the parameter box.

Reference evaluators use characteristic roots, exponential/trigonometric homogeneous solutions, the cosine particular solution plus the initial-condition transient, the secular undamped resonant solution, and a near-critical C/S series. They do not call production derivative/observe. Provenance is the approved contract's equations and cited sources: OpenStax *University Physics Volume 1* §§15.1/15.5; Cline *Variational Principles in Classical Mechanics* §§3.5–3.6, especially 3.25, 3.31, 3.35–3.39, 3.55–3.65 and 3.76–3.83. Their source URLs are retained in model metadata and experiment documentation. Implementer-authored reference code is not a substitute for Agent12's dimensional/analytical review.

## Actual execution and limits

Executed: `rustfmt --edition 2024 crates/physica-classical/src/oscillator.rs`; `rustfmt --edition 2024 --config skip_children=true crates/physica-classical/src/lib.rs`; individual-file rustfmt checks; `git diff --check`; Python standard-library numerical calculations reproduced by the block below. No Cargo command, build, install or subagent was run. Rust compilation, all 22 Rust tests, package/workspace tests and Clippy remain **not run by Agent03**, per the lead's serialization instruction. The integrator was read, not edited. No manifest, dependency, shared contract, task/state/nightly file or unowned code changed.

Environment observed: aarch64 Linux `7.3.6-47-omarchy`, CPython `3.14.10`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, `rustfmt 1.11.0-stable (20ddd01716 2026-11-25)`. Python emulates classical fixed-step RK4 v1 with binary64 and t=n*h; this does not execute the Rust model or establish agreement between Python and Rust binaries. All numerical data below are simulated. No RNG is involved. The Rust tests explicitly check solver ID `rk4-fixed`, version `1`, and print measured errors when run with `--nocapture`.

Agent00's required serialized checks:

```sh
cargo test -p physica-classical --locked -j 2
cargo test -p physica-classical --locked -j 2 oscillator::tests -- --nocapture
cargo clippy -p physica-classical --all-targets --locked -j 2 -- -D warnings
```

The second command is optional when numerical output has already been captured from the first run. Agent00 also owns workspace formatting/tests/Clippy and pre/post-integration checks. Agent12 must review equations, dimensions, initial conditions, near-critical references, boundaries and measured Rust convergence before approval.

## Preliminary Python measurements (not Rust test results)

No approved budget required weakening or an alternate grid. Both components are compared at every tick, including t=0. Unless stated otherwise m=1 kg, k=16 N/m, x0=0.25 m, v0=0.5 m/s.

| Unforced c (N*s/m) | T / h / steps | max abs dx (m) | max abs dv (m/s) |
| ---: | --- | ---: | ---: |
| 0 | 4 / 0.005 / 800 | 5.460203e-9 | 2.342980e-8 |
| 2 | 4 / 0.005 / 800 | 6.218470e-10 | 2.341471e-9 |
| 8 | 4 / 0.005 / 800 | 6.489693e-10 | 3.327065e-9 |
| 10 | 4 / 0.005 / 800 | 1.345556e-9 | 1.080535e-8 |

The unchanged unforced budgets are 1e-7 m and 5e-7 m/s. At c=8*(1-1e-8) and c=8*(1+1e-8), T=1 s, h=0.005 s, 200 steps, stable-series maximum errors are respectively approximately `[6.489692e-10,3.327065e-9]` and `[6.489692e-10,3.327065e-9]` in m,m/s.

| Unforced c | e(0.02) at T=1, 50 steps | e(0.01), 100 steps | e(0.005), 200 steps | successive ratios |
| ---: | ---: | ---: | ---: | --- |
| 0 | 1.444973e-6 | 8.924032e-8 | 5.541671e-9 | 16.191925, 16.103505 |
| 2 | 1.542989e-7 | 9.654474e-9 | 6.034804e-10 | 15.982117, 15.997990 |
| 8 | 5.614370e-8 | 3.312746e-9 | 2.011355e-10 | 16.947783, 16.470222 |
| 10 | 1.736049e-8 | 9.998669e-10 | 5.997111e-11 | 17.362800, 16.672476 |

Here e=max(abs(dx)/(1 m),abs(dv)/(1 m/s)); every error is above 1e-12 and both ratios lie in the unchanged [12,22] band.

| Forced transient/DC: c=0.8, F0=0.8 N, T=10 s, h=0.005 s, 2000 steps; Omega rad/s | max abs dx (m) | max abs dv (m/s) |
| ---: | ---: | ---: |
| 0 | 1.207832e-9 | 4.857542e-9 |
| 3 | 1.123285e-9 | 4.351931e-9 |
| 4 | 3.118343e-9 | 1.268518e-8 |
| 5 | 2.395679e-9 | 9.668506e-9 |

The unchanged forced budgets are 1e-6 m and 5e-6 m/s. Additional c=0,8,10 forced/DC cases at Omega=0,3 are also asserted by the reproducible Python block and Rust tests.

For undamped resonance with F0=1 N, Omega=4 rad/s, x0=v0=0, T=20 s, h=0.005 s, 4000 steps, Python maxima are `[1.290177e-7 m,5.250735e-7 m/s]`, within the unchanged `[2e-6,1e-5]` budgets. At T=pi/4, steps pi/(4N), N=16,32,64, endpoint errors relative to x=0,v=-pi/8 are `[1.258445e-5,7.577102e-7,4.629410e-8]`; ratios are 16.608526 and 16.367318. There is no event interpolation.

Conservative unforced c=0, T=10 s relative energy drift maxima are `1.777685e-9` at h=0.005 (2000 steps) and `5.556196e-11` at h=0.0025 (4000 steps), versus the unchanged 1e-7 coarse budget. This measures numerical drift over this horizon, not exact or long-term conservation. Energy/power identities and input/output boundary tests await Rust execution.

## Reproducible Python numerical oracle

Run the following standard-library block directly, or extract the only Python block in this report and execute it. It is authored independently of the Rust production implementation, using the same approved physical equation and analytical references; it is not independent reviewer evidence. It asserts the fixed contract budgets and prints all measured errors/ratios. The Rust binary is never loaded.

```python
import math


def rhs(p, t, y):
    m, k, c, force, omega, _, _ = p
    return y[1], (force * math.cos(omega * t) - c * y[1] - k * y[0]) / m


def step(p, t, y, h):
    a = rhs(p, t, y)
    b = rhs(p, t + h / 2, [y[j] + h * a[j] / 2 for j in range(2)])
    c = rhs(p, t + h / 2, [y[j] + h * b[j] / 2 for j in range(2)])
    d = rhs(p, t + h, [y[j] + h * c[j] for j in range(2)])
    return [y[j] + h * (a[j] + 2 * b[j] + 2 * c[j] + d[j]) / 6 for j in range(2)]


def homogeneous(p, t, q, u, series=False):
    m, k, c, *_ = p
    omega_sq, beta = k / m, c / (2 * m)
    if series:
        z = (beta * beta - omega_sq) * t * t
        assert abs(z) < 4e-7
        C = sum(z**n / math.factorial(2 * n) for n in range(4))
        S = sum(z**n / math.factorial(2 * n + 1) for n in range(4))
        return (math.exp(-beta * t) * (q * C + (u + beta * q) * t * S),
                math.exp(-beta * t) * (u * C - (omega_sq * q + beta * u) * t * S))
    if c == 0:
        w = math.sqrt(omega_sq)
        return (q * math.cos(w * t) + u / w * math.sin(w * t),
                -q * w * math.sin(w * t) + u * math.cos(w * t))
    if beta * beta < omega_sq:
        w = math.sqrt(omega_sq - beta * beta)
        return (math.exp(-beta * t) * (q * math.cos(w * t) + (u + beta * q) * math.sin(w * t) / w),
                math.exp(-beta * t) * (u * math.cos(w * t) - (beta * u + omega_sq * q) * math.sin(w * t) / w))
    if beta * beta == omega_sq:
        B = u + beta * q
        return (q + B * t) * math.exp(-beta * t), (u - beta * B * t) * math.exp(-beta * t)
    s = math.sqrt(beta * beta - omega_sq)
    rp, rm = -omega_sq / (beta + s), -beta - s
    ap, am = (u - rm * q) / (rp - rm), (rp * q - u) / (rp - rm)
    return (ap * math.exp(rp * t) + am * math.exp(rm * t),
            rp * ap * math.exp(rp * t) + rm * am * math.exp(rm * t))


def exact(p, t, series=False):
    m, k, c, force, omega, x0, v0 = p
    if force == 0:
        return homogeneous(p, t, x0, v0, series)
    if c == 0 and omega * omega == k / m:
        co, si, A = math.cos(omega * t), math.sin(omega * t), force / (2 * m * omega)
        return (x0 * co + v0 / omega * si + A * t * si,
                -x0 * omega * si + v0 * co + A * (si + omega * t * co))
    d, b = k - m * omega * omega, c * omega
    delta = d * d + b * b
    xp = force * (d * math.cos(omega * t) + b * math.sin(omega * t)) / delta
    vp = force * omega * (-d * math.sin(omega * t) + b * math.cos(omega * t)) / delta
    h = homogeneous(p, t, x0 - force * d / delta, v0 - force * omega * b / delta)
    return xp + h[0], vp + h[1]


def run(p, h, n, series=False):
    y, maximum, drift = list(p[-2:]), [0.0, 0.0], 0.0
    E0 = p[0] * y[1]**2 / 2 + p[1] * y[0]**2 / 2
    for i in range(n + 1):
        reference = exact(p, i * h, series)
        maximum = [max(maximum[j], abs(y[j] - reference[j])) for j in range(2)]
        if E0:
            E = p[0] * y[1]**2 / 2 + p[1] * y[0]**2 / 2
            drift = max(drift, abs(E - E0) / E0)
        if i < n:
            y = step(p, i * h, y, h)
    endpoint = max(abs(y[j] - exact(p, n * h, series)[j]) for j in range(2))
    return maximum, endpoint, drift


def budgets(errors, limits):
    assert all(math.isfinite(e) and e <= limit for e, limit in zip(errors, limits)), (errors, limits)


def ratios(errors):
    assert min(errors) > 1e-12, errors
    result = [errors[i] / errors[i + 1] for i in range(2)]
    assert all(12 <= ratio <= 22 for ratio in result), result
    return result


for c in [0, 2, 8, 10]:
    p = (1, 16, c, 0, 0, .25, .5)
    maximum = run(p, .005, 800)[0]
    budgets(maximum, [1e-7, 5e-7])
    errors = [run(p, h, round(1 / h))[1] for h in [.02, .01, .005]]
    print('unforced', c, 'maximum', maximum, 'T=1 errors', errors, 'ratios', ratios(errors))
for c in [8 * (1 - 1e-8), 8 * (1 + 1e-8)]:
    maximum = run((1, 16, c, 0, 0, .25, .5), .005, 200, True)[0]
    budgets(maximum, [1e-7, 5e-7])
    print('near-critical', repr(c), 'maximum', maximum)
for c, omega in [(0.8, 0), (0.8, 3), (0.8, 4), (0.8, 5), (0, 0), (0, 3), (8, 0), (8, 3), (10, 0), (10, 3)]:
    maximum = run((1, 16, c, .8, omega, .25, .5), .005, 2000)[0]
    budgets(maximum, [1e-6, 5e-6])
    print('forced', c, omega, 'maximum', maximum)
p = (1, 16, 0, 1, 4, 0, 0)
maximum = run(p, .005, 4000)[0]
budgets(maximum, [2e-6, 1e-5])
print('resonance T=20 maximum', maximum)
errors = [run(p, math.pi / (4 * n), n)[1] for n in [16, 32, 64]]
print('resonance T=pi/4 errors', errors, 'ratios', ratios(errors))
drifts = [run((1, 16, 0, 0, 0, .25, .5), h, n)[2] for h, n in [(.005, 2000), (.0025, 4000)]]
assert drifts[0] <= 1e-7 and drifts[1] < drifts[0], drifts
print('energy T=10 drifts', drifts)
```
