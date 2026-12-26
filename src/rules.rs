//! The arithmetic the on-chain program calls. Each function is pure.

use crate::{mul_div, mul_div_up, RiskError, BPS, FUNDING_CAP, FUNDING_K, LIQUIDATION_FEE_BPS, ONE};

/// Quote value of `size` at `price`.
pub fn notional(size: u64, price: u64) -> Result<u64, RiskError> {
    mul_div(size, price, ONE)
}

/// Price profit or loss of a whole position.
pub fn pnl(long: bool, size: u64, entry_notional: u64, price: u64) -> Result<i128, RiskError> {
    let change = notional(size, price)? as i128 - entry_notional as i128;
    Ok(if long { change } else { -change })
}

/// Funding a position owes since it opened. Negative means it receives.
pub fn funding_due(long: bool, size: u64, index_now: i64, index_entry: i64) -> i128 {
    let due = (index_now as i128 - index_entry as i128) * size as i128 / ONE as i128;
    if long {
        due
    } else {
        -due
    }
}

/// Hourly funding rate from open interest. The crowded side pays.
pub fn funding_rate(long: u64, short: u64) -> i64 {
    let total = long as i128 + short as i128;
    if total == 0 {
        return 0;
    }
    let rate = FUNDING_K as i128 * (long as i128 - short as i128) / total;
    rate.clamp(-FUNDING_CAP as i128, FUNDING_CAP as i128) as i64
}

/// True when `equity` is below the maintenance margin of a position worth `value`.
pub fn below_maintenance(equity: i128, value: u64, maintenance_bps: u64) -> Result<bool, RiskError> {
    Ok(equity < mul_div_up(value, maintenance_bps, BPS)? as i128)
}

/// The fee never exceeds what the closed position returned.
pub fn liquidation_fee(value: u64, returned: u64) -> Result<u64, RiskError> {
    Ok(mul_div_up(value, LIQUIDATION_FEE_BPS, BPS)?.min(returned))
}
