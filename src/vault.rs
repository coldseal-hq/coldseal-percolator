//! The shared pool that traders trade against.

use crate::haircut::payout;
use crate::position::{notional, Position};
use crate::{mul_div_up, RiskError, BPS, LIQUIDATION_FEE_BPS};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Vault {
    /// Liquidity that absorbs trader profit and loss.
    pub pool: u64,
    pub insurance: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closed {
    /// What goes back to the trader: remaining margin plus paid profit.
    pub returned: u64,
    /// Profit actually paid after the haircut.
    pub paid: u64,
}

impl Vault {
    pub fn available(&self) -> u64 {
        self.pool.saturating_add(self.insurance)
    }

    /// Closes a whole position. `owed` is the profit currently owed to all
    /// winners, including this one.
    pub fn close(&mut self, position: Position, price: u64, index: i64, owed: u64) -> Result<Closed, RiskError> {
        let net = position.pnl(price)? - position.funding_due(index);
        if net <= 0 {
            // The loss stops at the margin, so it never reaches another trader.
            let loss = (-net).min(position.margin as i128) as u64;
            self.pool = self.pool.checked_add(loss).ok_or(RiskError::Overflow)?;
            return Ok(Closed { returned: position.margin - loss, paid: 0 });
        }
        let profit = u64::try_from(net).map_err(|_| RiskError::Overflow)?;
        let paid = payout(profit, self.available(), owed)?;
        let from_pool = paid.min(self.pool);
        self.pool -= from_pool;
        self.insurance -= paid - from_pool;
        let returned = position.margin.checked_add(paid).ok_or(RiskError::Overflow)?;
        Ok(Closed { returned, paid })
    }

    /// Closes an unhealthy position. Half of the fee rewards the liquidator and
    /// half goes to insurance. Returns (to the trader, to the liquidator).
    pub fn liquidate(
        &mut self,
        position: Position,
        price: u64,
        index: i64,
        maintenance_bps: u64,
        owed: u64,
    ) -> Result<(u64, u64), RiskError> {
        if !position.is_liquidatable(price, index, maintenance_bps)? {
            return Err(RiskError::Healthy);
        }
        let closed = self.close(position, price, index, owed)?;
        let fee = mul_div_up(notional(position.size, price)?, LIQUIDATION_FEE_BPS, BPS)?.min(closed.returned);
        let reward = fee / 2;
        self.insurance = self.insurance.checked_add(fee - reward).ok_or(RiskError::Overflow)?;
        Ok((closed.returned - fee, reward))
    }
}
