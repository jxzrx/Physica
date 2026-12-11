#!/usr/bin/env python3
"""Independent Agent12 oscillator reference review; standard library only.

Run from any directory with Python 3.11+:
    python3 scripts/verification/oscillator_reference.py

All numbers are simulated. This does NOT execute the Rust model or Rust tests.
The reference is a 75-digit Decimal matrix exponential, with no damping-regime,
DC, or resonance branch. Implementer closed forms are subjects of comparison,
loaded from the implementation report, rather than used as the oracle.
Binary64 RHS/RK4/observable arithmetic is transcribed from the inspected Rust
source for a separate numerical-method check. Rust boundary/atomicity behavior
is reviewed in source and covered by the integration owner's reported tests.
"""

import ast
import itertools
import math
from decimal import Decimal, getcontext
from pathlib import Path
import platform
import sys


getcontext().prec = 75
ZERO = Decimal(0)
ONE = Decimal(1)
ROOT = Path(__file__).resolve().parents[2]
SEMIGROUP_MAX = ZERO


def dec(value):
    """Preserve each binary64 input exactly before high precision arithmetic."""
    return Decimal.from_float(value) if isinstance(value, float) else Decimal(value)


def identity():
    return [[Decimal(i == j) for j in range(4)] for i in range(4)]


def multiply(a, b):
    return [[sum((a[i][k] * b[k][j] for k in range(4)), ZERO)
             for j in range(4)] for i in range(4)]


def apply(a, y):
    return [sum((a[i][j] * y[j] for j in range(4)), ZERO) for i in range(4)]


def matrix(p):
    # z=(x/(1 m),v/(1 m/s),cos(Omega*t),sin(Omega*t)), tau=t/(1 s).
    # dz/dtau=A*z; coefficients below are numerical canonical SI values.
    # This explicit choice of coordinate units makes the matrix dimensionless.
    m, k, c, force, omega, _, _ = map(dec, p)
    return [[ZERO, ONE, ZERO, ZERO],
            [-k / m, -c / m, force / m, ZERO],
            [ZERO, ZERO, ZERO, -omega],
            [ZERO, ZERO, omega, ZERO]]


def exponential(a, t):
    """Scaling/squaring with Taylor series, ||scaled A*t||_inf <= 1/4."""
    b = [[v * t for v in row] for row in a]
    norm = max(sum(map(abs, row), ZERO) for row in b)
    squarings = 0
    while norm > Decimal('0.25'):
        b = [[v / 2 for v in row] for row in b]
        norm /= 2
        squarings += 1
    result, term = identity(), identity()
    for n in range(1, 160):
        term = [[v / n for v in row] for row in multiply(term, b)]
        result = [[result[i][j] + term[i][j] for j in range(4)] for i in range(4)]
        # At the scaled norm the remaining series has a geometric tail bound.
        if max(abs(v) for row in term for v in row) < Decimal('1e-70'):
            break
    else:
        raise AssertionError('Taylor series did not converge')
    for _ in range(squarings):
        result = multiply(result, result)
    return result


def shift_roundoff_time(a, y, delta):
    """Evaluate at binary64 n*h, accounting for n*exact(h) rounding once."""
    result, term = y[:], y[:]
    for n in range(1, 16):
        term = [v * delta / n for v in apply(a, term)]
        result = [result[j] + term[j] for j in range(4)]
        if max(map(abs, term)) < Decimal('1e-65'):
            return result
    raise AssertionError('small time correction did not converge')


def oracle_samples(p, h, count):
    global SEMIGROUP_MAX
    a = matrix(p)
    initial = [dec(p[5]), dec(p[6]), ONE, ZERO]
    propagator = exponential(a, dec(h))
    y = initial[:]
    for n in range(count + 1):
        delta = dec(n * h) - n * dec(h)
        yield shift_roundoff_time(a, y, delta)
        if n < count:
            y = apply(propagator, y)
    direct = apply(exponential(a, count * dec(h)), initial)
    discrepancy = max(abs(y[j] - direct[j]) for j in range(4))
    SEMIGROUP_MAX = max(SEMIGROUP_MAX, discrepancy)
    assert discrepancy < Decimal('1e-50'), discrepancy


