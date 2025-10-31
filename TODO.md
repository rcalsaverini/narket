# Narket Development TODO

**Scope**: From zero to a simple simulation of agents making random decisions in a financial market with linear return impacts, with visualization capabilities.

---

## Epic 1: Project Foundation & Setup

### User Story 1.1: Initialize Rust Workspace
**As a developer**, I want a properly configured Rust workspace so that I can start implementing the core simulation engine.

- [X] **Task 1.1.1**: Create Rust workspace structure with `narket-core` crate
  - Completed by: AI Assistant (2025-10-31)
  - Branch: feature/E01-US1.1-T1.1.1-rust-workspace
  - DPE: dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
  - ✅ Initialize `Cargo.toml` workspace file
  - ✅ Create `narket-core/` directory with `Cargo.toml`
  - ✅ Set up basic dependencies: `rand`, `serde`, `ordered-float`
  - ✅ Configure workspace members
  - ✅ Verified clean build with no errors or warnings

- [ ] **Task 1.1.2**: Set up development tooling and CI configuration
  - Add `rustfmt.toml` for code formatting
  - Add `clippy.toml` for linting rules
  - Create `.gitignore` for Rust/Python artifacts
  - Set up basic GitHub Actions or CI pipeline (optional)

- [ ] **Task 1.1.3**: Create basic module structure in `narket-core/src/`
  - Create `types.rs` for common types
  - Create `agent/mod.rs` for agent abstractions
  - Create `market/mod.rs` for market abstractions
  - Create `simulation/mod.rs` for simulation orchestration
  - Update `lib.rs` to expose modules

### User Story 1.2: Define Core Type System
**As a developer**, I want fundamental types defined so that I can build agents and markets with type safety.

- [ ] **Task 1.2.1**: Implement basic identifier and time types in `types.rs`
  - Define `AgentId` as newtype wrapper around `usize`
  - Define `TimeStep` as newtype wrapper around `u64`
  - Define `AssetId` as newtype wrapper around `u32`
  - Implement `Debug`, `Clone`, `Copy`, `Hash`, `Eq` traits

- [ ] **Task 1.2.2**: Implement order and action types in `types.rs`
  - Define `OrderId` type
  - Define `Order` struct with fields: `id`, `agent_id`, `asset_id`, `quantity`, `price`, `side` (Buy/Sell)
  - Define `OrderSide` enum (Buy, Sell)
  - Define `Trade` struct for executed trades
  - Implement validation methods

- [ ] **Task 1.2.3**: Implement observation and outcome types in `types.rs`
  - Define `Observation` struct with market data fields
  - Define `ActionOutcome` enum for results of agent actions
  - Define `MarketSnapshot` struct for data collection
  - Add serialization support with `serde`

---

## Epic 2: Market Infrastructure

### User Story 2.1: Implement Order Book
**As a market**, I want an order book data structure so that I can match buy and sell orders efficiently.

- [ ] **Task 2.1.1**: Create order book data structure in `market/order_book.rs`
  - Define `OrderBook` struct with `BTreeMap` for bids and asks
  - Implement `new()` constructor
  - Implement `add_order()` method to insert orders
  - Implement `cancel_order()` method to remove orders
  - Add helper methods for best bid/ask

- [ ] **Task 2.1.2**: Implement order matching logic
  - Create `match_orders()` method for continuous double auction
  - Implement price-time priority matching algorithm
  - Generate `Trade` objects for matched orders
  - Remove filled orders from book
  - Handle partial fills

- [ ] **Task 2.1.3**: Add order book query methods
  - Implement `best_bid()` and `best_ask()` methods
  - Implement `mid_price()` calculation
  - Implement `spread()` calculation
  - Add `depth()` method for market depth at price levels
  - Add unit tests for all methods

### User Story 2.2: Implement Simple Market
**As a simulation**, I want a basic market implementation so that agents can submit orders and trades can occur.

- [ ] **Task 2.2.1**: Define market traits in `market/mod.rs`
  - Define `Market` trait with methods: `submit_order`, `process_orders`, `observables`
  - Define `MarketState` trait for internal state
  - Define `MarketObservables` trait for public data
  - Add documentation for trait methods

