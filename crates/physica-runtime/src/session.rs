use std::sync::Arc;

use physica_core::{
    DataProvenance, ModelMetadata, ObservationSample, OdeModel, ParameterSet, PhysicsError, Result,
    RunMetadata, validate_state,
};
use physica_integrators::{Rk4, Stepper};

const MAX_IN_MEMORY_OBSERVATIONS: usize = 100_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunState {
    Paused,
    Running,
    Completed,
    Failed,
}

#[derive(Clone, Debug)]
pub struct SimulationSnapshot {
    pub revision: u64,
    pub time_s: f64,
    pub state: Arc<[f64]>,
    pub model_metadata: Arc<ModelMetadata>,
    pub parameters: Arc<ParameterSet>,
    /// Latest observation only; intermediate snapshots may be coalesced by UI.
    pub latest_sample: Option<Arc<ObservationSample>>,
    pub observation_count: usize,
    pub run_state: RunState,
    pub status: Option<String>,
    pub metadata: RunMetadata,
}

pub struct SimulationSession {
    model: Box<dyn OdeModel>,
    stepper: Box<dyn Stepper>,
    state: Vec<f64>,
    time_s: f64,
    initial_time_s: f64,
    dt_s: f64,
    step_index: u64,
    revision: u64,
    max_steps: Option<u64>,
    run_state: RunState,
    status: Option<String>,
    observations: Vec<ObservationSample>,
    metadata: RunMetadata,
    model_metadata: Arc<ModelMetadata>,
    parameters: Arc<ParameterSet>,
}

impl SimulationSession {
    pub fn new(model: Box<dyn OdeModel>, dt_s: f64, max_steps: Option<u64>) -> Result<Self> {
        if !dt_s.is_finite() || dt_s <= 0.0 {
            return Err(PhysicsError::InvalidTime(
                "fixed step must be finite and positive".into(),
            ));
        }
        let state = model.initial_state()?;
        validate_state(model.metadata().state.len(), &state)?;
        let model_metadata = Arc::new(model.metadata().clone());
        let parameters = Arc::new(model.parameters().clone());
        let metadata = RunMetadata {
            model_id: model.metadata().id.clone(),
            model_version: model.metadata().version,
            solver_id: "rk4-fixed".into(),
            solver_version: "1".into(),
            dt_s,
            build_version: env!("CARGO_PKG_VERSION").into(),
            provenance: DataProvenance::Simulated,
        };
        let mut session = Self {
            model,
            stepper: Box::new(Rk4),
            state,
            time_s: 0.0,
            initial_time_s: 0.0,
            dt_s,
            step_index: 0,
            revision: 0,
            max_steps,
            run_state: RunState::Paused,
            status: None,
            observations: Vec::new(),
            metadata,
            model_metadata,
            parameters,
        };
        session.record_observation()?;
        Ok(session)
    }

    pub fn state(&self) -> RunState {
        self.run_state
    }
    pub fn time_s(&self) -> f64 {
        self.time_s
    }
    pub fn step_index(&self) -> u64 {
        self.step_index
    }
    pub fn dt_s(&self) -> f64 {
        self.dt_s
    }
    pub fn observations(&self) -> &[ObservationSample] {
        &self.observations
    }

    pub fn fail(&mut self, message: impl Into<String>) {
        self.run_state = RunState::Failed;
        self.status = Some(message.into());
    }

    pub fn start(&mut self) {
        if self.run_state != RunState::Completed && self.run_state != RunState::Failed {
            self.run_state = RunState::Running;
            self.status = None;
        }
    }

    pub fn pause(&mut self) {
        if self.run_state == RunState::Running {
            self.run_state = RunState::Paused;
        }
    }

    pub fn step_once(&mut self) -> Result<()> {
        if self.run_state == RunState::Completed || self.run_state == RunState::Failed {
            return Err(PhysicsError::Model(
                "cannot step a completed or failed run; reset it first".into(),
            ));
        }
        self.advance_one()
    }

