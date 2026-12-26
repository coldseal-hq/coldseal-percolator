# coldseal-percolator

The risk rules of [Coldseal](https://coldseal.xyz) as a small Rust library with no dependencies: isolated margin, an equal-share haircut, funding and liquidation.

**Status:** reference model. Not audited. Not the on-chain code.

```sh
cargo test
```

The tests include the worked example and 20,000 random closes and liquidations checking that no tokens are created or lost.

See [docs/risk-engine.md](docs/risk-engine.md) for the rules and how the model differs from the program.

Inspired by the public [Percolator](https://github.com/aeyakovenko/percolator) work. Not affiliated with it, and none of its code is used.
