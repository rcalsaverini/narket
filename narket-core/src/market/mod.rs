//! Market mechanisms and order matching.
//!
//! This module implements the market infrastructure:
//! - Market traits defining market behavior
//! - Order book data structures
//! - Order matching algorithms
//! - Price formation mechanisms
//! - Market observables (public information)
//!
//! # Architecture
//!
//! Markets in Narket maintain:
//! - **Hidden State**: Order books, internal matching state
//! - **Public Observables**: Prices, volumes, market statistics
//! - **Action Interface**: Order submission, cancellation
//! - **Outcome Generation**: Trade confirmations, rejections
//!
//! # Market Types
//!
//! The framework supports various market mechanisms:
//! - **Continuous Double Auction**: Continuous order matching with order books
//! - **Call Auction**: Periodic batch matching at clearing price
//! - **Dealer Market**: Market makers providing liquidity
//! - **Custom Mechanisms**: Extensible framework for research
//!
//! # Future Content
//!
//! - Order book structure (Task 2.1.1)
//! - Matching logic (Task 2.1.2)
//! - Market traits (Task 2.2.1)
//! - Market implementations (Task 2.2.2+)

// Market implementations will be added in subsequent tasks
