# coldseal-percolator

The risk rules of [Coldseal](https://coldseal.xyz) as a Rust library with no dependencies: equal-share haircut, profit and loss, funding and liquidation.

**The devnet program runs this code.** [coldseal-program](https://github.com/coldseal-hq/coldseal-program) depends on this crate and calls `haircut::payout` and the functions in `rules` on chain.

**Status:** devnet only, not audited.

| Module | Used by the program | What it holds |
|---|---|---|
| `haircut` | yes | `claim × available / owed` when the vault is short |
| `rules` | yes | notional, PnL, funding due, funding rate, maintenance check, liquidation fee |
| `position`, `vault` | no | the same rules applied off chain, for testing |

```sh
cargo test
```

The tests include the worked example and 20,000 random closes and liquidations checking that no tokens are created or lost.

See [docs/risk-engine.md](docs/risk-engine.md).

## Relation to Percolator

The equal-share haircut follows the idea in the public [Percolator](https://github.com/aeyakovenko/percolator) work by Anatoly Yakovenko. This is Coldseal's own implementation: it contains none of Percolator's code, does not have its side indices, and is not affiliated with it.

## License

[Apache-2.0](LICENSE)
