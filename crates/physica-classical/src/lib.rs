//! Classical mechanics models, independent of GUI, rendering, and runtime.
#![forbid(unsafe_code)]

mod pendulum;

pub use pendulum::{PendulumModel, PendulumParameters};
