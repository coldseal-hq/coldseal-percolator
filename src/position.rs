//! Isolated margin: a position can never lose more than its own margin.

use crate::{mul_div, mul_div_up, RiskError, BPS, FUNDING_CAP, FUNDING_K, ONE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Long,
    Short,
}

impl Side {
    fn sign(self) -> i128 {
        match self {
            Side::Long => 1,
            Side::Short => -1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub side: Side,
    pub size: u64,
    pub entry_notional: u64,
    pub margin: u64,
    /// Market funding index when the position opened.
    pub funding_index: i64,
}

/// Quote value of `size` at `price`.
pub fn notional(size: u64, price: u64) -> Result<u64, RiskError> {
    mul_div(size, price, ONE)
}

impl Position {
    pub fn open(side: Side, size: u64, price: u64, leverage: u64, funding_index: i64) -> Result<Self, RiskError> {
        let cost = notional(size, price)?;
        if cost == 0 || leverage == 0 {
            return Err(RiskError::BadInput);
        }
        Ok(Self { side, size, entry_notional: cost, margin: mul_div_up(cost, 1, leverage)?, funding_index })
    }

    pub fn pnl(&self, price: u64) -> Result<i128, RiskError> {
        Ok(self.side.sign() * (notional(self.size, price)? as i128 - self.entry_notional as i128))
    }

    /// Funding the position owes. Negative means it receives.
    pub fn funding_due(&self, index: i64) -> i128 {
        self.side.sign() * (index as i128 - self.funding_index as i128) * self.size as i128 / ONE as i128
    }

    pub fn equity(&self, price: u64, index: i64) -> Result<i128, RiskError> {
        Ok(self.margin as i128 + self.pnl(price)? - self.funding_due(index))
    }

    pub fn is_liquidatable(&self, price: u64, index: i64, maintenance_bps: u64) -> Result<bool, RiskError> {
        let required = mul_div_up(notional(self.size, price)?, maintenance_bps, BPS)?;
        Ok(self.equity(price, index)? < required as i128)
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
