use serde::{Deserialize, Serialize};

/// Exponents of the seven SI base dimensions in order: length, mass, time,
/// electric current, thermodynamic temperature, amount, luminous intensity.
/// Angle remains dimensionless in SI and is distinguished by the display unit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct Dimension(pub [i8; 7]);

impl Dimension {
    pub const DIMENSIONLESS: Self = Self([0; 7]);
    pub const LENGTH: Self = Self([1, 0, 0, 0, 0, 0, 0]);
    pub const MASS: Self = Self([0, 1, 0, 0, 0, 0, 0]);
    pub const TIME: Self = Self([0, 0, 1, 0, 0, 0, 0]);
    pub const CURRENT: Self = Self([0, 0, 0, 1, 0, 0, 0]);
    pub const TEMPERATURE: Self = Self([0, 0, 0, 0, 1, 0, 0]);
    pub const AMOUNT: Self = Self([0, 0, 0, 0, 0, 1, 0]);
    pub const LUMINOUS_INTENSITY: Self = Self([0, 0, 0, 0, 0, 0, 1]);

    pub const fn acceleration() -> Self {
        Self([1, 0, -2, 0, 0, 0, 0])
    }

    pub const fn velocity() -> Self {
        Self([1, 0, -1, 0, 0, 0, 0])
    }

    pub const fn energy() -> Self {
        Self([2, 1, -2, 0, 0, 0, 0])
    }

    pub const fn inverse_time() -> Self {
        Self([0, 0, -1, 0, 0, 0, 0])
    }
}
