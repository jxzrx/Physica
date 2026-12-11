use physica_core::{
    Dimension, ModelMetadata, ModelParameter, Observable, OdeModel, ParameterSet, PhysicsError,
    Result, StateVariable, validate_state, validate_time,
};

/// SI parameter values for the nonlinear ideal simple pendulum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendulumParameters {
    pub length_m: f64,
    pub bob_mass_kg: f64,
    pub gravitational_acceleration_m_s2: f64,
    pub initial_angle_rad: f64,
}

impl Default for PendulumParameters {
    fn default() -> Self {
        Self {
            length_m: 1.0,
            bob_mass_kg: 1.0,
            gravitational_acceleration_m_s2: 9.80665,
            initial_angle_rad: 0.5,
        }
    }
}

/// Point-mass bob on a massless, inextensible rod; no drag, pivot friction,
/// drive, rod mass, or relativistic corrections.
///
/// With angle measured in radians from the vertically downward equilibrium,
/// positive counterclockwise, the equation is
/// `theta'' = -(g/L) sin(theta)`. State order is `[theta_rad, omega_rad_s]`.
pub struct PendulumModel {
    metadata: ModelMetadata,
    parameters: ParameterSet,
}

impl PendulumModel {
    pub const ID: &'static str = "classical.simple-pendulum";

    pub fn new(parameters: PendulumParameters) -> Result<Self> {
        let metadata = metadata();
        let set = ParameterSet::from_metadata(
            &metadata,
            [
                ("length".into(), parameters.length_m),
                ("bob_mass".into(), parameters.bob_mass_kg),
                ("gravity".into(), parameters.gravitational_acceleration_m_s2),
                ("initial_angle".into(), parameters.initial_angle_rad),
            ],
        )?;
        Ok(Self {
            metadata,
            parameters: set,
        })
    }

    pub fn parameters_typed(&self) -> PendulumParameters {
        PendulumParameters {
            length_m: self.parameters.get("length").unwrap_or_default(),
            bob_mass_kg: self.parameters.get("bob_mass").unwrap_or_default(),
            gravitational_acceleration_m_s2: self.parameters.get("gravity").unwrap_or_default(),
            initial_angle_rad: self.parameters.get("initial_angle").unwrap_or_default(),
        }
    }

    pub fn exact_period_s(&self) -> Result<f64> {
        let p = self.parameters_typed();
        let k = (0.5 * p.initial_angle_rad.abs()).sin();
        let integral = complete_elliptic_k_agm(k)?;
        Ok(4.0 * (p.length_m / p.gravitational_acceleration_m_s2).sqrt() * integral)
    }

    pub fn small_angle_period_s(&self) -> f64 {
        let p = self.parameters_typed();
        2.0 * std::f64::consts::PI * (p.length_m / p.gravitational_acceleration_m_s2).sqrt()
    }
}

impl OdeModel for PendulumModel {
    fn metadata(&self) -> &ModelMetadata {
        &self.metadata
    }
    fn parameters(&self) -> &ParameterSet {
        &self.parameters
    }

    fn with_parameters(&self, parameters: ParameterSet) -> Result<Box<dyn OdeModel>> {
        self.metadata.validate_parameters(&parameters)?;
        Ok(Box::new(Self {
            metadata: metadata(),
            parameters,
        }))
    }

    fn initial_state(&self) -> Result<Vec<f64>> {
        let state = vec![
            self.parameters.get("initial_angle").unwrap_or_default(),
            0.0,
        ];
        validate_state(2, &state)?;
        Ok(state)
    }

    fn derivative(&self, time_s: f64, state: &[f64], output: &mut [f64]) -> Result<()> {
        validate_time(time_s)?;
        validate_state(2, state)?;
        if output.len() != 2 {
            return Err(PhysicsError::DerivativeDimension {
                expected: 2,
                actual: output.len(),
            });
        }
        let length = self.parameters.get("length").unwrap_or_default();
        let gravity = self.parameters.get("gravity").unwrap_or_default();
        output[0] = state[1];
        output[1] = -(gravity / length) * state[0].sin();
        if output.iter().any(|value| !value.is_finite()) {
            return Err(PhysicsError::InvalidState(
                "pendulum derivative is non-finite".into(),
            ));
        }
        Ok(())
    }

