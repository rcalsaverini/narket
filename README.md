# Narket

**Agent-Based Market Simulation Library**

Narket is a high-performance agent-based modeling (ABM) framework for simulating financial markets and economic systems. Built with Rust for speed and Python for ease of use, it enables researchers to model complex market dynamics with thousands of heterogeneous agents.

## Features

- 🚀 **High Performance**: Rust core enables large-scale simulations (1000+ agents, 10000+ time steps)
- 🔒 **Type Safe**: Rich type system prevents bugs and enables clear abstractions
- 🐍 **Python Interface**: Easy configuration, visualization, and analysis
- 🧪 **Extensible**: Plugin custom agents, markets, and policies
- 📊 **Built-in Analysis**: Comprehensive data collection and visualization tools
- 🔄 **Reproducible**: Deterministic simulations with seed control

## Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/rcalsaverini/narket.git
cd narket

# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install uv (fast Python package manager)
curl -LsSf https://astral.sh/uv/install.sh | sh

# Install maturin
uv tool install maturin

# Build and install Python package
cd narket-py
maturin develop
```

### Basic Usage

```python
import narket
import matplotlib.pyplot as plt

# Create random trading agents
agents = narket.create_random_agents(
    count=100,
    initial_cash=100000.0,
    initial_holdings=100.0,
    seed=42
)

# Configure simulation
config = narket.SimulationConfig(
    num_steps=1000,
    seed=42
)

# Run simulation
result = narket.run_simulation(config, agents)

# Visualize results
plt.plot(result.prices)
plt.title("Price Time Series")
plt.xlabel("Time Step")
plt.ylabel("Price")
plt.show()

# Analyze returns
print(f"Mean return: {result.returns.mean():.4f}")
print(f"Volatility: {result.returns.std():.4f}")
```

## Project Status

🚧 **Currently in Phase 1: Foundation** 🚧

We are building the core infrastructure for agent-based market simulation. See [TODO.md](TODO.md) for detailed task breakdown and progress.

## Documentation

### For Users

- **[Installation Guide](docs/installation.md)** - Setup and installation
- **[User Guide](docs/user_guide.md)** - How to use Narket (coming soon)
- **[Examples](examples/)** - Example simulations and notebooks
- **[API Reference](https://narket.readthedocs.io)** - Complete API documentation (coming soon)

### For Contributors

- **[Quick Start Guide](docs/guides/QUICK_START.md)** - Get started contributing in 5 minutes ⭐ **START HERE**
- **[Contribution Guide](docs/process/CONTRIBUTION_GUIDE.md)** - Complete development workflow
- **[Design Decisions Framework](docs/process/DESIGN_DECISIONS.md)** - How we document decisions
- **[DPE Template](docs/templates/DPE_TEMPLATE.md)** - Template for design documents
- **[Architecture Specification](docs/architecture/ARCHITECTURE_SPEC.md)** - System design and patterns
- **[Tech Stack](docs/architecture/TECH_STACK.md)** - Technology choices and rationale
- **[TODO](TODO.md)** - All project tasks organized by epic and user story

### Design-Plan-Execution (DPE) Process

Narket uses a structured DPE process to ensure quality and traceability:

1. **Select** a task from TODO.md
2. **Create** a branch and DPE document
3. **Design** your approach before coding
4. **Implement** with frequent, documented commits
5. **Update** DPE for every commit (append-only)
6. **Complete** all sections before PR

See [QUICK_START.md](docs/guides/QUICK_START.md) for a condensed guide or [CONTRIBUTION_GUIDE.md](docs/process/CONTRIBUTION_GUIDE.md) for complete details.

## Architecture

Narket uses a hybrid Rust + Python architecture:

```
┌─────────────────────────────────────┐
│     Python Interface Layer          │
│  (Configuration, Visualization)     │
└─────────────┬───────────────────────┘
              │ PyO3 Bindings
