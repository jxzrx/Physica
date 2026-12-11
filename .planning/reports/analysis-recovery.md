# Analysis recovery — Role08

Owner: Role08 (implementation). Branch: `task/analysis-recovery`.
Worktree: `/tmp/opencode/physica-analysis-recovery`; base: `d3df57c`.

## Scope and dependencies

Owned paths are only `crates/physica-analysis/src/lib.rs` and this report. The
initial uncommitted analysis changes supplied with the task were examined and
incorporated. No other paths, shared core contracts, dependency manifests, or
planning state files were changed. Integration and updates to global planning
state remain the integration owner's responsibility.

Uses existing `physica-core` observation/unit/provenance contracts and the
existing `rustfft` dependency. Adds no dependencies. A search of Rust files in
the main repository found no consumers or `Series` constructions outside the
analysis implementation/tests, so no consumer changes were needed at that time.

## Implemented behavior and acceptance cases

- `Series` preserves both `Dimension` and `DataProvenance`, alongside values,
  times, variable ID, and display unit. `extract_series` rejects empty input
  rather than inventing unknown metadata. It validates all variable IDs in each
  observation for duplicates, requires the requested ID in every sample,
  rejects nonfinite selected values/times, rejects equal/decreasing times, and
  checks dimension, display unit, and provenance independently for consistency.
  Negative times, singleton series, and irregular increasing spacing are allowed.
  Extraction neither sorts nor establishes the uniform sampling FFT requires.
- OLS uses compensated sums in scaled, centered coordinates, preserving small
  differences near a large offset. Constant x remains an error. Constant y,
  including zero, has slope 0, intercept y, and explicitly documented R² = 1
  (a convention replacing the undefined 0/0 statistic). Symmetric finite
  extremes, including ±1e308, ±f64::MAX, and subnormal identity data have explicit
  reference tests for slope 1/intercept 0. Binary exponent recombination restores
  the slope without forming `y_scale / x_scale`; both overflowing and
  underflowing scale-ratio cases have regression tests. Detected unresolved
  variance, nonfinite coefficients/R², or a nonzero computed coefficient that
  rounds to zero produce errors instead of returning NaN/infinity.
- FFT scales input before executing rustfft, normalizes complex components by N
  before `hypot`, and restores the input scale afterward. Frequency computation
  multiplies the sample rate by k/N, avoiding overflow in k*sample_rate. Rejects
  nonfinite transform/output and positive bins whose frequency rounds to zero.
  Documentation gives the negative-exponent forward DFT, units, returned bins,
  caller-owned uniform spacing/aliasing conditions, lack of windowing or
  one-sided doubling, and the distinct DC/even-N Nyquist normalization.

Source documentation cites NIST least squares and rustfft conventions. Tests
cover malformed observations and metadata, invalid numerical inputs, constant
and noisy OLS references, scale/order transformations, output range errors,
bin-centered sine, zero/DC/Nyquist, odd/even direct DFT references, Parseval
normalization, extreme amplitudes/sample rates, and frequency underflow.

## Checks actually performed

- `rustfmt --edition 2024 crates/physica-analysis/src/lib.rs`: completed.
- `rustfmt --edition 2024 --check crates/physica-analysis/src/lib.rs`: completed.
- `git diff --check`: completed without whitespace errors.
- An in-memory Python arithmetic smoke calculation of the OLS formulas checked
  the ordinary/noisy references, symmetric extremes, overflowing scale ratio,
  large offset, subnormal slope, and expected coefficient range failures. This
  was an implementation sanity check, not execution of the Rust implementation
  or independent scientific verification.
- **Cargo was not run**, as explicitly required by the integration owner to
  serialize builds. The newly written Rust tests have not been executed here;
  compilation, package/workspace tests, and clippy are pending.

## Limits and handoff

Finite-precision OLS does not promise exact answers for every ill-conditioned
finite data set. Scaling and summation may lose contributions below floating
point resolution; the routine reports detected variance/range failures, not a
general condition-number certificate. R² uses the normalized fitted line to
avoid evaluating overflowing unscaled predictions. FFT magnitudes below the
subnormal range may round to zero, and the caller must supply uniformly sampled
data; neither sampling nor aliasing can be inferred from values alone. Metadata
consistency does not parse/convert unit strings or prove that an imported unit
string corresponds to its supplied dimension.

The implementation author's tests are not independent verification. The
integration owner must run the serialized Cargo checks and arrange a separate
numerical reviewer for equations, units, reference solutions, extreme-value
behavior, and normalization before scientific validation is claimed. No
subagents were used, and no broader integration was performed in this worktree.
