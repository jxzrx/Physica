//! Full simulated preset recordings through project files, worker and CSV.
//! These integration checks complement the independent scientific review.
use std::{path::PathBuf, time::Duration};

use physica_classical::{OscillatorModel, OscillatorParameters, PendulumModel};
use physica_core::{DataProvenance, Dimension, OdeModel};
use physica_project::{from_json_supported, load_supported, observations_csv, save_atomic};
use physica_runtime::{RunState, RuntimeCommand, RuntimeEvent, SimulationSession, spawn_runtime};

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        loop {
            let index = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "physica-oscillator-workflow-{}-{index}",
                std::process::id()
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("cannot create fixture directory: {error}"),
            }
        }
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        if let Ok(entries) = std::fs::read_dir(&self.0) {
            for entry in entries.flatten() {
                let _ = std::fs::remove_file(entry.path());
            }
        }
        let _ = std::fs::remove_dir(&self.0);
    }
}

#[test]
fn every_oscillator_preset_round_trips_and_exports_its_full_completed_worker_recording() {
    let directory = TestDirectory::new();
    let pendulum = PendulumModel::new(Default::default()).expect("pendulum");
    let oscillator = OscillatorModel::new(Default::default()).expect("oscillator");
    let supported = [pendulum.metadata().clone(), oscillator.metadata().clone()];
    let presets = [
        (
            "harmonic",
            OscillatorParameters::default(),
            2000_u64,
            include_bytes!("../../../examples/oscillators/harmonic.physica").as_slice(),
        ),
        (
            "damped",
            OscillatorParameters {
                damping_coefficient_n_s_m: 0.8,
                ..Default::default()
            },
            2000,
            include_bytes!("../../../examples/oscillators/damped.physica").as_slice(),
        ),
        (
            "driven",
            OscillatorParameters {
                damping_coefficient_n_s_m: 0.8,
                drive_amplitude_n: 0.8,
                drive_angular_frequency_rad_s: 4.0,
                initial_position_m: 0.0,
                ..Default::default()
            },
            4000,
            include_bytes!("../../../examples/oscillators/driven.physica").as_slice(),
        ),
    ];
    for (name, parameters, steps, bytes) in presets {
        let model = OscillatorModel::new(parameters).expect("preset");
        // Hand-authored examples also check the external schema independently
        // of the serializer and provide runnable projects for the user.
        let project = from_json_supported(bytes, &supported).expect("example project");
        assert_eq!(project.project_id, format!("oscillator.{name}"));
        assert_eq!(project.model_id, model.metadata().id);
        assert_eq!(project.model_version, 1);
        assert_eq!(project.parameters, *model.parameters());
        assert_eq!(project.dt_s, 0.005);
        assert_eq!(project.max_steps, Some(steps));
        assert_eq!(project.data_provenance, DataProvenance::Simulated);
        let path = directory.0.join(format!("{name}.physica"));
        save_atomic(&path, &project, model.metadata()).expect("save authored preset");
        let loaded =
            load_supported(&path, &supported).expect("open through supported-model dispatch");
        assert_eq!(loaded, project);
        let replay = oscillator
            .with_parameters(loaded.parameters.clone())
            .expect("recreate");
        let mut reference =
            SimulationSession::new(Box::new(model), project.dt_s, project.max_steps)
                .expect("reference session");
        let worker = spawn_runtime(replay, loaded.dt_s, loaded.max_steps).expect("worker");
        // Never drain preview snapshots; scientific retention must survive coalescing.
        for _ in 0..steps {
            reference.step_once().expect("reference step");
            let id = worker
                .try_command(RuntimeCommand::StepOnce)
                .expect("queue step");
            assert!(matches!(
                worker.events().recv_timeout(Duration::from_secs(2)).expect("step completion"),
                RuntimeEvent::CommandFinished { request_id, result: Ok(()) } if request_id == id
            ));
        }
        assert_eq!(reference.state(), RunState::Completed);
        let (sender, receiver) = crossbeam_channel::bounded(1);
        let id = worker
            .try_command(RuntimeCommand::ReadObservations(sender))
            .expect("recording");
        assert!(matches!(
            worker.events().recv_timeout(Duration::from_secs(2)).expect("recording completion"),
            RuntimeEvent::CommandFinished { request_id, result: Ok(()) } if request_id == id
        ));
        let recording = receiver
            .recv_timeout(Duration::from_secs(2))
            .expect("full recording");
        assert_eq!(
            recording.samples,
            reference.observations(),
            "same-build replay of {name}"
        );
        assert_eq!(recording.parameters, loaded.parameters);
        assert_eq!(recording.samples.len(), steps as usize + 1);
        assert_eq!(recording.metadata.model_id, "classical.spring-oscillator");
        assert_eq!(recording.metadata.model_version, 1);
        assert_eq!(recording.metadata.solver_id, "rk4-fixed");
        assert_eq!(recording.metadata.solver_version, "1");
        for (index, sample) in recording.samples.iter().enumerate() {
            assert_eq!(sample.time_s, index as f64 * 0.005);
            assert_eq!(sample.provenance, DataProvenance::Simulated);
            assert_eq!(sample.values.len(), 12);
            assert!(sample.values.iter().all(|value| value.value_si.is_finite()));
            let position = sample
                .values
                .iter()
                .find(|v| v.id == "position_x")
                .expect("position");
            assert_eq!(position.unit, "m");
            assert_eq!(position.dimension, Dimension::LENGTH);
            for id in ["drive_power", "dissipated_power", "net_power"] {
                let power = sample.values.iter().find(|v| v.id == id).expect("power");
                assert_eq!(power.unit, "W");
                assert_eq!(power.dimension, Dimension([2, 1, -3, 0, 0, 0, 0]));
            }
        }
        let csv = observations_csv(
            &recording.metadata,
            &recording.parameters,
            &recording.samples,
        )
        .expect("full CSV");
        let csv = String::from_utf8(csv).expect("UTF8");
        assert_eq!(csv.lines().count(), 1 + (steps as usize + 1) * 12);
        assert!(csv.lines().skip(1).all(|row| row.contains(
            "\"simulated\",\"classical.spring-oscillator\",\"1\",\"rk4-fixed\",\"1\",\"0.005\""
        )));
        for id in [
            "position_x",
            "velocity_x",
            "acceleration_x",
            "total_energy",
            "net_power",
        ] {
            assert_eq!(
                csv.lines()
                    .filter(|row| row.contains(&format!(",\"{id}\",")))
                    .count(),
                steps as usize + 1
            );
        }
        assert!(csv.contains("\"\"damping_coefficient\"\""));
        assert!(csv.contains("\"\"drive_angular_frequency\"\""));
        assert!(!csv.contains("small_angle_reference"));
        worker.shutdown();
    }
}

