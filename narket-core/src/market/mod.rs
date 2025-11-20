//! Market mechanisms and order book implementations.
//!
//! This module contains the core components for market simulation, including:
//! - `OrderBook`: Manages active orders in price-time priority.

pub mod order_book;
pub use order_book::OrderBook;
