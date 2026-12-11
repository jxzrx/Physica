//! Headless scientific analysis on the unified observation representation.
#![forbid(unsafe_code)]

use std::collections::HashSet;

use physica_core::{DataProvenance, Dimension, ObservationSample, PhysicsError, Result};
use rustfft::{FftPlanner, num_complex::Complex};

/// A nonempty scalar observation series in canonical SI units.
///
/// `extract_series` validates the time and metadata contract; the public fields
/// allow callers to construct data directly, without implying that validation.
#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    /// Finite, strictly increasing simulation times in seconds.
    pub times_s: Vec<f64>,
    pub values_si: Vec<f64>,
    pub variable_id: String,
    /// Display unit copied verbatim; values remain canonical SI.
    pub unit: String,
    pub dimension: Dimension,
    pub provenance: DataProvenance,
}

/// Extract one variable without sorting, conversion, interpolation, or relabeling.
///
/// Requires nonempty observations, unique variable IDs within each observation,
/// exactly one requested value per observation, finite times/selected values,
/// strictly increasing times, and constant unit, dimension, and provenance.
/// Negative times and irregular spacing are allowed. In particular, extraction
/// does not establish the uniform spacing required by `fft_magnitude`.
/// Empty input is rejected because it cannot supply dimension or provenance.
pub fn extract_series(samples: &[ObservationSample], variable_id: &str) -> Result<Series> {
    let first = samples.first().ok_or_else(|| {
        PhysicsError::Model("observation series requires at least one sample".into())
    })?;
    let reference = first
        .values
        .iter()
        .find(|value| value.id == variable_id)
        .ok_or_else(|| {
            PhysicsError::Model(format!("observation 0 has no variable `{variable_id}`"))
        })?;
    let mut times_s = Vec::with_capacity(samples.len());
    let mut values_si = Vec::with_capacity(samples.len());
    for (index, sample) in samples.iter().enumerate() {
        let mut ids = HashSet::with_capacity(sample.values.len());
        for value in &sample.values {
            if !ids.insert(value.id.as_str()) {
                return Err(PhysicsError::Model(format!(
                    "observation {index} has duplicate variable `{}`",
                    value.id
                )));
            }
        }
        let value = sample
            .values
            .iter()
            .find(|value| value.id == variable_id)
            .ok_or_else(|| {
                PhysicsError::Model(format!(
                    "observation {index} has no variable `{variable_id}`"
                ))
            })?;
        if !sample.time_s.is_finite() || !value.value_si.is_finite() {
            return Err(PhysicsError::NonFinite {
                context: "observation series",
                index,
            });
        }
        if times_s
            .last()
            .is_some_and(|previous| sample.time_s <= *previous)
        {
            return Err(PhysicsError::Model(format!(
                "observation {index} time must strictly increase in `{variable_id}` series"
            )));
        }
        if reference.unit != value.unit {
            return Err(PhysicsError::Model(format!(
                "observation {index} unit changed within `{variable_id}` series"
            )));
        }
        if reference.dimension != value.dimension {
            return Err(PhysicsError::Model(format!(
                "observation {index} dimension changed within `{variable_id}` series"
            )));
        }
        if first.provenance != sample.provenance {
            return Err(PhysicsError::Model(format!(
                "observation {index} provenance changed within `{variable_id}` series"
            )));
        }
        times_s.push(sample.time_s);
        values_si.push(value.value_si);
    }
    Ok(Series {
        times_s,
        values_si,
        variable_id: variable_id.to_owned(),
        unit: reference.unit.clone(),
        dimension: reference.dimension,
        provenance: first.provenance,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearFit {
    /// Units of y divided by units of x.
    pub slope: f64,
    /// Same units as y.
    pub intercept: f64,
    /// Dimensionless `1 - SSE / SST`; defined as 1 for constant y.
    pub r_squared: f64,
}

/// Unweighted ordinary least squares, `y = slope * x + intercept`.
///
/// Uses `slope = sum((x-x_mean)*(y-y_mean)) / sum((x-x_mean)^2)` and
/// `intercept = y_mean - slope*x_mean`, evaluated in scaled, centered coordinates.
/// `R² = 1 - sum((y-y_fit)^2) / sum((y-y_mean)^2)`. For constant y (including
/// zero), the exact constant fit returns slope 0, intercept y, and R² = 1 by
/// convention; the usual quotient would be undefined. Constant x is rejected.
///
/// Inputs must be finite, commensurate within each axis, and have equal lengths
/// of at least two. This function performs no dimension conversion or inference.
/// Interpreting the fit statistically requires appropriate residual/error
/// assumptions (see [NIST/SEMATECH e-Handbook, §4.4.3.1][nist-ols]).
/// Finite precision can limit ill-conditioned data; detected loss of variance,
/// nonfinite results, and nonzero coefficients that round to zero are errors.
///
/// [nist-ols]: https://www.itl.nist.gov/div898/handbook/pmd/section4/pmd431.htm
pub fn linear_fit(x: &[f64], y: &[f64]) -> Result<LinearFit> {
    if x.len() != y.len() || x.len() < 2 {
        return Err(PhysicsError::Model(
            "linear fit requires equal arrays with at least two points".into(),
        ));
    }
    if x.iter().chain(y).any(|v| !v.is_finite()) {
        return Err(PhysicsError::Model(
            "linear fit input must be finite".into(),
        ));
    }
    if x.iter().all(|value| *value == x[0]) {
        return Err(PhysicsError::Model(
            "linear fit x values have zero variance".into(),
        ));
    }
    if y.iter().all(|value| *value == y[0]) {
        return Ok(LinearFit {
            slope: 0.0,
            intercept: y[0],
            r_squared: 1.0,
        });
    }
    let n = x.len() as f64;
    let x_scale = x.iter().map(|value| value.abs()).fold(0.0, f64::max);
    let y_scale = y.iter().map(|value| value.abs()).fold(0.0, f64::max);
    let x_origin = coordinate_origin(x, x_scale);
    let y_origin = coordinate_origin(y, y_scale);
    let mean_x = compensated_sum(
        x.iter()
            .map(|value| scaled_offset(*value, x_origin, x_scale)),
    ) / n;
    let mean_y = compensated_sum(
        y.iter()
            .map(|value| scaled_offset(*value, y_origin, y_scale)),
    ) / n;
    let centered_x = |value| scaled_offset(value, x_origin, x_scale) - mean_x;
    let centered_y = |value| scaled_offset(value, y_origin, y_scale) - mean_y;
    let sxx = compensated_sum(x.iter().map(|value| centered_x(*value).powi(2)));
    let syy = compensated_sum(y.iter().map(|value| centered_y(*value).powi(2)));
    if sxx <= 0.0 || syy <= 0.0 || !sxx.is_finite() || !syy.is_finite() {
        return Err(PhysicsError::Model(
            "linear fit variance is not resolvable in scaled coordinates".into(),
        ));
    }
    if x.iter().zip(y).any(|(a, b)| {
        let a = centered_x(*a);
        let b = centered_y(*b);
        a != 0.0 && b != 0.0 && a * b == 0.0
    }) {
        return Err(PhysicsError::Model(
            "linear fit covariance underflow; use a narrower dynamic range or higher precision"
                .into(),
        ));
    }
    let sxy = compensated_sum(
        x.iter()
            .zip(y)
            .map(|(a, b)| centered_x(*a) * centered_y(*b)),
    );
    let normalized_slope = sxy / sxx;
    if !normalized_slope.is_finite() {
        return Err(PhysicsError::Model(
            "linear fit scaled slope is non-finite".into(),
        ));
    }
    // Do not form y_scale / x_scale: that ratio can overflow or underflow
    // even when the final slope is representable.
    let slope = rescale_slope(normalized_slope, y_scale, x_scale);
    let normalized_intercept = (-normalized_slope).mul_add(x_origin / x_scale, y_origin / y_scale)
        + (-normalized_slope).mul_add(mean_x, mean_y);
    let intercept = normalized_intercept * y_scale;
    let residual = compensated_sum(x.iter().zip(y).map(|(a, b)| {
        (-normalized_slope)
            .mul_add(centered_x(*a), centered_y(*b))
            .powi(2)
    }));
    let r_squared = 1.0 - residual / syy;
    for (name, value, normalized) in [
        ("slope", slope, normalized_slope),
        ("intercept", intercept, normalized_intercept),
    ] {
        if !value.is_finite() || (value == 0.0 && normalized != 0.0) {
            return Err(PhysicsError::Model(format!(
                "linear fit {name} is outside the finite nonzero f64 range"
            )));
        }
    }
    if !r_squared.is_finite() {
        return Err(PhysicsError::Model("linear fit R² is non-finite".into()));
    }
    Ok(LinearFit {
        slope,
        intercept,
        r_squared,
    })
}

// A nearby origin preserves small differences (Sterbenz's exact-subtraction
// condition). With a broad range or mixed signs, zero instead preserves small
// observations without introducing a common offset into large observations.
fn coordinate_origin(values: &[f64], scale: f64) -> f64 {
    if values
        .iter()
        .all(|value| value.signum() == values[0].signum() && value.abs() >= scale * 0.5)
    {
        values[0]
    } else {
        0.0
    }
}

// Preserve small differences around a large offset; only subtract after scaling
// when the unscaled subtraction would overflow (e.g. -1e308 to +1e308).
fn scaled_offset(value: f64, origin: f64, scale: f64) -> f64 {
    let difference = value - origin;
    if difference.is_finite() {
        difference / scale
    } else {
        value / scale - origin / scale
    }
}

// Neumaier summation; all callers sum bounded, normalized observations.
fn compensated_sum(values: impl Iterator<Item = f64>) -> f64 {
    let mut sum = 0.0_f64;
    let mut correction = 0.0;
    for value in values {
        let next = sum + value;
        correction += if sum.abs() >= value.abs() {
            (sum - next) + value
        } else {
            (value - next) + sum
        };
        sum = next;
    }
    sum + correction
}

// value = mantissa * 2^exponent, 1 <= |mantissa| < 2; finite nonzero input.
fn binary_parts(value: f64) -> (f64, i32) {
    let (normal, adjustment) = if value.abs() < f64::MIN_POSITIVE {
        (value * 4_503_599_627_370_496.0, -52)
    } else {
        (value, 0)
    };
    let bits = normal.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1023 + adjustment;
    let mantissa = f64::from_bits((bits & 0x800f_ffff_ffff_ffff) | (1023_u64 << 52));
    (mantissa, exponent)
}

// Recombine the three binary exponents before scaling, avoiding intermediate
// overflow/underflow in normalized_slope * y_scale / x_scale. All inputs are
// finite; x_scale and y_scale are positive. The caller rejects range failures.
fn rescale_slope(normalized_slope: f64, y_scale: f64, x_scale: f64) -> f64 {
    if normalized_slope == 0.0 {
        return normalized_slope;
    }
    let (slope_m, slope_e) = binary_parts(normalized_slope);
    let (y_m, y_e) = binary_parts(y_scale);
    let (x_m, x_e) = binary_parts(x_scale);
    let (mantissa, adjustment) = binary_parts(slope_m * y_m / x_m);
    let exponent = slope_e + y_e - x_e + adjustment;
    if exponent > 1023 {
        f64::INFINITY.copysign(mantissa)
    } else if exponent < -1075 {
        0.0_f64.copysign(mantissa)
    } else if exponent < -1022 {
        // The first multiplication is exact and normal. Only the final one
        // rounds to a subnormal, including round-to-nearest at half MIN_SUBNORMAL.
        (mantissa * f64::MIN_POSITIVE) * 2.0_f64.powi(exponent + 1022)
    } else {
        mantissa * f64::from_bits(((exponent + 1023) as u64) << 52)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpectrumBin {
    pub frequency_hz: f64,
    /// Magnitude normalized by N. Window gain and one-sided doubling are not applied.
    pub magnitude: f64,
}

/// Magnitudes of the forward DFT of uniformly sampled, finite real values.
///
/// `X[k] = sum_j values[j] * exp(-2π i j k / N)` and the returned magnitude is
/// `|X[k]| / N` at `k * sample_rate_hz / N`, for `k = 0..=floor(N/2)` (see
/// [rustfft's transform and normalization conventions](https://docs.rs/rustfft/6.4.0/rustfft/)).
/// Frequencies are in Hz; magnitudes
/// have the input units. No window, detrending, one-sided doubling, or spectral
/// density conversion is applied. Thus a bin-centered sine of amplitude A has
/// magnitude |A|/2, while DC and the even-N Nyquist alternating signal have |A|.
/// The last bin for odd N is not a Nyquist bin.
///
/// At least two samples and a positive finite sample rate are required. The
/// caller must establish uniform spacing and assess aliasing; times are not an
/// input here. Values are scaled before the FFT to avoid overflow in its sums.
/// Nonfinite outputs or positive frequencies that round to zero are errors;
/// magnitudes below the f64 subnormal range may round to zero.
pub fn fft_magnitude(values: &[f64], sample_rate_hz: f64) -> Result<Vec<SpectrumBin>> {
    if values.len() < 2 || !sample_rate_hz.is_finite() || sample_rate_hz <= 0.0 {
        return Err(PhysicsError::Model(
            "FFT needs at least two samples and a positive finite sample rate".into(),
        ));
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(PhysicsError::Model("FFT input must be finite".into()));
    }
    let n = values.len();
    let input_scale = values.iter().map(|value| value.abs()).fold(0.0, f64::max);
    let input_scale = if input_scale == 0.0 { 1.0 } else { input_scale };
    let mut buffer: Vec<Complex<f64>> = values
        .iter()
        .map(|value| Complex::new(*value / input_scale, 0.0))
        .collect();
    FftPlanner::<f64>::new()
        .plan_fft_forward(n)
        .process(&mut buffer);
    if buffer
        .iter()
        .any(|value| !value.re.is_finite() || !value.im.is_finite())
    {
        return Err(PhysicsError::Model("FFT transform is non-finite".into()));
    }
    buffer
        .iter()
        .take(n / 2 + 1)
        .enumerate()
        .map(|(index, value)| {
            // Taking the ratio before multiplying avoids k * sample_rate overflow.
            let frequency_hz = sample_rate_hz * (index as f64 / n as f64);
            let magnitude = (value.re / n as f64).hypot(value.im / n as f64) * input_scale;
            if !frequency_hz.is_finite()
                || (index != 0 && frequency_hz == 0.0)
                || !magnitude.is_finite()
            {
                return Err(PhysicsError::Model(format!(
                    "FFT bin {index} is outside the finite f64 output range"
                )));
            }
            Ok(SpectrumBin {
                frequency_hz,
                magnitude,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use physica_core::{DataProvenance, Dimension, Observable, ObservationSample};

    use super::{extract_series, fft_magnitude, linear_fit};

    fn sample(time_s: f64, value_si: f64) -> ObservationSample {
        ObservationSample {
            time_s,
            values: vec![Observable {
                id: "position".into(),
                label: "Position".into(),
                value_si,
                dimension: Dimension::LENGTH,
                unit: "m".into(),
            }],
            provenance: DataProvenance::Simulated,
        }
    }

    #[test]
    fn extraction_preserves_values_dimensions_and_all_provenance_kinds() {
        for provenance in [
            DataProvenance::Simulated,
            DataProvenance::Experimental,
            DataProvenance::Imported,
        ] {
            let mut samples = [sample(-1.0, 3.0), sample(0.0, 5.0), sample(2.5, 7.0)];
            for sample in &mut samples {
                sample.provenance = provenance;
            }
            let series = extract_series(&samples, "position").expect("valid observations");
            assert_eq!(series.times_s, [-1.0, 0.0, 2.5]);
            assert_eq!(series.values_si, [3.0, 5.0, 7.0]);
            assert_eq!(series.variable_id, "position");
            assert_eq!(series.unit, "m");
            assert_eq!(series.dimension, Dimension::LENGTH);
            assert_eq!(series.provenance, provenance);
        }
        assert!(extract_series(&[sample(0.0, 1.0)], "position").is_ok());
    }

    #[test]
    fn extraction_rejects_missing_or_duplicate_variable_ids() {
        assert!(extract_series(&[], "position").is_err());
        assert!(extract_series(&[sample(0.0, 1.0)], "missing").is_err());
        let mut missing = sample(1.0, 2.0);
        missing.values.clear();
        assert!(extract_series(&[sample(0.0, 1.0), missing], "position").is_err());

        for duplicate_requested_id in [true, false] {
            let mut duplicate = sample(1.0, 2.0);
            let mut value = duplicate.values[0].clone();
            if !duplicate_requested_id {
                value.id = "other".into();
                duplicate.values.push(value.clone());
            }
            duplicate.values.push(value);
            assert!(extract_series(&[sample(0.0, 1.0), duplicate], "position").is_err());
        }
    }

    #[test]
    fn extraction_rejects_metadata_changes_independently() {
        let baseline = sample(0.0, 1.0);
        let mut changed_dimension = sample(1.0, 2.0);
        // The display unit deliberately stays "m": dimensions are checked too.
        changed_dimension.values[0].dimension = Dimension::TIME;
        let mut changed_unit = sample(1.0, 2.0);
        changed_unit.values[0].unit = "cm".into();
        let mut changed_provenance = sample(1.0, 2.0);
        changed_provenance.provenance = DataProvenance::Experimental;
        for changed in [changed_dimension, changed_unit, changed_provenance] {
            assert!(extract_series(&[baseline.clone(), changed], "position").is_err());
        }
    }

    #[test]
    fn extraction_rejects_nonfinite_and_nonincreasing_selected_samples() {
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(extract_series(&[sample(invalid, 1.0)], "position").is_err());
            assert!(extract_series(&[sample(0.0, invalid)], "position").is_err());
        }
        for time in [0.0, -1.0] {
            assert!(extract_series(&[sample(0.0, 1.0), sample(time, 2.0)], "position").is_err());
        }
        // Ordering is tested directly, without an overflowing subtraction.
        assert!(extract_series(&[sample(-1e308, 1.0), sample(1e308, 2.0)], "position").is_ok());
    }

    #[test]
    fn fit_recovers_exact_line() {
        let fit = linear_fit(&[0.0, 1.0, 2.0, 3.0], &[2.0, 5.0, 8.0, 11.0]).expect("fit");
        assert!((fit.slope - 3.0).abs() < 1e-14);
        assert!((fit.intercept - 2.0).abs() < 1e-14);
        assert!((fit.r_squared - 1.0).abs() < 1e-14);
    }

    #[test]
    fn fit_rejects_unresolved_scaled_covariance_instead_of_false_zero_slope() {
        // Exact binary-input slope is 1/(1+2^-800), which rounds to 1. The
        // normalized covariance products 2^-1200 cannot be represented.
        let big_x = 2.0_f64.powi(-600);
        let small_x = 2.0_f64.powi(-1000);
        let big_y = 2.0_f64.powi(600);
        let small_y = 2.0_f64.powi(-200);
        let error = linear_fit(
            &[-big_x, big_x, 0.0, 0.0, -small_x, small_x],
            &[0.0, 0.0, -big_y, big_y, -small_y, small_y],
        )
        .expect_err("unresolved covariance");
        assert!(error.to_string().contains("covariance underflow"));
    }

    #[test]
    fn fit_matches_noisy_reference_solution() {
        // Means (1.5, 3), Sxx=5, Sxy=4, SST=6, SSE=2.8.
        let fit = linear_fit(&[0.0, 1.0, 2.0, 3.0], &[1.0, 4.0, 3.0, 4.0]).expect("fit");
        assert!((fit.slope - 0.8).abs() < 1e-14);
        assert!((fit.intercept - 1.8).abs() < 1e-14);
        assert!((fit.r_squared - 8.0 / 15.0).abs() < 1e-14);
    }

    #[test]
    fn fit_constant_y_including_zero_has_documented_r_squared() {
        for constant in [0.0, -7.0, 1e308, f64::from_bits(1)] {
            let fit = linear_fit(&[-1e308, 0.0, 1e308], &[constant; 3]).expect("constant fit");
            assert_eq!(fit.slope, 0.0);
            assert_eq!(fit.intercept, constant);
            assert_eq!(fit.r_squared, 1.0);
        }
    }

    #[test]
    fn fit_symmetric_extremes_and_subnormals() {
        for scale in [1e308, f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
            let values = [-scale, 0.0, scale];
            let fit = linear_fit(&values, &values).expect("identity fit");
            assert_eq!(fit.slope, 1.0);
            assert_eq!(fit.intercept, 0.0);
            assert_eq!(fit.r_squared, 1.0);
            let inverse = linear_fit(&values, &[scale, 0.0, -scale]).expect("inverse fit");
            assert_eq!(inverse.slope, -1.0);
            assert_eq!(inverse.intercept, 0.0);
        }
        let two_point = linear_fit(&[-1e308, 1e308], &[-1e308, 1e308]).expect("two-point fit");
        assert_eq!(two_point.slope, 1.0);
        assert_eq!(two_point.intercept, 0.0);
        assert_eq!(two_point.r_squared, 1.0);
    }

    #[test]
    fn fit_avoids_overflowing_scale_ratio_for_finite_slope() {
        // The large y observations at x=0 contribute variance, no covariance.
        // Slope is 1e108 / 1e-200 = 1e308 despite y_scale/x_scale = infinity.
        let fit = linear_fit(
            &[-1e-200, 0.0, 0.0, 1e-200],
            &[-1e108, 1e308, -1e308, 1e108],
        )
        .expect("finite slope despite overflowing scale ratio");
        assert!((fit.slope / 1e308 - 1.0).abs() < 1e-14);
        assert_eq!(fit.intercept, 0.0);
        assert!(fit.r_squared.is_finite());
    }

    #[test]
    fn fit_avoids_underflowing_scale_ratio_and_resolves_large_offset() {
        let origin: f64 = 1e308;
        let next = f64::from_bits(origin.to_bits() + 1);
        let expected_slope = 2e-20 / (next - origin);
        let fit = linear_fit(&[origin, next], &[-1e-20, 1e-20]).expect("subnormal slope");
        assert!(fit.slope > 0.0);
        assert!((fit.slope / expected_slope - 1.0).abs() < 1e-10);
        assert!((fit.intercept / (-expected_slope * origin) - 1.0).abs() < 1e-10);
        assert!((fit.r_squared - 1.0).abs() < 1e-14);

        let x = [1e15, 1e15 + 1.0, 1e15 + 2.0];
        let fit = linear_fit(&x, &[2.0, 5.0, 8.0]).expect("large offset fit");
        assert!((fit.slope - 3.0).abs() < 1e-14);
        assert!((fit.intercept - (2.0 - 3e15)).abs() <= 1.0);
    }

    #[test]
    fn fit_nonzero_variance_can_have_zero_covariance() {
        let fit = linear_fit(&[-1.0, 0.0, 1.0], &[1.0, -2.0, 1.0]).expect("flat fit");
        assert_eq!(fit.slope, 0.0);
        assert_eq!(fit.intercept, 0.0);
        assert_eq!(fit.r_squared, 0.0);
    }

    #[test]
    fn fit_reference_line_is_invariant_under_order_and_unit_rescaling() {
        for (x_unit, y_unit) in [(1.0, 1.0), (1e-100, 1e100), (1e100, 1e-100)] {
            let x = [-3.0 * x_unit, -x_unit, x_unit, 3.0 * x_unit];
            let y = [-7.0 * y_unit, -3.0 * y_unit, y_unit, 5.0 * y_unit];
            let expected_slope = 2.0 * (y_unit / x_unit);
            for (x, y) in [(x, y), ([x[3], x[2], x[1], x[0]], [y[3], y[2], y[1], y[0]])] {
                let fit = linear_fit(&x, &y).expect("rescaled reference line");
                assert!((fit.slope / expected_slope - 1.0).abs() < 1e-14);
                assert!((fit.intercept / -y_unit - 1.0).abs() < 1e-14);
                assert!((fit.r_squared - 1.0).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn fit_rejects_invalid_inputs_and_unrepresentable_coefficients() {
        assert!(linear_fit(&[], &[]).is_err());
        assert!(linear_fit(&[0.0], &[0.0]).is_err());
        assert!(linear_fit(&[0.0, 1.0], &[0.0]).is_err());
        for x in [[0.0, 0.0], [1e308, 1e308]] {
            assert!(linear_fit(&x, &[0.0, 1.0]).is_err());
            assert!(linear_fit(&x, &[0.0, 0.0]).is_err());
        }
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(linear_fit(&[0.0, invalid], &[0.0, 1.0]).is_err());
            assert!(linear_fit(&[0.0, 1.0], &[0.0, invalid]).is_err());
        }
        // Finite inputs, slope beyond the maximum finite f64.
        assert!(linear_fit(&[0.0, 1e-308], &[0.0, 1e308]).is_err());
        // Finite slope but intercept = 2.4e308.
        assert!(linear_fit(&[1.0, 2.0], &[1.6e308, 8e307]).is_err());
        // Nonzero true slope below the smallest subnormal f64.
        let tiny = f64::from_bits(1);
        assert!(linear_fit(&[-1e308, 1e308], &[-tiny, tiny]).is_err());
    }

    #[test]
    fn fft_finds_bin_centered_sine() {
        let n = 128;
        let sample_rate = 128.0;
        let signal: Vec<f64> = (0..n)
            .map(|i| 2.0 * (2.0 * std::f64::consts::PI * 8.0 * i as f64 / n as f64).sin())
            .collect();
        let spectrum = fft_magnitude(&signal, sample_rate).expect("FFT");
        assert_eq!(spectrum[8].frequency_hz, 8.0);
        assert!((spectrum[8].magnitude - 1.0).abs() < 1e-12);
    }

    #[test]
    fn fft_dc_nyquist_and_zero_have_no_one_sided_doubling() {
        let constant = fft_magnitude(&[3.0; 8], 8.0).expect("DC");
        assert_eq!(constant.len(), 5);
        assert_eq!(constant[0].frequency_hz, 0.0);
        assert_eq!(constant[0].magnitude, 3.0);
        assert!(constant[1..].iter().all(|bin| bin.magnitude < 1e-14));

        let alternating =
            fft_magnitude(&[2.0, -2.0, 2.0, -2.0, 2.0, -2.0, 2.0, -2.0], 8.0).expect("Nyquist");
        assert_eq!(alternating[4].frequency_hz, 4.0);
        assert_eq!(alternating[4].magnitude, 2.0);
        assert!(alternating[..4].iter().all(|bin| bin.magnitude < 1e-14));

        let zero = fft_magnitude(&[0.0; 3], 6.0).expect("zero");
        assert_eq!(zero.len(), 2);
        assert!(zero.iter().all(|bin| bin.magnitude == 0.0));
        assert_eq!(zero[1].frequency_hz, 2.0);
    }

    #[test]
    fn fft_matches_direct_dft_for_odd_and_even_lengths() {
        for values in [vec![1.0, -2.0, 3.0, -4.0], vec![2.0, -1.0, 4.0, 0.5, -3.0]] {
            let n = values.len();
            let spectrum = fft_magnitude(&values, 30.0).expect("FFT");
            assert_eq!(spectrum.len(), n / 2 + 1);
            for (k, bin) in spectrum.iter().enumerate() {
                let mut re = 0.0;
                let mut im = 0.0;
                for (j, value) in values.iter().enumerate() {
                    let angle = -2.0 * std::f64::consts::PI * j as f64 * k as f64 / n as f64;
                    re += value * angle.cos();
                    im += value * angle.sin();
                }
                assert!((bin.magnitude - re.hypot(im) / n as f64).abs() < 1e-13);
                assert_eq!(bin.frequency_hz, 30.0 * (k as f64 / n as f64));
            }
        }
    }

    #[test]
    fn fft_magnitudes_satisfy_real_signal_parseval_normalization() {
        for values in [vec![1.0, -2.0, 3.0, -4.0], vec![2.0, -1.0, 4.0, 0.5, -3.0]] {
            let n = values.len();
            let spectrum = fft_magnitude(&values, 10.0).expect("FFT");
            let mean_square = values.iter().map(|value| value.powi(2)).sum::<f64>() / n as f64;
            // The omitted conjugate bins count twice, except DC/even Nyquist.
            let spectral_mean_square = spectrum
                .iter()
                .enumerate()
                .map(|(k, bin)| {
                    let weight = if k == 0 || (n.is_multiple_of(2) && k == n / 2) {
                        1.0
                    } else {
                        2.0
                    };
                    weight * bin.magnitude.powi(2)
                })
                .sum::<f64>();
            assert!((mean_square - spectral_mean_square).abs() < 1e-13);
        }
    }

    #[test]
    fn fft_scales_finite_extremes_before_sums_and_magnitudes() {
        for amplitude in [1e308, f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
            let dc = fft_magnitude(&[amplitude; 8], f64::MAX).expect("extreme DC");
            assert_eq!(dc[0].magnitude, amplitude);
            assert!(dc.iter().all(|bin| bin.magnitude.is_finite()));
            assert_eq!(dc[4].frequency_hz, f64::MAX * 0.5);
            let nyquist =
                fft_magnitude(&[amplitude, -amplitude], f64::MAX).expect("extreme Nyquist");
            assert_eq!(nyquist[0].magnitude, 0.0);
            assert_eq!(nyquist[1].magnitude, amplitude);
        }
    }

    #[test]
    fn fft_rejects_invalid_input_and_unrepresentable_frequency() {
        assert!(fft_magnitude(&[], 1.0).is_err());
        assert!(fft_magnitude(&[1.0], 1.0).is_err());
        for rate in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(fft_magnitude(&[0.0, 1.0], rate).is_err());
        }
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(fft_magnitude(&[0.0, invalid], 1.0).is_err());
        }
        assert!(fft_magnitude(&[0.0; 4], f64::from_bits(1)).is_err());
    }
}