def implementer_references():
    report = (ROOT / '.planning/reports/oscillator-model.md').read_text()
    code = report.split('```python\n', 1)[1].split('```', 1)[0]
    subjects = [node for node in ast.parse(code).body
                if isinstance(node, ast.FunctionDef) and node.name in ('homogeneous', 'exact')]
    assert len(subjects) == 2
    namespace = {'math': math}
    exec(compile(ast.Module(body=subjects, type_ignores=[]), '<implementer references>', 'exec'), namespace)
    return namespace['exact']


def finite(value):
    if not math.isfinite(value):
        raise ArithmeticError('nonfinite arithmetic')
    return value


def forces(p, t, y):
    m, k, c, force, omega, _, _ = p
    drive = 0.0 if force == 0.0 else force * math.cos(finite(omega * t))
    damping = finite(-c * y[1])
    restoring = finite(-k * y[0])
    acceleration = finite(finite(finite(drive + damping) + restoring) / m)
    return drive, damping, acceleration


def observations(p, t, y):
    drive, damping, acceleration = forces(p, t, y)
    sv = math.sqrt(0.5 * p[0]) * y[1]
    sx = math.sqrt(0.5 * p[1]) * y[0]
    kinetic, potential = sv * sv, sx * sx
    drive_power, dissipated = drive * y[1], -damping * y[1]
    return list(map(finite, [y[0], 0.0, y[1], acceleration, kinetic, potential,
                            kinetic + potential, drive, damping, drive_power,
                            dissipated, drive_power - dissipated]))


def rhs(p, t, y):
    return y[1], forces(p, t, y)[2]


def rk4(p, t, y, h):
    middle, end = t + 0.5 * h, t + h
    k1 = rhs(p, t, y)
    k2 = rhs(p, middle, [y[j] + 0.5 * h * k1[j] for j in range(2)])
    k3 = rhs(p, middle, [y[j] + 0.5 * h * k2[j] for j in range(2)])
    k4 = rhs(p, end, [y[j] + h * k3[j] for j in range(2)])
    return [y[j] + h * (k1[j] + 2.0 * k2[j] + 2.0 * k3[j] + k4[j]) / 6.0
            for j in range(2)]


def compare(p, h, count, closed_form, series=False):
    y, maximum, formula_max = list(p[-2:]), [0.0, 0.0], [0.0, 0.0]
    endpoint = 0.0
    for n, reference in enumerate(oracle_samples(p, h, count)):
        t = n * h
        formula = closed_form(p, t, series=series)
        errors = [float(abs(dec(y[j]) - reference[j])) for j in range(2)]
        for j in range(2):
            maximum[j] = max(maximum[j], errors[j])
            formula_max[j] = max(formula_max[j], float(abs(dec(formula[j]) - reference[j])))
        endpoint = max(errors)
        if n < count:
            y = rk4(p, t, y, h)
    assert max(formula_max) < 1e-12, (p, formula_max)
    return maximum, endpoint, formula_max


def check_budget(errors, budget):
    assert all(e <= b for e, b in zip(errors, budget)), (errors, budget)


def check_ratios(errors):
    assert min(errors) > 1e-12, errors
    ratios = [errors[j] / errors[j + 1] for j in range(2)]
    assert all(12 <= value <= 22 for value in ratios), ratios
    return ratios


