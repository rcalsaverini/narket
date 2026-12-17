# Narket

An exploration of type-safe agent-based modeling of financial markets in Rust.

**Maturity: Exploration (foundation only).** This repository is an unfinished research and engineering design, not a working market simulator.

## Implemented

- Rust workspace and the `narket-core` crate.
- Domain types for agent, asset and order identifiers, simulation time, prices, quantities, orders and actions in [types.rs](narket-core/src/types.rs).
- Type-level distinctions intended to prevent accidental mixing of identifiers and quantities.

The [agent](narket-core/src/agent/mod.rs), [market](narket-core/src/market/mod.rs) and [simulation](narket-core/src/simulation/mod.rs) modules currently document intended responsibilities rather than implement an engine.

## Design goals (not implemented)

- Heterogeneous agents with observation, policy, action and state-update interfaces.
- Pluggable market mechanisms, order books and matching algorithms.
- Simulation scheduling, data collection and reproducibility.
- Python bindings and analysis utilities.

There is no demonstrated large-scale performance, functioning Python API or runnable market simulation yet.

## Explore the code

With Rust and Cargo installed:

```sh
cargo test --workspace
```

See [TODO.md](TODO.md), [architecture specification](docs/architecture/ARCHITECTURE_SPEC.md) and [ABM research notes](docs/architecture/ABM_RESEARCH.md) for the planned system. The earlier [Toymarket.rs](https://github.com/rcalsaverini/toymarket.rs) project contains a smaller implemented market experiment.

## License

The original software is dual-licensed, at your option, under the [MIT License](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), matching the license declaration in narket-core/Cargo.toml.
