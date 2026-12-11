//! Classical mechanics models, independent of GUI, rendering, and runtime.
#![forbid(unsafe_code)]

mod oscillator;
mod pendulum;

pub use oscillator::{OscillatorModel, OscillatorParameters};
pub use pendulum::{PendulumModel, PendulumParameters};
