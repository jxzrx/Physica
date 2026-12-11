//! Headless scientific analysis on the unified observation representation.
#![forbid(unsafe_code)]

use physica_core::{ObservationSample, PhysicsError, Result};
use rustfft::{FftPlanner, num_complex::Complex};

#[derive(Clone, Debug, PartialEq)]
pub struct Series {
    pub times_s: Vec<f64>,
    pub values_si: Vec<f64>,
    pub variable_id: String,
    pub unit: String,
}

pub fn extract_series(samples: &[ObservationSample], variable_id: &str) -> Result<Series> {
    let mut times_s = Vec::with_capacity(samples.len());
    let mut values_si = Vec::with_capacity(samples.len());
    let mut unit: Option<String> = None;
    for (index, sample) in samples.iter().enumerate() {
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
        if unit
            .as_ref()
            .is_some_and(|expected| expected != &value.unit)
        {
            return Err(PhysicsError::Model(format!(
                "unit changed within `{variable_id}` series"
            )));
        }
        unit.get_or_insert_with(|| value.unit.clone());
        times_s.push(sample.time_s);
        values_si.push(value.value_si);
    }
    Ok(Series {
        times_s,
        values_si,
        variable_id: variable_id.to_owned(),
        unit: unit.unwrap_or_default(),
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearFit {
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
}

/// Ordinary least-squares fit y = slope*x + intercept. The caller must assess
/// whether its independent-error assumptions and conditioning are appropriate.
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
    let n = x.len() as f64;
    let mean_x = x.iter().sum::<f64>() / n;
    let mean_y = y.iter().sum::<f64>() / n;
    let sxx = x.iter().map(|v| (v - mean_x).powi(2)).sum::<f64>();
    let syy = y.iter().map(|v| (v - mean_y).powi(2)).sum::<f64>();
    if sxx <= f64::MIN_POSITIVE {
        return Err(PhysicsError::Model(
            "linear fit x values have zero variance".into(),
        ));
    }
    let sxy = x
        .iter()
        .zip(y)
        .map(|(a, b)| (a - mean_x) * (b - mean_y))
        .sum::<f64>();
    let slope = sxy / sxx;
    let intercept = mean_y - slope * mean_x;
    let residual = x
        .iter()
        .zip(y)
        .map(|(a, b)| (b - (slope * a + intercept)).powi(2))
        .sum::<f64>();
    let r_squared = if syy <= f64::MIN_POSITIVE {
        1.0
    } else {
        1.0 - residual / syy
    };
    Ok(LinearFit {
        slope,
        intercept,
        r_squared,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpectrumBin {
    pub frequency_hz: f64,
    /// Magnitude normalized by N. Window gain and one-sided doubling are not applied.
    pub magnitude: f64,
}

/// Forward DFT for uniformly sampled real values. No window or amplitude
/// correction is applied; the caller owns those explicitly documented choices.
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
    let mut buffer: Vec<Complex<f64>> = values
        .iter()
        .map(|value| Complex::new(*value, 0.0))
        .collect();
    FftPlanner::<f64>::new()
        .plan_fft_forward(n)
        .process(&mut buffer);
    Ok(buffer
        .iter()
        .take(n / 2 + 1)
        .enumerate()
        .map(|(index, value)| SpectrumBin {
            frequency_hz: index as f64 * sample_rate_hz / n as f64,
            magnitude: value.norm() / n as f64,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::{fft_magnitude, linear_fit};

    #[test]
    fn fit_recovers_exact_line() {
        let fit = linear_fit(&[0.0, 1.0, 2.0, 3.0], &[2.0, 5.0, 8.0, 11.0]).expect("fit");
        assert!((fit.slope - 3.0).abs() < 1e-14);
        assert!((fit.intercept - 2.0).abs() < 1e-14);
        assert!((fit.r_squared - 1.0).abs() < 1e-14);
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
}
