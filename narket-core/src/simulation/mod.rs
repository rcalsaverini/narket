//! Simulation orchestration and scheduling.
//!
//! This module coordinates the simulation execution:
//! - Simulation configuration and setup
//! - Time step scheduling
//! - Agent-market interaction coordination
//! - Data collection and export
//! - Result aggregation
//!
//! # Architecture
//!
//! The simulation follows this execution pattern:
//! 1. **Initialize**: Create agents and market
//! 2. **Step Loop**: For each time step:
//!    - Agents observe market state
//!    - Agents decide on actions
//!    - Market processes actions
//!    - Agents receive outcomes
//!    - Data is collected
//! 3. **Finalize**: Aggregate and export results
//!
//! # Scheduling Strategies
//!
//! The framework supports different agent activation patterns:
//! - **Sequential**: Agents act one at a time in fixed order
//! - **Random**: Agents act one at a time in random order
//! - **Synchronous**: All agents act simultaneously
//! - **Asynchronous**: Agents act based on events or time triggers
//!
//! # Data Collection
//!
//! The simulation collects:
//! - **Market Data**: Prices, volumes, spreads over time
//! - **Agent Data**: Wealth, positions, actions per agent
//! - **Aggregate Statistics**: Market efficiency, volatility, liquidity
//! - **Custom Metrics**: Extensible for research needs
//!
//! # Future Content
//!
//! - Simulation structure (Task 4.1.1)
//! - Step execution (Task 4.1.2)
//! - Scheduling strategies (Task 4.1.4)
//! - Data collection (Task 4.2.x)

// Simulation implementations will be added in subsequent tasks
