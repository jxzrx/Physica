# Next-wave contract proposal: Newton cooling

Status: research/specification only; implementation waits for `SLICE-04`.
Owner: Agent 04 thermal physics; independent reviewer: Agent 12.

## Physical scope and references

An isothermal lumped body exchanges heat with a constant-temperature reservoir.
The linear model is `T' = -rate * (T - ambient_temperature)`, with initial
`T(0)=initial_temperature`. `rate` is positive in s^-1; all temperatures are
absolute kelvin. Heating from a colder initial body uses the same equation.
No spatial temperature field, phase change, radiative T^4 law, varying
reservoir or universal heat-transfer coefficient is implied.

Primary teaching reference: MIT OCW 18.03SC, *Other Basic Examples*, section
Newton's law of cooling:
https://ocw.mit.edu/courses/18-03sc-differential-equations-fall-2011/1e7391f6e64ff61bd029655beade970c_MIT18_03SCF11_s1_1text.pdf

Analytical reference for constant coefficients:
`T(t) = ambient_temperature + (initial_temperature - ambient_temperature) * exp(-rate*t)`.
The temperature remains between initial and ambient values for t >= 0; the
offset decays monotonically with time constant 1/rate. This is an analytical
property, not an unconditional property of arbitrary explicit timesteps.

## Proposed stable metadata

- Model ID `thermal.newton-cooling`, version 1; separate `physica-thermal` crate,
  depending only on core, numerical integrator as a test dependency.
- Parameters: `initial_temperature` K (default 353.15),
  `ambient_temperature` K (default 293.15), `rate` s^-1 (default 0.1).
- Supported input domain: temperature 1..10000 K; rate 1e-6..1000 s^-1.
  These are declared numerical/product limits, not limits of validity for every
  physical material. Validity of linear heat transfer is explained separately.
- State order: `[temperature]`, dimension thermodynamic temperature, K.
- Observables: `temperature` K, `temperature_difference` K,
  `temperature_rate` K/s, and `reference_temperature` K at the current time.
  No energy/heat-flow output without an explicit heat-capacity model.
- `with_parameters` preserves metadata. All boundaries reject NaN/infinity,
  bad dimensions, and invalid absolute temperatures. Observing a nonphysical
  negative numerical temperature is a failure requiring a smaller timestep.
- Renderer consumes published temperatures; UI must not calculate T(t).
  A body/reservoir schematic and numerical temperature/time comparison suffice.

## Acceptance and independent verification

Test warm-body cooling, cold-body heating and equal-temperature equilibrium;
confirm signs, dimensions, initial value, long-time limit and time constant.
Check RK4 against the exponential at fixed endpoints with 3 refinements in the
asymptotic regime, e.g. rate*dt = 0.2, 0.1, 0.05. Verify step/domain failures
without silently clamping a numerical trajectory. Error tolerances must be
stated for the selected horizon and parameter range. Check project roundtrip,
full CSV recording, metadata-driven inspector and independent review before
marking the scenario verified.