def boundary_arithmetic():
    domain = [(0.1, 10.0), (0.1, 100.0), (0.0, 20.0), (0.0, 10.0),
              (0.0, 50.0), (-2.0, 2.0), (-10.0, 10.0)]
    max_corner_error = [0.0, 0.0]
    for p in itertools.product(*domain):
        y = list(p[-2:])
        assert len(observations(p, 0.0, y)) == 12
        stepped = rk4(p, 0.0, y, 0.0001)
        assert len(observations(p, 0.0001, stepped)) == 12
        reference = list(oracle_samples(p, 0.0001, 1))[-1]
        for j in range(2):
            max_corner_error[j] = max(max_corner_error[j], float(abs(dec(stepped[j]) - reference[j])))
    print('128 corners: finite arithmetic at t=0 and 0.0001; one-step maxima', max_corner_error)

    p = (0.1, 0.1, 0.0, 0.0, 50.0, 0.0, 0.0)
    scaled = observations(p, sys.float_info.max, [3e154, 3e154])
    expected = dec(p[0]) * dec(3e154) ** 2 / 2
    relative = abs(dec(scaled[4]) / expected - 1)
    assert relative < dec(8 * sys.float_info.epsilon)
    print('large-state scaled kinetic/potential/total', scaled[4:7], 'relative component error', float(relative))

    rejected = [((1.0, 16.0, 0.0, 0.0, 0.0, 0.0, 0.0), 0.0, [1e200, 0.0]),
                ((1.0, 16.0, 0.0, 0.0, 0.0, 0.0, 0.0), 0.0, [0.0, 1e200]),
                ((0.1, 0.1, 20.0, 0.0, 0.0, 0.0, 0.0), 0.0, [0.0, 1e154]),
                ((1.0, 16.0, 0.8, 1.0, 50.0, 0.0, 0.0), sys.float_info.max, [0.25, 0.5]),
                ((1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0), 0.0,
                 [-0.75 * sys.float_info.max, -0.75 * sys.float_info.max])]
    for p, t, y in rejected:
        try:
            observations(p, t, y)
        except ArithmeticError:
            pass
        else:
            raise AssertionError(('overflow unexpectedly accepted', p, t, y))
    print('overflow arithmetic rejected: energy, power, active phase, force sum (5 cases)')

    max_identity_residual = 0.0
    for c in (0.0, 0.8, 8.0, 20.0):
        p = (0.1, 100.0, c, 10.0, 50.0, 0.0, 0.0)
        for t, x, v in itertools.product((-0.173, 0.0, 0.379), (-3.25, 0.0, 2.75), (-1.75, 0.0, 1.25)):
            o = observations(p, t, [x, v])
            m, k, damping = map(dec, p[:3])
            xd, vd, fd, a = dec(x), dec(v), dec(o[7]), dec(o[3])
            # Decimal polynomial identities use the rounded published force/a.
            groups = [(m*a, k*xd, damping*vd, -fd),
                      (dec(o[4]), -m*vd*vd/2),
                      (dec(o[5]), -k*xd*xd/2),
                      (m*vd*a, k*xd*vd, -dec(o[11])),
                      (dec(o[9]), -fd*vd),
                      (dec(o[10]), -damping*vd*vd)]
            for terms in groups:
                normalized = abs(sum(terms, ZERO)) / max(ONE, sum(map(abs, terms), ZERO))
                max_identity_residual = max(max_identity_residual, float(normalized))
                assert normalized <= dec(64 * sys.float_info.epsilon)
            assert o[4] >= 0 and o[5] >= 0 and o[10] >= 0
    print('108 signed state/time/parameter samples: maximum scaled identity residual', max_identity_residual)


def energy_drift(h, count):
    p, y, maximum = (1.0, 16.0, 0.0, 0.0, 0.0, 0.25, 0.5), [0.25, 0.5], 0.0
    e0 = dec(p[0])*dec(y[1])**2/2 + dec(p[1])*dec(y[0])**2/2
    for n in range(count + 1):
        energy = dec(p[0])*dec(y[1])**2/2 + dec(p[1])*dec(y[0])**2/2
        maximum = max(maximum, float(abs(energy - e0) / e0))
        if n < count:
            y = rk4(p, n*h, y, h)
    return maximum