┌─────────────▼───────────────────────┐
│     Rust Simulation Engine          │
│  (Agents, Markets, Orchestration)   │
└─────────────────────────────────────┘
```

**Key Abstractions:**
- **Agents**: Autonomous entities with private state and policies
- **Markets**: Coordination mechanisms with hidden state and public observables
- **Policies**: Decision-making rules (static, adaptive, learning)
- **Simulation**: Orchestration layer managing time steps and interactions

See [ARCHITECTURE_SPEC.md](docs/architecture/ARCHITECTURE_SPEC.md) for detailed design.

## Project Structure

```
narket/
├── narket-core/              # Rust simulation engine
│   ├── src/
│   │   ├── agent/           # Agent abstractions and implementations
│   │   ├── market/          # Market mechanisms and order books
│   │   ├── policy/          # Decision-making policies
│   │   ├── simulation/      # Simulation orchestration
│   │   └── types/           # Core type definitions
│   └── Cargo.toml
│
├── narket-py/               # Python bindings
│   ├── src/lib.rs          # PyO3 bindings
│   ├── python/narket/      # Python package
│   └── pyproject.toml
│
├── examples/                # Example simulations
│   ├── simple_simulation.py
│   └── tutorial.ipynb
│
├── dpe/                     # Design-Plan-Execution documents
│   ├── README.md
│   └── DPE_*.md            # Individual DPE documents
│
└── docs/                    # Documentation
    └── ...
```

## Contributing

We welcome contributions! Whether you're fixing bugs, adding features, or improving documentation, your help is appreciated.

### Getting Started

1. **Read** [QUICK_START.md](docs/guides/QUICK_START.md) for a 5-minute overview
2. **Pick** a task from [TODO.md](TODO.md)
3. **Follow** the DPE process in [CONTRIBUTION_GUIDE.md](docs/process/CONTRIBUTION_GUIDE.md)
4. **Submit** a pull request with complete documentation

### Contribution Process

All contributors (human and AI) follow the same structured process:

1. Select task from TODO.md and mark as picked
2. Create feature branch with naming convention
3. Create DPE document from template
4. Write design plan before implementing
5. Implement with frequent commits
6. Update DPE document for every commit
7. Complete all DPE sections
8. Open PR using DPE as source for description

See [CONTRIBUTION_GUIDE.md](docs/process/CONTRIBUTION_GUIDE.md) for complete details.

## Development

### Setup

```bash
# Install Rust toolchain
rustup component add clippy rustfmt

# Install uv (fast Python package manager)
curl -LsSf https://astral.sh/uv/install.sh | sh

# Install maturin
uv tool install maturin

# Build Rust core
cd narket-core
cargo build
cargo test

# Build Python bindings
cd ../narket-py
maturin develop
uv run pytest
```

### Commands

```bash
# Rust
cargo build                    # Build
cargo test                     # Test
cargo clippy -- -D warnings    # Lint
cargo fmt                      # Format

# Python
maturin develop               # Build and install locally
uv run pytest                 # Test
uv run black python/          # Format
uv run mypy python/           # Type check
```

## Roadmap

### Phase 1: Foundation (Current)
- [x] Project structure and documentation
- [ ] Core type system
- [ ] Order book and market infrastructure
- [ ] Basic agent system
- [ ] Simulation orchestration
- [ ] Python bindings

### Phase 2: Features
- [ ] Learning policies (RL, GA)
- [ ] Multiple market types
- [ ] Agent-to-agent interactions
- [ ] Advanced data collection
- [ ] Visualization dashboard

### Phase 3: Advanced
- [ ] Multi-asset markets
- [ ] Network effects
- [ ] Institutional features
- [ ] Calibration tools
- [ ] Performance optimizations

See [TODO.md](TODO.md) for detailed task breakdown.

## License

[License TBD]

## Citation

If you use Narket in your research, please cite:

```bibtex
@software{narket,
  title = {Narket: Agent-Based Market Simulation Library},
  author = {[Authors TBD]},
  year = {2025},
  url = {https://github.com/your-org/narket}
}
```

## Acknowledgments

[TBD]

## Contact

- **Issues**: [GitHub Issues](https://github.com/your-org/narket/issues)
- **Discussions**: [GitHub Discussions](https://github.com/your-org/narket/discussions)
- **Email**: [TBD]

---

**Built with ❤️ using Rust and Python**