#[test]
fn rejected_oscillator_reconfiguration_preserves_runtime_recording_and_reset_schema() {
    let model = OscillatorModel::new(Default::default()).expect("oscillator");
    let metadata = model.metadata().clone();
    let mut session = SimulationSession::new(Box::new(model), 0.005, None).expect("session");
    for _ in 0..20 {
        session.step_once().expect("step");
    }
    let before = session.recorded_run();
    let mut invalid_schema = metadata.clone();
    invalid_schema
        .parameters
        .iter_mut()
        .find(|p| p.id == "mass")
        .expect("mass")
        .min_si = None;
    let mut invalid = before.parameters.clone();
    invalid
        .set_from_metadata(&invalid_schema, "mass", -1.0)
        .expect("foreign schema");
    assert!(session.configure(invalid, 0.001, Some(10)).is_err());
    assert!(
        session
            .configure(before.parameters.clone(), f64::NAN, None)
            .is_err()
    );
    assert_eq!(session.recorded_run().samples, before.samples);
    assert_eq!(session.recorded_run().parameters, before.parameters);
    assert_eq!(session.recorded_run().generation, before.generation);
    assert_eq!(session.dt_s(), 0.005);
    assert_eq!(session.snapshot().max_steps, None);
    session.reset().expect("reset");
    assert_eq!(session.observations(), &before.samples[..1]);
    assert_eq!(session.recorded_run().generation, before.generation + 1);
    assert_eq!(session.snapshot().model_metadata.as_ref(), &metadata);
}
