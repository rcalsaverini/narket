//! Agent abstractions and implementations.
//!
//! This module provides the core agent framework for the simulation:
//! - Agent traits defining behavior interface
//! - State management (private and public state)
//! - Policy abstractions for decision-making
//! - Concrete agent implementations
//!
//! # Architecture
//!
//! Agents in Narket follow an observe-decide-act pattern:
//! 1. **Observe**: Gather information from market and environment
//! 2. **Decide**: Apply policy to observations to determine action
//! 3. **Act**: Submit action to market
//! 4. **Update**: Receive outcome and update internal state
//!
//! # Agent Components
//!
//! An agent consists of:
//! - **Private State**: Internal information not visible to others (wealth, beliefs, strategy)
//! - **Public State**: Information disclosed to others (regulatory filings, public commitments)
//! - **Policy**: Decision-making rule mapping observations to actions
//! - **Identity**: Unique identifier for tracking and interaction
//!
//! # Future Content
//!
//! - Core agent traits (Task 3.1.1)
//! - Agent state structures (Task 3.1.2)
//! - Policy implementations (Task 3.2.x)
//! - Concrete agent types (Task 3.2.x)

// Agent implementations will be added in subsequent tasks