    pub fn reset(&mut self) -> Result<()> {
        self.state = self.model.initial_state()?;
        self.time_s = self.initial_time_s;
        self.step_index = 0;
        self.revision = self.revision.saturating_add(1);
        self.run_state = RunState::Paused;
        self.status = None;
        self.observations.clear();
        self.record_observation()
    }

    pub fn update_parameters(&mut self, parameters: physica_core::ParameterSet) -> Result<()> {
        let new_model = self.model.with_parameters(parameters)?;
        self.parameters = Arc::new(new_model.parameters().clone());
        self.model = new_model;
        self.reset()
    }

    pub fn snapshot(&self) -> SimulationSnapshot {
        SimulationSnapshot {
            revision: self.revision,
            time_s: self.time_s,
            state: Arc::from(self.state.clone()),
            model_metadata: Arc::clone(&self.model_metadata),
            parameters: Arc::clone(&self.parameters),
            latest_sample: self.observations.last().cloned().map(Arc::new),
            observation_count: self.observations.len(),
            run_state: self.run_state,
            status: self.status.clone(),
            metadata: self.metadata.clone(),
        }
    }

    fn advance_one(&mut self) -> Result<()> {
        if self.observations.len() >= MAX_IN_MEMORY_OBSERVATIONS {
            let error = PhysicsError::Model(format!(
                "in-memory scientific output limit ({MAX_IN_MEMORY_OBSERVATIONS} samples) reached; export or reset before continuing"
            ));
            self.fail(error.to_string());
            return Err(error);
        }
        if self.max_steps.is_some_and(|max| self.step_index >= max) {
            self.run_state = RunState::Completed;
            return Ok(());
        }
        // Derive time from the integer tick, never accumulated additions.
        let next_index = self.step_index.saturating_add(1);
        let start_time = self.initial_time_s + self.step_index as f64 * self.dt_s;
        let result = self
            .stepper
            .advance(&*self.model, start_time, &self.state, self.dt_s)?;
        let next_time = self.initial_time_s + next_index as f64 * self.dt_s;
        if !next_time.is_finite() {
            return Err(PhysicsError::InvalidTime(
                "step index exceeds finite simulation time".into(),
            ));
        }
        self.state = result.state;
        self.step_index = next_index;
        self.time_s = next_time;
        self.revision = self.revision.saturating_add(1);
        self.record_observation()?;
        if self.max_steps.is_some_and(|max| self.step_index >= max) {
            self.run_state = RunState::Completed;
        }
        Ok(())
    }

    fn record_observation(&mut self) -> Result<()> {
        let values = self.model.observe(self.time_s, &self.state)?;
        if values.iter().any(|value| !value.value_si.is_finite()) {
            return Err(PhysicsError::InvalidState(
                "model returned non-finite observation".into(),
            ));
        }
        self.observations.push(ObservationSample {
            time_s: self.time_s,
            values,
            provenance: DataProvenance::Simulated,
        });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use approx::assert_abs_diff_eq;
    use physica_classical::{PendulumModel, PendulumParameters};

    use super::{RunState, SimulationSession};

    #[test]
    fn paused_single_step_advances_exactly_one_fixed_tick() {
        let model = PendulumModel::new(PendulumParameters::default()).expect("model");
        let mut session = SimulationSession::new(Box::new(model), 0.01, None).expect("session");
        assert_eq!(session.state(), RunState::Paused);
        session.step_once().expect("one step");
        assert_eq!(session.step_index(), 1);
        assert_abs_diff_eq!(session.time_s(), 0.01, epsilon = 1e-15);
        assert_eq!(session.snapshot().observation_count, 2);
    }

    #[test]
    fn run_completes_at_declared_step_limit() {
        let model = PendulumModel::new(PendulumParameters::default()).expect("model");
        let mut session = SimulationSession::new(Box::new(model), 0.01, Some(2)).expect("session");
        session.start();
        session.step_once().expect("first");
        assert_eq!(session.state(), RunState::Running);
        session.step_once().expect("second");
        assert_eq!(session.state(), RunState::Completed);
        assert!(session.step_once().is_err());
    }
}