- [ ] **Task 2.2.2**: Implement `SimpleMarket` in `market/simple_market.rs`
  - Create `SimpleMarket` struct with single asset order book
  - Implement `Market` trait for `SimpleMarket`
  - Add `current_price` field (last trade price)
  - Add `price_history` as `VecDeque<f64>`
  - Implement state management methods

- [ ] **Task 2.2.3**: Implement market observables for `SimpleMarket`
  - Create `SimpleMarketObservables` struct
  - Include fields: `current_price`, `best_bid`, `best_ask`, `last_trade_volume`
  - Implement `observables()` method to generate snapshot
  - Add `Clone` and `Debug` traits
  - Add unit tests

- [ ] **Task 2.2.4**: Implement linear price impact model
  - Add `price_impact_coefficient` field to `SimpleMarket`
  - Implement `calculate_price_impact()` method based on order size
  - Update `process_orders()` to apply price impact after trades
  - Formula: `new_price = old_price * (1 + coefficient * net_order_flow)`
  - Add tests for price impact calculations

---

## Epic 3: Agent System

### User Story 3.1: Define Agent Abstractions
**As a developer**, I want agent traits and interfaces so that I can implement different agent types consistently.

- [ ] **Task 3.1.1**: Define core agent traits in `agent/mod.rs`
  - Define `Agent` trait with methods: `id()`, `observe()`, `decide()`, `update_state()`
  - Define `AgentState` trait for agent internal state
  - Define `Policy` trait with `choose_action()` method
  - Add trait bounds and documentation

- [ ] **Task 3.1.2**: Create base agent state structures in `agent/state.rs`
  - Define `BaseAgentState` struct with `cash` and `holdings` fields
  - Implement `AgentState` trait for `BaseAgentState`
  - Add methods: `total_wealth()`, `can_afford()`, `update_holdings()`
  - Implement `Clone` and `Debug` traits

### User Story 3.2: Implement Random Agent
**As a simulation**, I want agents that make random decisions so that I can test the market infrastructure.

- [ ] **Task 3.2.1**: Create random policy in `agent/policies/random.rs`
  - Define `RandomPolicy` struct with `rng` field
  - Implement `Policy` trait for `RandomPolicy`
  - Implement `choose_action()` to generate random orders
  - Parameters: `order_probability`, `max_quantity`, `price_range`
  - Add configuration struct for policy parameters

- [ ] **Task 3.2.2**: Implement `RandomAgent` in `agent/random_agent.rs`
  - Define `RandomAgent` struct with `id`, `state`, and `policy` fields
  - Implement `Agent` trait for `RandomAgent`
  - Implement `observe()` to capture market observables
  - Implement `decide()` to delegate to policy
  - Implement `update_state()` to process trade outcomes

- [ ] **Task 3.2.3**: Add agent factory and initialization
  - Create `create_random_agents()` helper function
  - Accept parameters: `count`, `initial_cash`, `initial_holdings`, `seed`
  - Return `Vec<RandomAgent>` with unique IDs
  - Add tests for agent creation

---

## Epic 4: Simulation Engine

### User Story 4.1: Implement Simulation Loop
**As a researcher**, I want a simulation orchestrator so that I can run multi-step market simulations.

- [ ] **Task 4.1.1**: Create simulation structure in `simulation/mod.rs`
  - Define `Simulation` struct with `market`, `agents`, `time_step`, `config` fields
  - Define `SimulationConfig` struct with `num_steps`, `seed`, `collect_data` fields
  - Implement `new()` constructor
  - Add builder pattern for configuration

- [ ] **Task 4.1.2**: Implement single simulation step
  - Implement `step()` method on `Simulation`
  - Collect market observables
  - Call `observe()` on all agents
  - Call `decide()` on all agents to get actions
  - Submit actions to market
  - Call `market.process_orders()` to execute trades
  - Update agent states with outcomes

- [ ] **Task 4.1.3**: Implement full simulation run
  - Implement `run()` method to execute multiple steps
  - Add loop for `num_steps` iterations
  - Call `step()` in each iteration
  - Handle errors gracefully
  - Return `SimulationResult` with collected data

