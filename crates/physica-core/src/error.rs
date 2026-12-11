use thiserror::Error;

/// Errors produced at model, parameter, and numerical boundaries.
#[derive(Debug, Error, Clone, PartialEq)]
pub enum PhysicsError {
    #[error("invalid parameter `{key}`: {reason}")]
    InvalidParameter { key: String, reason: String },
    #[error("invalid model state: {0}")]
    InvalidState(String),
    #[error("invalid simulation time or step: {0}")]
    InvalidTime(String),
    #[error("state dimension mismatch: expected {expected}, got {actual}")]
    StateDimension { expected: usize, actual: usize },
    #[error("derivative dimension mismatch: expected {expected}, got {actual}")]
    DerivativeDimension { expected: usize, actual: usize },
    #[error("non-finite value in {context} at index {index}")]
    NonFinite { context: &'static str, index: usize },
    #[error("unknown parameter `{0}`")]
    UnknownParameter(String),
    #[error("model error: {0}")]
    Model(String),
}

pub type Result<T> = std::result::Result<T, PhysicsError>;
