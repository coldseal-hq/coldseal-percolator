use coldseal_percolator::haircut::payout;
use coldseal_percolator::position::{Position, Side};
use coldseal_percolator::rules::funding_rate;
use coldseal_percolator::vault::Vault;
use coldseal_percolator::{RiskError, MAINTENANCE_BPS, ONE};

#[test]
fn winners_share_a_shortfall_equally() {
    // $100 owed, $55 available.
    for (claim, expected) in [(60, 33_000_000), (30, 16_500_000), (10, 5_500_000)] {
        assert_eq!(payout(claim * ONE, 55 * ONE, 100 * ONE).unwrap(), expected);
    }
}

#[test]
fn paying_one_winner_does_not_change_the_share_of_the_next() {
    let (mut available, mut owed) = (55 * ONE, 100 * ONE);
    for claim in [60 * ONE, 30 * ONE, 10 * ONE] {
        let paid = payout(claim, available, owed).unwrap();
        assert_eq!(paid, claim / 100 * 55);
        available -= paid;
        owed -= claim;
    }
    assert_eq!(available, 0);
}

#[test]
fn a_loss_stops_at_the_margin() {
    let position = Position::open(Side::Long, 2 * ONE, 100 * ONE, 10, 0).unwrap();
    let mut vault = Vault { pool: 1_000 * ONE, insurance: 0 };
    let closed = vault.close(position, 50 * ONE, 0, 0).unwrap();
    assert_eq!(closed.returned, 0);
    assert_eq!(vault.pool, 1_000 * ONE + position.margin);
}

#[test]
fn liquidation_needs_an_unhealthy_position() {
    let position = Position::open(Side::Long, ONE, 100 * ONE, 10, 0).unwrap();
    let mut vault = Vault { pool: 1_000 * ONE, insurance: 0 };
    assert_eq!(vault.liquidate(position, 100 * ONE, 0, MAINTENANCE_BPS, 0), Err(RiskError::Healthy));
    let (to_trader, reward) = vault.liquidate(position, 94 * ONE, 0, MAINTENANCE_BPS, 0).unwrap();
    assert!(to_trader < position.margin);
    assert!(reward > 0 && vault.insurance > 0);
}

#[test]
fn the_crowded_side_pays_funding() {
    assert_eq!(funding_rate(0, 0), 0);
    assert_eq!(funding_rate(10, 0), 100);
    assert_eq!(funding_rate(0, 10), -100);
    let short = Position::open(Side::Short, ONE, 100 * ONE, 5, 0).unwrap();
    assert!(short.funding_due(1_000) < 0);
}

/// Many random closes and liquidations: tokens are never created or destroyed.
#[test]
fn tokens_are_conserved_under_random_prices() {
    let mut seed: u64 = 0x5eed;
    let mut next = move |max: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % max
    };
    let mut vault = Vault { pool: 500 * ONE, insurance: 0 };
    for _ in 0..20_000 {
        let side = if next(2) == 0 { Side::Long } else { Side::Short };
        let entry = (50 + next(100)) * ONE;
        let position = Position::open(side, (1 + next(20)) * ONE, entry, 1 + next(10), 0).unwrap();
        let price = (1 + next(250)) * ONE;
        let before = vault.available() as u128 + position.margin as u128;
        let owed = next(5_000) * ONE;
        let out = if position.is_liquidatable(price, 0, MAINTENANCE_BPS).unwrap() {
            let (trader, liquidator) = vault.liquidate(position, price, 0, MAINTENANCE_BPS, owed).unwrap();
            trader + liquidator
        } else {
            vault.close(position, price, 0, owed).unwrap().returned
        };
        assert_eq!(vault.available() as u128 + out as u128, before);
        if vault.pool < 100 * ONE {
            vault.pool += 500 * ONE;
        }
    }
}