    fn observe(&self, time_s: f64, state: &[f64]) -> Result<Vec<Observable>> {
        validate_time(time_s)?;
        validate_state(2, state)?;
        let p = self.parameters_typed();
        let kinetic = 0.5 * p.bob_mass_kg * p.length_m.powi(2) * state[1].powi(2);
        let potential =
            p.bob_mass_kg * p.gravitational_acceleration_m_s2 * p.length_m * (1.0 - state[0].cos());
        let energy = kinetic + potential;
        if !energy.is_finite() {
            return Err(PhysicsError::InvalidState(
                "pendulum energy is non-finite".into(),
            ));
        }
        Ok(vec![
            Observable {
                id: "angle".into(),
                label: "Angle".into(),
                value_si: state[0],
                dimension: Dimension::DIMENSIONLESS,
                unit: "rad".into(),
            },
            Observable {
                id: "angular_velocity".into(),
                label: "Angular velocity".into(),
                value_si: state[1],
                dimension: Dimension::inverse_time(),
                unit: "rad/s".into(),
            },
            Observable {
                id: "kinetic_energy".into(),
                label: "Kinetic energy".into(),
                value_si: kinetic,
                dimension: Dimension::energy(),
                unit: "J".into(),
            },
            Observable {
                id: "potential_energy".into(),
                label: "Potential energy".into(),
                value_si: potential,
                dimension: Dimension::energy(),
                unit: "J".into(),
            },
            Observable {
                id: "total_energy".into(),
                label: "Total energy".into(),
                value_si: energy,
                dimension: Dimension::energy(),
                unit: "J".into(),
            },
        ])
    }
}

fn metadata() -> ModelMetadata {
    ModelMetadata {
        id: PendulumModel::ID.into(),
        version: 1,
        title: "Nonlinear simple pendulum".into(),
        description: "A point-mass bob on an ideal massless rod, released from rest.".into(),
        assumptions: vec![
            "Point mass and massless, inextensible rod".into(),
            "Uniform constant gravitational field".into(),
            "No drag, pivot friction, or external drive".into(),
            "Angle is measured in radians from vertically downward equilibrium".into(),
        ],
        references: vec![
            "https://phys.libretexts.org/Courses/Prince_Georges_Community_College/General_Physics_I:_Classical_Mechanics/66:_Appendices/66.19:_The_Simple_Plane_Pendulum-_Exact_Solution".into(),
        ],
        parameters: vec![
            parameter("length", "Length", "Rod length", Dimension::LENGTH, "m", 1.0, Some(f64::MIN_POSITIVE)),
            parameter("bob_mass", "Bob mass", "Mass of the bob; affects energy but cancels from the equation of motion", Dimension::MASS, "kg", 1.0, Some(f64::MIN_POSITIVE)),
            parameter("gravity", "Gravity", "Gravitational acceleration magnitude", Dimension::acceleration(), "m/s²", 9.80665, Some(f64::MIN_POSITIVE)),
            parameter("initial_angle", "Initial angle", "Initial angle from downward vertical; released from rest", Dimension::DIMENSIONLESS, "rad", 0.5, None),
        ],
        state: vec![
            StateVariable { id: "angle".into(), label: "Angle".into(), dimension: Dimension::DIMENSIONLESS, unit: "rad".into() },
            StateVariable { id: "angular_velocity".into(), label: "Angular velocity".into(), dimension: Dimension::inverse_time(), unit: "rad/s".into() },
        ],
    }
}

fn parameter(
    id: &str,
    label: &str,
    description: &str,
    dimension: Dimension,
    unit: &str,
    default_si: f64,
    min_si: Option<f64>,
) -> ModelParameter {
    ModelParameter {
        id: id.into(),
        label: label.into(),
        description: description.into(),
        dimension,
        unit: unit.into(),
        default_si,
        min_si,
        max_si: None,
    }
}

