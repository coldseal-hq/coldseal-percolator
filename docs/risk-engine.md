# Risk engine

## Rules

1. **Isolated margin.** A loss stops at the position's own margin.
2. **Haircut.** Profit is paid from the pool and insurance. If they cannot cover all winners, each is paid `claim × available / owed`.
3. **No forced closing of winners.** Positions stay open; the share can return to 1 as the vault recovers.
4. **Funding.** Hourly, from open interest imbalance. The crowded side pays.
5. **Liquidation.** Below 5% maintenance margin. The fee is 1% of position value, at most what the position returns.

## Example

| Winner | Owed | Paid with $55 available |
|---|---|---|
| A | $60 | $33.00 |
| B | $30 | $16.50 |
| C | $10 | $5.50 |

## Model and on-chain program

This crate is a model of the rules, not the code that runs on chain. The program is in [coldseal-program](https://github.com/coldseal-hq/coldseal-program). Differences:

- The model takes `owed` as an input. The program derives it from net profit per market side, so winners and losers on the same side offset and shares are approximate.
- The program handles partial closes, fees and several markets.

## Not built

Side indices, which would spread losses across one side of a market, are part of the design only.

## Background

The haircut idea follows the public [Percolator](https://github.com/aeyakovenko/percolator) work by Anatoly Yakovenko. Coldseal contains none of its code and is not affiliated with it. Percolator is experimental.
