//! The Coldseal risk rules, with no chain dependencies.
//!
//! The devnet program calls `haircut` and `rules` directly. `position` and
//! `vault` model the same rules off chain for testing.
//!
//! All prices, sizes and token amounts use 6 decimals.

#![forbid(unsafe_code)]

pub mod haircut;
pub mod position;
pub mod rules;
pub mod vault;

pub const ONE: u64 = 1_000_000;
pub const BPS: u64 = 10_000;
pub const MAINTENANCE_BPS: u64 = 500;
pub const LIQUIDATION_FEE_BPS: u64 = 100;
/// Hourly funding rate at full imbalance (6 decimals: 100 = 0.01%).
pub const FUNDING_K: i64 = 100;
pub const FUNDING_CAP: i64 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskError {
    /// An amount did not fit in 64 bits.
    Overflow,
    /// The position is not below its maintenance margin.
    Healthy,
    /// Size, price or leverage was zero.
    BadInput,
}

/// `a * b / c`, rounded down.
pub(crate) fn mul_div(a: u64, b: u64, c: u64) -> Result<u64, RiskError> {
    if c == 0 {
        return Err(RiskError::BadInput);
    }
    u64::try_from(a as u128 * b as u128 / c as u128).map_err(|_| RiskError::Overflow)
}

/// `a * b / c`, rounded up.
pub(crate) fn mul_div_up(a: u64, b: u64, c: u64) -> Result<u64, RiskError> {
    if c == 0 {
        return Err(RiskError::BadInput);
    }
    u64::try_from((a as u128 * b as u128).div_ceil(c as u128)).map_err(|_| RiskError::Overflow)
}