def varied_reference_checks(exact):
    # Additional reviewer-selected masses, initial conditions and regimes.
    # These compare reference formulas only, without asserting an RK4 budget.
    cases = [(2.0, 8.0, 0.0, 0.75, 2.0, -0.5, 1.25),
             (2.0, 8.0, 8.0, 0.75, 0.0, -0.5, 1.25),
             (2.0, 8.0, 8.0, 0.75, 3.0, -0.5, 1.25),
             (0.5, 3.0, 4.0, 0.75, 1.75, -0.5, 1.25),
             (0.25, 81.0, 1.25, 0.375, 7.0, 0.35, -0.75),
             (10.0, 0.1, 20.0, 0.25, 0.1, -0.5, 1.25)]
    maximum = [0.0, 0.0]
    for p in cases:
        for t in (-0.137, 0.0, 0.113, 0.379, 1.0):
            reference = apply(exponential(matrix(p), dec(t)), [dec(p[5]), dec(p[6]), ONE, ZERO])
            formula = exact(p, t)
            for j in range(2):
                maximum[j] = max(maximum[j], float(abs(dec(formula[j]) - reference[j])))
    assert max(maximum) < 1e-12, maximum
    print('30 varied-mass/reference queries including nonzero-IC resonance and negative time: discrepancies', maximum)


def main():
    print('SIMULATED independent Decimal exp(A*t) review; Python', platform.python_version(), platform.machine())
    exact = implementer_references()
    for c in (0.0, 2.0, 8.0, 10.0):
        p = (1.0, 16.0, c, 0.0, 0.0, 0.25, 0.5)
        maximum, _, formula = compare(p, 0.005, 800, exact)
        check_budget(maximum, [1e-7, 5e-7])
        errors = [compare(p, 1.0/n, n, exact)[1] for n in (50, 100, 200)]
        print('unforced c=', c, 'RK4 maxima', maximum, 'closed-form discrepancies', formula,
              'T=1 errors', errors, 'ratios', check_ratios(errors))
    for c in (8*(1-1e-8), 8*(1+1e-8)):
        p = (1.0, 16.0, c, 0.0, 0.0, 0.25, 0.5)
        maximum, _, formula = compare(p, 0.005, 200, exact, series=True)
        check_budget(maximum, [1e-7, 5e-7])
        print('near critical c=', c, 'RK4 maxima', maximum, 'series discrepancies', formula)
    for c, omega in ((0.8, 0.0), (0.8, 3.0), (0.8, 4.0), (0.8, 5.0),
                     (0.0, 0.0), (0.0, 3.0), (8.0, 0.0), (8.0, 3.0), (10.0, 0.0), (10.0, 3.0)):
        p = (1.0, 16.0, c, 0.8, omega, 0.25, 0.5)
        maximum, _, formula = compare(p, 0.005, 2000, exact)
        check_budget(maximum, [1e-6, 5e-6])
        print('forced c,Omega=', (c, omega), 'RK4 maxima', maximum, 'closed-form discrepancies', formula)
    p = (1.0, 16.0, 0.0, 1.0, 4.0, 0.0, 0.0)
    maximum, _, formula = compare(p, 0.005, 4000, exact)
    check_budget(maximum, [2e-6, 1e-5])
    errors = [compare(p, math.pi/(4*n), n, exact)[1] for n in (16, 32, 64)]
    print('resonance T=20 RK4 maxima', maximum, 'closed-form discrepancies', formula)
    print('resonance T=pi/4 errors', errors, 'ratios', check_ratios(errors))
    endpoint = apply(exponential(matrix(p), dec(math.pi/4)), [ZERO, ZERO, ONE, ZERO])
    assert abs(endpoint[0]) < Decimal('1e-15')
    assert abs(endpoint[1] + dec(math.pi/8)) < Decimal('1e-15')
    print('resonance event exp(A*t) state', list(map(float, endpoint[:2])))
    drift = [energy_drift(h, n) for h, n in ((0.005, 2000), (0.0025, 4000))]
    assert drift[0] <= 1e-7 and drift[1] < drift[0]
    print('energy drift from Decimal quadratic energy on binary64 RK4 states', drift)
    boundary_arithmetic()
    varied_reference_checks(exact)
    print('maximum propagator/direct exponential discrepancy', SEMIGROUP_MAX)
    print('PASS: independently checked formulas/method arithmetic; Rust execution remains external')


if __name__ == '__main__':
    main()
