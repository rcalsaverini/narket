# Tech Stack Decision for Narket

## Overview

Narket will use a **Rust + Python** hybrid architecture to balance performance, type safety, and ease of use.

## Requirements Analysis

### Must Have
- **Rich type system**: Support for complex abstractions (agent types, strategies, market mechanisms)
- **Fast simulations**: Handle many agents over thousands of iterations
- **Easy visualizations**: Interactive plots for price dynamics, distributions, and analysis

### Nice to Have
- Concurrency for parallel experiments
- Data analysis tooling
- Researcher-friendly interface

## Decision: Rust + Python

### Rust for Core Simulation Engine (`narket-core/`)

**Why Rust:**
- **Type system**: Traits, generics, and enums enable rich abstractions for agents, strategies, and market mechanisms
- **Performance**: Zero-cost abstractions crucial for ABM simulations with many agents
- **Memory safety**: Essential for complex state management (order books, agent memory, market state)
- **Concurrency**: Fearless parallelism for running multiple agents and Monte Carlo experiments
- **Predictable performance**: No GC pauses during critical simulation loops

**Key Libraries:**
- `polars` or `ndarray` - Efficient data structures for time series
- `rayon` - Data parallelism for agent updates
- `ordered-float` - Order book price levels
- `rand` - Reproducible random number generation
- `serde` - Serialization for experiment configuration

**Use Cases:**
- Agent types and behavior
- Order book implementation
- Market matching engine
- Simulation loop
- Statistical calculations

### Python for Interface/Visualization Layer (`narket-py/`)

**Why Python:**
- **Interop**: PyO3 provides seamless Rust bindings with minimal overhead
- **Visualization**: Rich ecosystem (matplotlib, plotly, bokeh, seaborn)
- **Data analysis**: pandas/polars for post-processing simulation results
- **Accessibility**: Lower barrier for researchers to configure experiments
- **Notebooks**: Jupyter integration for exploratory analysis
- **Rapid iteration**: Quick prototyping of new agent strategies

**Key Libraries:**
- `maturin` - Build Rust extensions for Python
- `matplotlib`/`plotly` - Visualization
- `pandas`/`polars` - Data manipulation
- `numpy` - Numerical operations
- `jupyter` - Interactive notebooks

**Use Cases:**
- High-level experiment configuration
- Visualization of results (price charts, distributions, stylized facts)
- Parameter sweeps and sensitivity analysis
- Statistical validation
- Research notebooks

## Alternatives Considered

### Haskell (Rejected)
**Pros:**
- Superior type system with strong guarantees
- Lazy evaluation for efficient data structures
- Elegant abstractions for functional modeling

**Cons:**
- Steeper learning curve
- Smaller ecosystem for scientific computing and visualization
- Less predictable performance characteristics
- Harder to integrate with Python ecosystem

### TypeScript (Rejected)
**Pros:**
- Good type system for JavaScript ecosystem
- Easy visualization with web technologies

**Cons:**
- Performance insufficient for large-scale ABM simulations
- Type system not as powerful as Rust for low-level abstractions
- Would still require separate high-performance backend
- Limited scientific computing ecosystem

### Python Only (Rejected)
**Pros:**
- Simplest development workflow
- NumPy/Numba can provide decent performance

**Cons:**
- Performance limitations for large-scale simulations
- Type system weaker (even with type hints)
- GIL limits parallelism
- Harder to enforce invariants at compile time

## Benefits of Hybrid Approach

1. **Performance where it matters**: Hot path (simulation loop) in Rust
2. **Flexibility where it helps**: Configuration and analysis in Python
3. **Best-in-class tools**: Rust's type system + Python's visualization
4. **Growing ecosystem**: Both languages have strong momentum
5. **Clear separation**: Core logic vs. user interface boundaries

## Development Workflow

1. **Core development**: Write simulation logic in Rust with tests
2. **Build bindings**: Use PyO3/maturin to expose Rust API to Python
3. **Python layer**: Write high-level wrappers and visualization tools
4. **Validation**: Run experiments from Python, validate results
5. **Iteration**: Refine Rust core based on usage patterns

## Next Steps

1. Set up Rust workspace for `narket-core`
2. Implement basic types (Agent, Order, Market)
3. Set up PyO3 bindings
4. Create Python package structure
5. Build simple end-to-end example
