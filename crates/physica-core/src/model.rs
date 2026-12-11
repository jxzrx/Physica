use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Dimension, PhysicsError, Result};

/// A validated SI-canonical parameter set. Dimensions and display units are
/// supplied by model metadata and are checked before values enter a model.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ParameterSet(BTreeMap<String, f64>);

impl ParameterSet {
    pub fn new(values: impl IntoIterator<Item = (String, f64)>) -> Self {
        Self(values.into_iter().collect())
    }

    pub fn get(&self, key: &str) -> Option<f64> {
        self.0.get(key).copied()
    }

    pub fn set(&mut self, key: impl Into<String>, value_si: f64) {
        self.0.insert(key.into(), value_si);
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> + '_ {
        self.0.iter().map(|(key, value)| (key.as_str(), *value))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelParameter {
    pub id: String,
    pub label: String,
    pub description: String,
    pub dimension: Dimension,
    /// Canonical SI unit used in storage; e.g. `m`, `kg`, `m/s^2`, or `rad`.
    pub unit: String,
    pub default_si: f64,
    pub min_si: Option<f64>,
    pub max_si: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StateVariable {
    pub id: String,
    pub label: String,
    pub dimension: Dimension,
    pub unit: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelMetadata {
    pub id: String,
    pub version: u32,
    pub title: String,
    pub description: String,
    pub assumptions: Vec<String>,
    pub references: Vec<String>,
    pub parameters: Vec<ModelParameter>,
    pub state: Vec<StateVariable>,
}

impl ModelMetadata {
    pub fn validate_parameters(&self, parameters: &ParameterSet) -> Result<()> {
        for (key, _) in parameters.iter() {
            if !self.parameters.iter().any(|spec| spec.id == key) {
                return Err(PhysicsError::UnknownParameter(key.to_owned()));
            }
        }
        for spec in &self.parameters {
            let value = parameters
                .get(&spec.id)
                .ok_or_else(|| PhysicsError::InvalidParameter {
                    key: spec.id.clone(),
                    reason: "required value is missing".to_owned(),
                })?;
            if !value.is_finite() {
                return Err(PhysicsError::InvalidParameter {
                    key: spec.id.clone(),
                    reason: "value must be finite".to_owned(),
                });
            }
            if spec.min_si.is_some_and(|min| value < min) {
                return Err(PhysicsError::InvalidParameter {
                    key: spec.id.clone(),
                    reason: format!("value {value} is below the minimum"),
                });
            }
            if spec.max_si.is_some_and(|max| value > max) {
                return Err(PhysicsError::InvalidParameter {
                    key: spec.id.clone(),
                    reason: format!("value {value} is above the maximum"),
                });
            }
        }
        Ok(())
    }

    pub fn default_parameters(&self) -> ParameterSet {
        ParameterSet::new(
            self.parameters
                .iter()
                .map(|spec| (spec.id.clone(), spec.default_si)),
        )
    }
}

/// Object-safe interface for a continuous ordinary differential equation.
///
/// State components are stored in the SI-canonical units declared in
/// [`ModelMetadata::state`]. Models with PDE, contact, discrete or stochastic
/// evolution must use their own capability rather than pretending to be ODEs.
pub trait OdeModel: Send + Sync {
    fn metadata(&self) -> &ModelMetadata;
    fn parameters(&self) -> &ParameterSet;
    fn with_parameters(&self, parameters: ParameterSet) -> Result<Box<dyn OdeModel>>;
    fn initial_state(&self) -> Result<Vec<f64>>;
    fn derivative(&self, time_s: f64, state: &[f64], output: &mut [f64]) -> Result<()>;
    fn observe(&self, time_s: f64, state: &[f64]) -> Result<Vec<crate::Observable>>;
}

pub fn validate_state(expected_len: usize, state: &[f64]) -> Result<()> {
    if state.len() != expected_len {
        return Err(PhysicsError::StateDimension {
            expected: expected_len,
            actual: state.len(),
        });
    }
    if let Some(index) = state.iter().position(|value| !value.is_finite()) {
        return Err(PhysicsError::NonFinite {
            context: "state",
            index,
        });
    }
    Ok(())
}

pub fn validate_time(time_s: f64) -> Result<()> {
    if !time_s.is_finite() {
        return Err(PhysicsError::InvalidTime(
            "time must be finite seconds".to_owned(),
        ));
    }
    Ok(())
}
