//! Headless fixed-step run state and worker commands.
#![forbid(unsafe_code)]

mod session;
mod worker;

pub use session::{RecordedRun, RunState, SimulationSession, SimulationSnapshot};
pub use worker::{CommandError, RuntimeCommand, RuntimeEvent, RuntimeHandle, spawn_runtime};