- [ ] **Task 4.1.4**: Add sequential scheduler
  - Create `Scheduler` trait in `simulation/scheduler.rs`
  - Implement `SequentialScheduler` that processes agents in order
  - Integrate scheduler into simulation loop
  - Add randomized order option for fairness

### User Story 4.2: Implement Data Collection
**As a researcher**, I want simulation data collected automatically so that I can analyze results.

- [ ] **Task 4.2.1**: Create data collector in `simulation/data_collector.rs`
  - Define `DataCollector` struct with time series storage
  - Add fields: `prices`, `volumes`, `spreads`, `num_trades`
  - Implement `collect()` method called each step
  - Store market observables and aggregate statistics

- [ ] **Task 4.2.2**: Implement agent-level data collection
  - Add `agent_wealth` field as `HashMap<AgentId, Vec<f64>>`
  - Add `agent_holdings` field for position tracking
  - Collect per-agent data each step
  - Implement efficient storage (optional: sampling)

- [ ] **Task 4.2.3**: Create simulation result structure
  - Define `SimulationResult` struct with all collected data
  - Implement methods: `price_series()`, `returns()`, `volatility()`
  - Add serialization with `serde` for saving results
  - Implement `Debug` and display methods

---

## Epic 5: Python Bindings

### User Story 5.1: Set Up Python Package
**As a researcher**, I want a Python package so that I can run simulations from Python.

- [ ] **Task 5.1.1**: Initialize Python bindings crate
  - Create `narket-py/` directory
  - Create `Cargo.toml` with `pyo3` dependency
  - Set `crate-type = ["cdylib"]` for Python extension
  - Add `narket-core` as dependency

- [ ] **Task 5.1.2**: Set up maturin build system
  - Create `pyproject.toml` with maturin build backend
  - Configure package metadata (name, version, authors)
  - Add Python dependencies: `numpy`, `matplotlib`, `pandas`
  - Create `python/narket/__init__.py`

- [ ] **Task 5.1.3**: Create Python package structure
  - Create `python/narket/` directory
  - Create `__init__.py` with version and exports
  - Create `agents.py` for agent configuration
  - Create `markets.py` for market configuration
  - Create `analysis.py` for result analysis helpers

### User Story 5.2: Expose Core Functionality to Python
**As a Python user**, I want to configure and run simulations from Python so that I can use familiar tools.

- [ ] **Task 5.2.1**: Create PyO3 bindings in `narket-py/src/lib.rs`
  - Define `#[pymodule]` for `narket` module
  - Create `PySimulationConfig` wrapper class
  - Create `PySimulationResult` wrapper class
  - Implement conversion traits between Rust and Python types

- [ ] **Task 5.2.2**: Expose agent creation to Python
  - Create `PyRandomAgent` wrapper class
  - Implement `create_random_agents()` function in Python
  - Accept parameters as Python types (int, float, dict)
  - Return Python list of agent objects

- [ ] **Task 5.2.3**: Expose simulation execution to Python
  - Create `run_simulation()` function in Python module
  - Accept `config` and `agents` as parameters
  - Execute Rust simulation
  - Convert results to Python-friendly format (NumPy arrays)
  - Handle errors and convert to Python exceptions

- [ ] **Task 5.2.4**: Add result data access methods
  - Implement `prices()` method returning NumPy array
  - Implement `returns()` method with calculation
  - Implement `volumes()`, `spreads()` methods
  - Add `agent_wealth()` method with agent ID parameter
  - Ensure efficient data transfer (avoid copies where possible)

---

## Epic 6: Visualization & Analysis

### User Story 6.1: Create Visualization Tools
**As a researcher**, I want visualization functions so that I can understand simulation results.

- [ ] **Task 6.1.1**: Implement price plotting in `python/narket/analysis.py`
  - Create `plot_prices()` function accepting `SimulationResult`
  - Use matplotlib to plot price time series
  - Add labels, title, and grid
  - Return figure object for customization

- [ ] **Task 6.1.2**: Implement returns analysis plotting
  - Create `plot_returns()` function for return time series
  - Create `plot_return_distribution()` for histogram
  - Add normal distribution overlay for comparison
  - Calculate and display statistics (mean, std, skewness, kurtosis)

- [ ] **Task 6.1.3**: Implement market statistics visualization
  - Create `plot_volume()` function for trading volume
  - Create `plot_spread()` function for bid-ask spread
  - Create `plot_trades()` function for number of trades per step
  - Support subplots for combined visualization

