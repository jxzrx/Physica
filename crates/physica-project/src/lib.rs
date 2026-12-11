//! Human-readable, versioned project documents. These are not simulation checkpoints.
#![forbid(unsafe_code)]

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use physica_core::{ModelMetadata, ParameterSet, PhysicsError, Result};
use serde::{Deserialize, Serialize};

pub const CURRENT_SCHEMA_VERSION: u32 = 1;
pub const MAX_PROJECT_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhysicaProject {
    pub format: String,
    pub schema_version: u32,
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub model_id: String,
    pub model_version: u32,
    pub parameters: ParameterSet,
    pub dt_s: f64,
    pub max_steps: Option<u64>,
    pub data_provenance: String,
}

impl PhysicaProject {
    pub fn validate(&self, metadata: &ModelMetadata) -> Result<()> {
        if self.format != "physica" {
            return Err(PhysicsError::Model(
                "unsupported project format identifier".into(),
            ));
        }
        if self.schema_version != CURRENT_SCHEMA_VERSION {
            return Err(PhysicsError::Model(format!(
                "unsupported project schema version {}",
                self.schema_version
            )));
        }
        if self.project_id.is_empty() || self.project_id.len() > 128 {
            return Err(PhysicsError::Model(
                "project ID must be 1..=128 characters".into(),
            ));
        }
        if self.title.len() > 512 || self.description.len() > 16_384 {
            return Err(PhysicsError::Model(
                "project title or description exceeds size limit".into(),
            ));
        }
        if self.model_id != metadata.id || self.model_version != metadata.version {
            return Err(PhysicsError::Model(format!(
                "project model {} v{} does not match available model {} v{}",
                self.model_id, self.model_version, metadata.id, metadata.version
            )));
        }
        if !self.dt_s.is_finite() || self.dt_s <= 0.0 {
            return Err(PhysicsError::InvalidTime(
                "project timestep must be finite and positive seconds".into(),
            ));
        }
        if self.max_steps == Some(0) {
            return Err(PhysicsError::Model(
                "maximum step count must be positive when present".into(),
            ));
        }
        metadata.validate_parameters(&self.parameters)
    }
}

pub fn from_json(bytes: &[u8], metadata: &ModelMetadata) -> Result<PhysicaProject> {
    if bytes.len() as u64 > MAX_PROJECT_BYTES {
        return Err(PhysicsError::Model(
            "project file exceeds 8 MiB limit".into(),
        ));
    }
    // serde_json retains its default recursion guard. Never enable unbounded_depth
    // for project files supplied by users.
    let project: PhysicaProject = serde_json::from_slice(bytes)
        .map_err(|error| PhysicsError::Model(format!("invalid project JSON: {error}")))?;
    project.validate(metadata)?;
    Ok(project)
}

pub fn to_json(project: &PhysicaProject, metadata: &ModelMetadata) -> Result<Vec<u8>> {
    project.validate(metadata)?;
    serde_json::to_vec_pretty(project)
        .map_err(|error| PhysicsError::Model(format!("cannot encode project: {error}")))
}

/// Save by creating a temporary sibling and replacing the destination only
/// after the full encoded document has been written. Platform-specific crash
/// durability is not claimed until tested on that platform.
pub fn save_atomic(path: &Path, project: &PhysicaProject, metadata: &ModelMetadata) -> Result<()> {
    let bytes = to_json(project, metadata)?;
    if bytes.len() as u64 > MAX_PROJECT_BYTES {
        return Err(PhysicsError::Model(
            "encoded project exceeds 8 MiB limit".into(),
        ));
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .ok_or_else(|| PhysicsError::Model("destination has no filename".into()))?
        .to_string_lossy();
    let temporary = parent.join(format!(".{file_name}.physica.tmp"));
    let write_result = (|| -> std::io::Result<()> {
        let mut file = fs::File::create(&temporary)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary);
        return Err(PhysicsError::Model(format!(
            "failed to save project {}: {error}",
            path.display()
        )));
    }
    Ok(())
}

pub fn load(path: &Path, metadata: &ModelMetadata) -> Result<PhysicaProject> {
    let file_metadata = fs::metadata(path).map_err(|error| {
        PhysicsError::Model(format!("cannot stat project {}: {error}", path.display()))
    })?;
    if file_metadata.len() > MAX_PROJECT_BYTES {
        return Err(PhysicsError::Model(
            "project file exceeds 8 MiB limit".into(),
        ));
    }
    let bytes = fs::read(path).map_err(|error| {
        PhysicsError::Model(format!("cannot read project {}: {error}", path.display()))
    })?;
    from_json(&bytes, metadata)
}

pub fn sibling_temp_path(path: &Path) -> Option<PathBuf> {
    let parent = path.parent()?;
    let name = path.file_name()?.to_string_lossy();
    Some(parent.join(format!(".{name}.physica.tmp")))
}

#[cfg(test)]
mod tests {
    use physica_classical::PendulumModel;
    use physica_core::OdeModel;

    use super::{PhysicaProject, from_json, to_json};

    fn fixture() -> (PendulumModel, PhysicaProject) {
        let model = PendulumModel::new(Default::default()).expect("model");
        let project = PhysicaProject {
            format: "physica".into(),
            schema_version: 1,
            project_id: "test-project".into(),
            title: "Pendulum test".into(),
            description: String::new(),
            model_id: model.metadata().id.clone(),
            model_version: model.metadata().version,
            parameters: model.parameters().clone(),
            dt_s: 0.001,
            max_steps: Some(1000),
            data_provenance: "simulated".into(),
        };
        (model, project)
    }

    #[test]
    fn project_round_trips_through_json() {
        let (model, project) = fixture();
        let encoded = to_json(&project, model.metadata()).expect("encode");
        assert_eq!(
            from_json(&encoded, model.metadata()).expect("decode"),
            project
        );
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let (model, project) = fixture();
        let mut encoded =
            String::from_utf8(to_json(&project, model.metadata()).expect("encode")).expect("utf8");
        encoded.pop();
        encoded.push_str(",\"surprise\":true}");
        assert!(from_json(encoded.as_bytes(), model.metadata()).is_err());
    }
}
