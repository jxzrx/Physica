//! CSV export of retained scientific observations, never display previews.
use std::path::Path;

use physica_core::{ObservationSample, ParameterSet, PhysicsError, Result, RunMetadata};

/// Long-form CSV: metadata is repeated on each row to keep units, provenance,
/// model, solver and parameters attached when rows are copied into a report.
/// Values use Rust's round-tripping decimal formatter; no locale rounding.
pub fn observations_csv(
    metadata: &RunMetadata,
    parameters: &ParameterSet,
    samples: &[ObservationSample],
) -> Result<Vec<u8>> {
    if !metadata.dt_s.is_finite() || metadata.dt_s <= 0.0 || samples.is_empty() {
        return Err(PhysicsError::Model(
            "CSV export requires samples and a positive finite timestep".into(),
        ));
    }
    let parameters = serde_json::to_string(parameters)
        .map_err(|e| PhysicsError::Model(format!("cannot encode export parameters: {e}")))?;
    let mut output = String::from(
        "time_s,variable_id,value_si,unit,dimension,provenance,model_id,model_version,solver_id,solver_version,dt_s,build_version,parameters_json\r\n",
    );
    let mut last_time = None;
    let mut schema = std::collections::BTreeMap::new();
    for sample in samples {
        if !sample.time_s.is_finite()
            || last_time.is_some_and(|t| sample.time_s <= t)
            || sample.provenance != metadata.provenance
        {
            return Err(PhysicsError::Model(
                "CSV samples require increasing finite times and consistent provenance".into(),
            ));
        }
        last_time = Some(sample.time_s);
        let mut ids = std::collections::BTreeSet::new();
        for value in &sample.values {
            if !value.value_si.is_finite()
                || value.id.is_empty()
                || value.unit.is_empty()
                || !ids.insert(&value.id)
            {
                return Err(PhysicsError::Model(
                    "CSV observation is non-finite, ambiguous or missing metadata".into(),
                ));
            }
            let shape = (value.dimension, value.unit.as_str());
            if schema
                .insert(value.id.as_str(), shape)
                .is_some_and(|old| old != shape)
            {
                return Err(PhysicsError::Model(
                    "CSV variable units/dimensions changed during the run".into(),
                ));
            }
            let dimension = serde_json::to_string(&value.dimension)
                .map_err(|e| PhysicsError::Model(e.to_string()))?;
            let provenance = serde_json::to_string(&sample.provenance)
                .map_err(|e| PhysicsError::Model(e.to_string()))?;
            let fields = [
                sample.time_s.to_string(),
                value.id.clone(),
                value.value_si.to_string(),
                value.unit.clone(),
                dimension,
                provenance.trim_matches('"').into(),
                metadata.model_id.clone(),
                metadata.model_version.to_string(),
                metadata.solver_id.clone(),
                metadata.solver_version.clone(),
                metadata.dt_s.to_string(),
                metadata.build_version.clone(),
                parameters.clone(),
            ];
            for (index, field) in fields.iter().enumerate() {
                if index != 0 {
                    output.push(',');
                }
                output.push('"');
                output.push_str(&field.replace('"', "\"\""));
                output.push('"');
            }
            output.push_str("\r\n");
            if output.len() > 256 * 1024 * 1024 {
                return Err(PhysicsError::Model(
                    "CSV exceeds the 256 MiB export limit".into(),
                ));
            }
        }
    }
    Ok(output.into_bytes())
}

pub fn save_observations_csv(
    path: &Path,
    metadata: &RunMetadata,
    parameters: &ParameterSet,
    samples: &[ObservationSample],
) -> Result<()> {
    let bytes = observations_csv(metadata, parameters, samples)?;
    crate::save_bytes_atomic(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use physica_classical::PendulumModel;
    use physica_core::{DataProvenance, OdeModel};

    #[test]
    fn csv_preserves_precise_values_units_and_reproducibility_metadata() {
        let model = PendulumModel::new(Default::default()).expect("model");
        let metadata = RunMetadata {
            model_id: model.metadata().id.clone(),
            model_version: 1,
            solver_id: "rk4-fixed".into(),
            solver_version: "1".into(),
            dt_s: 0.01,
            build_version: "test".into(),
            provenance: DataProvenance::Simulated,
        };
        let samples = vec![ObservationSample {
            time_s: 0.0,
            values: model.observe(0.0, &[0.5, 0.0]).expect("observables"),
            provenance: DataProvenance::Simulated,
        }];
        let bytes = observations_csv(&metadata, model.parameters(), &samples).expect("csv");
        let text = String::from_utf8(bytes).expect("utf8");
        assert_eq!(text.lines().count(), 6);
        assert!(text.contains("\"0\",\"angle\",\"0.5\",\"rad\""));
        assert!(text.contains("\"simulated\",\"classical.simple-pendulum\",\"1\",\"rk4-fixed\""));
        assert!(text.contains("\"\"value_si\"\""));
        let mut invalid = samples.clone();
        invalid[0].values[0].value_si = f64::NAN;
        assert!(observations_csv(&metadata, model.parameters(), &invalid).is_err());
        assert!(
            observations_csv(
                &metadata,
                model.parameters(),
                &[samples[0].clone(), samples[0].clone()]
            )
            .is_err()
        );
    }
}