/// Arithmetic-geometric mean evaluation of the complete elliptic integral
/// K(k), valid for 0 <= k < 1. The physical separatrix at k=1 has infinite
/// period and is deliberately rejected as an invalid finite-period query.
fn complete_elliptic_k_agm(k: f64) -> Result<f64> {
    if !k.is_finite() || !(0.0..1.0).contains(&k) {
        return Err(PhysicsError::InvalidParameter {
            key: "initial_angle".into(),
            reason: "finite-amplitude period requires |theta0| < pi radians".into(),
        });
    }
    let mut a = 1.0;
    let mut b = (1.0 - k * k).sqrt();
    for _ in 0..64 {
        let next_a = 0.5 * (a + b);
        let next_b = (a * b).sqrt();
        if (next_a - next_b).abs() <= 4.0 * f64::EPSILON * next_a {
            return Ok(std::f64::consts::PI / (2.0 * next_a));
        }
        a = next_a;
        b = next_b;
    }
    Err(PhysicsError::Model(
        "elliptic integral AGM did not converge".into(),
    ))
}

#[cfg(test)]
mod tests {
    use physica_core::OdeModel;
    use physica_integrators::{Rk4, Stepper};

    use super::{PendulumModel, PendulumParameters};

    #[test]
    fn zero_angle_remains_at_equilibrium() {
        let model = PendulumModel::new(PendulumParameters {
            initial_angle_rad: 0.0,
            ..Default::default()
        })
        .expect("valid parameters");
        let state = model.initial_state().expect("initial state");
        let mut derivative = vec![0.0; 2];
        model
            .derivative(0.0, &state, &mut derivative)
            .expect("derivative");
        assert_eq!(derivative, [0.0, 0.0]);
        let obs = model.observe(0.0, &state).expect("observations");
        assert_eq!(
            obs.iter()
                .find(|x| x.id == "total_energy")
                .map(|x| x.value_si),
            Some(0.0)
        );
    }

    #[test]
    fn finite_amplitude_period_exceeds_small_angle_period() {
        let model = PendulumModel::new(PendulumParameters {
            initial_angle_rad: 1.0,
            ..Default::default()
        })
        .expect("valid parameters");
        assert!(model.exact_period_s().expect("finite period") > model.small_angle_period_s());
    }

    #[test]
    fn numerical_period_converges_to_finite_amplitude_reference() {
        let model = PendulumModel::new(PendulumParameters {
            initial_angle_rad: 1.0,
            ..Default::default()
        })
        .expect("valid parameters");
        let exact = model.exact_period_s().expect("finite amplitude period");
        let coarse_error = (measure_period(&model, 0.04) - exact).abs();
        let fine_error = (measure_period(&model, 0.01) - exact).abs();
        assert!(
            fine_error < coarse_error / 2.0,
            "coarse error {coarse_error:e}, fine error {fine_error:e}"
        );
        assert!(fine_error < 5.0e-5, "fine period error {fine_error:e}");
    }

    #[test]
    fn restoring_acceleration_has_expected_sign() {
        let model = PendulumModel::new(PendulumParameters::default()).expect("model");
        let mut derivative = vec![0.0; 2];
        model
            .derivative(0.0, &[0.25, 0.0], &mut derivative)
            .expect("derivative");
        assert_eq!(derivative[0], 0.0);
        assert!(derivative[1] < 0.0);
    }

    #[test]
    fn rejects_non_positive_length() {
        let result = PendulumModel::new(PendulumParameters {
            length_m: 0.0,
            ..Default::default()
        });
        assert!(result.is_err());
    }

    fn measure_period(model: &PendulumModel, dt_s: f64) -> f64 {
        let mut state = model.initial_state().expect("initial state");
        let mut crossings_s = Vec::with_capacity(2);
        let max_steps = (4.0 / dt_s).ceil() as usize;
        for index in 0..max_steps {
            let time_s = index as f64 * dt_s;
            let next = Rk4
                .advance(model, time_s, &state, dt_s)
                .expect("finite pendulum step")
                .state;
            if state[0] * next[0] < 0.0 {
                let fraction = state[0] / (state[0] - next[0]);
                crossings_s.push(time_s + fraction * dt_s);
                if crossings_s.len() == 2 {
                    return 2.0 * (crossings_s[1] - crossings_s[0]);
                }
            }
            state = next;
        }
        panic!("did not observe two zero crossings within the reference horizon");
    }
}
