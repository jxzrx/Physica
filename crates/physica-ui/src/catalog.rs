//! Closed, built-in experiment templates. Presets author SI inputs; they never
//! evaluate equations. Values and run limits follow docs/experiments/oscillator.md.

use physica_classical::{OscillatorModel, OscillatorParameters, PendulumModel};
use physica_core::{DataProvenance, ModelMetadata, OdeModel, PhysicsError, Result};
use physica_project::PhysicaProject;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Experiment {
    Pendulum,
    Harmonic,
    Damped,
    Driven,
}

impl Experiment {
    pub const ALL: [Self; 4] = [Self::Pendulum, Self::Harmonic, Self::Damped, Self::Driven];

    pub fn title(self) -> &'static str {
        match self {
            Self::Pendulum => "Nonlinear simple pendulum",
            Self::Harmonic => "Harmonic oscillator",
            Self::Damped => "Damped oscillator",
            Self::Driven => "Driven oscillator",
        }
    }

    pub fn project(self) -> Result<PhysicaProject> {
        let (model, id, dt_s, max_steps): (Box<dyn OdeModel>, _, _, _) = match self {
            Self::Pendulum => (
                Box::new(PendulumModel::new(Default::default())?),
                "pendulum-workbench",
                0.01,
                20_000,
            ),
            Self::Harmonic | Self::Damped | Self::Driven => {
                let parameters = match self {
                    Self::Driven => OscillatorParameters {
                        damping_coefficient_n_s_m: 0.8,
                        drive_amplitude_n: 0.8,
                        drive_angular_frequency_rad_s: 4.0,
                        initial_position_m: 0.0,
                        ..Default::default()
                    },
                    Self::Damped => OscillatorParameters {
                        damping_coefficient_n_s_m: 0.8,
                        ..Default::default()
                    },
                    _ => OscillatorParameters::default(),
                };
                let id = match self {
                    Self::Harmonic => "oscillator.harmonic",
                    Self::Damped => "oscillator.damped",
                    _ => "oscillator.driven",
                };
                (
                    Box::new(OscillatorModel::new(parameters)?),
                    id,
                    0.005,
                    if self == Self::Driven { 4_000 } else { 2_000 },
                )
            }
        };
        Ok(PhysicaProject {
            format: "physica".into(),
            schema_version: 1,
            project_id: id.into(),
            title: self.title().into(),
            description: "Built-in experiment · simulated data".into(),
            model_id: model.metadata().id.clone(),
            model_version: model.metadata().version,
            parameters: model.parameters().clone(),
            dt_s,
            max_steps: Some(max_steps),
            data_provenance: DataProvenance::Simulated,
        })
    }
}

pub(crate) fn model_for(id: &str, version: u32) -> Result<Box<dyn OdeModel>> {
    if version == 1 {
        match id {
            PendulumModel::ID => return Ok(Box::new(PendulumModel::new(Default::default())?)),
            OscillatorModel::ID => return Ok(Box::new(OscillatorModel::new(Default::default())?)),
            _ => {}
        }
    }
    Err(PhysicsError::Model(format!(
        "unsupported built-in model {id} v{version}"
    )))
}

pub(crate) fn supported_metadata() -> Result<Vec<ModelMetadata>> {
    [PendulumModel::ID, OscillatorModel::ID]
        .into_iter()
        .map(|id| model_for(id, 1).map(|model| model.metadata().clone()))
        .collect()
}