- [ ] **Task 6.1.4**: Implement agent wealth visualization
  - Create `plot_agent_wealth()` function for wealth evolution
  - Support plotting multiple agents or aggregate statistics
  - Add percentile bands (10th, 50th, 90th)
  - Create `plot_wealth_distribution()` for final wealth histogram

### User Story 6.2: Add Statistical Analysis Functions
**As a researcher**, I want statistical analysis tools so that I can validate simulation results.

- [ ] **Task 6.2.1**: Implement basic statistics in `python/narket/analysis.py`
  - Create `calculate_statistics()` function for returns
  - Calculate: mean, std, min, max, skewness, kurtosis
  - Return as dictionary or pandas DataFrame
  - Add statistical tests (Jarque-Bera for normality)

- [ ] **Task 6.2.2**: Implement market efficiency metrics
  - Create `calculate_volatility()` function (rolling and overall)
  - Create `calculate_sharpe_ratio()` function
  - Create `autocorrelation()` function for returns
  - Create `volatility_clustering()` test

---

## Epic 7: Testing & Documentation

### User Story 7.1: Add Comprehensive Tests
**As a developer**, I want thorough tests so that I can ensure correctness and prevent regressions.

- [ ] **Task 7.1.1**: Write unit tests for order book
  - Test order insertion and cancellation
  - Test matching logic with various scenarios
  - Test edge cases (empty book, single order, large orders)
  - Test price-time priority

- [ ] **Task 7.1.2**: Write unit tests for market
  - Test order submission and processing
  - Test observable generation
  - Test price impact calculations
  - Test state updates

- [ ] **Task 7.1.3**: Write unit tests for agents
  - Test random policy action generation
  - Test agent state updates
  - Test wealth calculations
  - Test constraint validation (can't sell what you don't have)

- [ ] **Task 7.1.4**: Write integration tests for simulation
  - Test full simulation run with small number of steps
  - Test data collection accuracy
  - Test reproducibility with fixed seed
  - Test error handling

- [ ] **Task 7.1.5**: Write Python binding tests
  - Test Python API for creating agents
  - Test simulation execution from Python
  - Test result data access
  - Test error propagation from Rust to Python

### User Story 7.2: Create Documentation and Examples
**As a user**, I want clear documentation and examples so that I can understand how to use the library.

- [ ] **Task 7.2.1**: Write API documentation
  - Add Rust doc comments to all public types and functions
  - Add Python docstrings to all exposed functions
  - Include examples in documentation
  - Generate docs with `cargo doc`

- [ ] **Task 7.2.2**: Create basic usage example
  - Create `examples/simple_simulation.py` in Python
  - Demonstrate: creating agents, configuring simulation, running, plotting
  - Add comments explaining each step
  - Keep example under 50 lines for clarity

- [ ] **Task 7.2.3**: Create Rust example
  - Create `examples/simple_simulation.rs` in Rust
  - Demonstrate core API usage without Python
  - Show how to create custom agents
  - Add to `Cargo.toml` as example binary

- [ ] **Task 7.2.4**: Update README.md
  - Add project description and goals
  - Add installation instructions
  - Add quick start guide with code example
  - Add link to documentation
  - Add requirements and dependencies

- [ ] **Task 7.2.5**: Update AGENTS.md with development guide
  - Add setup commands (cargo build, maturin develop)
  - Add build commands
  - Add test commands (cargo test, pytest)
  - Add lint commands (cargo clippy, cargo fmt)
  - Document project structure

---

## Epic 8: Validation & Polish

### User Story 8.1: Validate Simulation Behavior
**As a researcher**, I want to validate that the simulation produces reasonable results so that I can trust the model.

- [ ] **Task 8.1.1**: Create validation script
  - Create `scripts/validate_simulation.py`
  - Run simulation with known parameters
  - Check that prices stay within reasonable bounds
  - Check that wealth is conserved (sum of cash + holdings value)
  - Check that no agent has negative cash (if constrained)

- [ ] **Task 8.1.2**: Test price impact model
  - Run simulations with different impact coefficients
  - Verify that larger orders cause larger price changes
  - Plot price impact vs. order size
  - Ensure linear relationship holds

