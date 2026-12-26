//! When the vault cannot cover every winner, all winners get the same share.
//! No position is closed by force.

use crate::{mul_div, RiskError};

/// What one claim is paid: `claim * min(1, available / owed)`, rounded down.
pub fn payout(claim: u64, available: u64, owed: u64) -> Result<u64, RiskError> {
    let owed = owed.max(claim);
    if available >= owed {
        Ok(claim)
    } else {
        mul_div(claim, available, owed)
    }
}
