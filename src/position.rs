//! Isolated margin: a position can never lose more than its own margin.

use crate::rules::{self, notional};
use crate::{mul_div_up, RiskError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Long,
    Short,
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

impl Position {
    pub fn open(side: Side, size: u64, price: u64, leverage: u64, funding_index: i64) -> Result<Self, RiskError> {
        let cost = notional(size, price)?;
        if cost == 0 || leverage == 0 {
            return Err(RiskError::BadInput);
        }
        Ok(Self { side, size, entry_notional: cost, margin: mul_div_up(cost, 1, leverage)?, funding_index })
    }

    pub fn pnl(&self, price: u64) -> Result<i128, RiskError> {
        rules::pnl(self.side == Side::Long, self.size, self.entry_notional, price)
    }

    /// Funding the position owes. Negative means it receives.
    pub fn funding_due(&self, index: i64) -> i128 {
        rules::funding_due(self.side == Side::Long, self.size, index, self.funding_index)
    }

    pub fn equity(&self, price: u64, index: i64) -> Result<i128, RiskError> {
        Ok(self.margin as i128 + self.pnl(price)? - self.funding_due(index))
    }

    pub fn is_liquidatable(&self, price: u64, index: i64, maintenance_bps: u64) -> Result<bool, RiskError> {
        rules::below_maintenance(self.equity(price, index)?, notional(self.size, price)?, maintenance_bps)
    }
}