- [ ] **Task 8.1.3**: Test random agent behavior
  - Verify that agents generate diverse actions
  - Check distribution of order sizes and prices
  - Ensure randomness is properly seeded
  - Test reproducibility with same seed

### User Story 8.2: Performance Optimization
**As a user**, I want fast simulations so that I can run large-scale experiments.

- [ ] **Task 8.2.1**: Add benchmarks
  - Create `benches/simulation_bench.rs` with criterion
  - Benchmark order book operations
  - Benchmark full simulation step
  - Benchmark data collection
  - Set performance baselines

- [ ] **Task 8.2.2**: Profile and optimize hot paths
  - Profile simulation with 100+ agents and 1000+ steps
  - Identify bottlenecks
  - Optimize order book operations if needed
  - Consider using object pools for frequently allocated objects

- [ ] **Task 8.2.3**: Add progress reporting for long simulations
  - Add optional progress callback to simulation
  - Integrate with Python `tqdm` for progress bars
  - Report estimated time remaining
  - Make progress reporting optional (zero overhead when disabled)

### User Story 8.3: Final Polish
**As a user**, I want a polished, professional library so that I can use it confidently.

- [ ] **Task 8.3.1**: Add logging support
  - Add `log` crate dependency
  - Add logging at key points (simulation start, errors, warnings)
  - Integrate with Python logging
  - Make logging configurable (levels, output)

- [ ] **Task 8.3.2**: Improve error messages
  - Review all error types
  - Add context to errors (which agent, which order, etc.)
  - Ensure Python errors are informative
  - Add error recovery suggestions where appropriate

- [ ] **Task 8.3.3**: Add configuration validation
  - Validate simulation config parameters (positive values, etc.)
  - Validate agent parameters
  - Provide clear error messages for invalid configs
  - Add helpful defaults

- [ ] **Task 8.3.4**: Create comprehensive example notebook
  - Create `examples/tutorial.ipynb` Jupyter notebook
  - Walk through complete workflow
  - Include multiple visualizations
  - Demonstrate parameter sensitivity
  - Add explanatory text and analysis

---

## Milestone Checklist

### Milestone 1: Core Infrastructure (Epics 1-2)
- [ ] Rust workspace initialized
- [ ] Core types defined
- [ ] Order book implemented and tested
- [ ] Simple market with linear price impact implemented

### Milestone 2: Agent System (Epic 3)
- [ ] Agent traits defined
- [ ] Random agent implemented
- [ ] Agent state management working

### Milestone 3: Simulation Engine (Epic 4)
- [ ] Simulation loop implemented
- [ ] Data collection working
- [ ] Can run multi-step simulations

### Milestone 4: Python Interface (Epic 5)
- [ ] Python bindings working
- [ ] Can run simulations from Python
- [ ] Results accessible as NumPy arrays

### Milestone 5: Analysis Tools (Epic 6)
- [ ] Price and returns visualization
- [ ] Statistical analysis functions
- [ ] Agent wealth tracking and plotting

### Milestone 6: Testing & Docs (Epic 7)
- [ ] Comprehensive test suite
- [ ] API documentation complete
- [ ] Examples and tutorials created

### Milestone 7: Production Ready (Epic 8)
- [ ] Validation complete
- [ ] Performance acceptable
- [ ] Error handling robust
- [ ] Ready for use

---

## Notes

- **Estimated Total Tasks**: 86 tasks across 8 epics
- **Development Order**: Follow epics in sequence; tasks within epics can sometimes be parallelized
- **Testing Strategy**: Write tests alongside implementation, not after
- **Commit Frequency**: Each task should be a single commit
- **Branch Strategy**: Consider feature branches for each user story
- **Code Review**: Review each epic before moving to next

## Success Criteria

The project is complete when:
1. ✅ A Python script can create random agents
2. ✅ A simulation can be configured and run for N steps
3. ✅ Agents submit random orders to a market
4. ✅ Market matches orders with linear price impact
5. ✅ Results can be visualized (price chart, returns distribution)
6. ✅ Simulation is reproducible with seeds
7. ✅ Code is tested and documented
8. ✅ Example notebook demonstrates full workflow
