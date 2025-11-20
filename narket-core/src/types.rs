//! Core type definitions for the Narket simulation engine.
//!
//! This module contains fundamental types used throughout the library:
//! - Identifiers (AgentId, AssetId, OrderId, etc.)
//! - Time representations (TimeStep)
//! - Value types (Price, Quantity, etc.)
//! - Action and observation types
//!
//! # Design Principles
//!
//! - **Type Safety**: Use newtype pattern to prevent mixing different ID types
//! - **Zero Cost**: Leverage Rust's zero-cost abstractions
//! - **Serialization**: All types support serde for data export
//!
//! # Examples
//!
//! ```
//! use narket_core::types::{AgentId, TimeStep, AssetId};
//! use std::collections::HashMap;
//!
//! let agent_id = AgentId(42);
//! let time = TimeStep(100);
//! let asset = AssetId(1);
//!
//! // Type safety prevents mixing different ID types
//! let mut agents: HashMap<AgentId, String> = HashMap::new();
//! agents.insert(agent_id, "Alice".to_string()); // OK
//! // agents.insert(asset, "Bob".to_string()); // Compile error!
//!
//! // Time steps can be compared
//! let t1 = TimeStep(10);
//! let t2 = TimeStep(20);
//! assert!(t1 < t2);
//! ```

use serde::{Deserialize, Serialize};

/// Unique identifier for an agent in the simulation.
///
/// This is a newtype wrapper around `usize` to provide type safety and prevent
/// mixing different types of identifiers. Using `usize` makes it natural for
/// indexing into agent collections.
///
/// # Examples
///
/// ```
/// use narket_core::types::AgentId;
/// use std::collections::HashMap;
///
/// let agent_id = AgentId(42);
/// println!("Agent {}", agent_id.0);
///
/// // Can be used as HashMap keys
/// let mut agents: HashMap<AgentId, String> = HashMap::new();
/// agents.insert(agent_id, "Alice".to_string());
/// ```
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct AgentId(pub usize);

/// Represents a discrete time step in the simulation.
///
/// Time steps are sequential and can be compared for ordering. Using `u64`
/// provides sufficient range for any realistic simulation duration.
///
/// # Examples
///
/// ```
/// use narket_core::types::TimeStep;
///
/// let t1 = TimeStep(10);
/// let t2 = TimeStep(20);
/// assert!(t1 < t2);
///
/// // Access the inner value
/// println!("Current time: {}", t1.0);
/// ```
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct TimeStep(pub u64);

/// Unique identifier for a tradeable asset.
///
/// Using `u32` provides ~4.3 billion possible assets while being more
/// memory-efficient than `usize` on 64-bit systems.
///
/// # Examples
///
/// ```
/// use narket_core::types::AssetId;
///
/// let asset = AssetId(1); // Asset 1
/// println!("Trading asset {}", asset.0);
/// ```
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct AssetId(pub u32);

// ============================================================================
// Order and Trade Types
// ============================================================================

/// Unique identifier for an order in the market.
///
/// Using `u64` provides platform-independent identifiers with sufficient range
/// for any realistic number of orders.
///
/// # Examples
///
/// ```
/// use narket_core::types::OrderId;
///
/// let order_id = OrderId(123);
/// println!("Order {}", order_id.0);
/// ```
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub struct OrderId(pub u64);

/// Error type for Price validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceError {
    /// Price is not a finite number (NaN or infinity).
    NotFinite,
    /// Price is not positive (zero or negative).
    NotPositive,
}

impl std::fmt::Display for PriceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PriceError::NotFinite => write!(f, "Price must be a finite number"),
            PriceError::NotPositive => write!(f, "Price must be positive"),
        }
    }
}

impl std::error::Error for PriceError {}

/// Represents a price, guaranteed to be positive and finite.
///
/// Prices must be strictly positive (> 0.0) and finite (not NaN or infinity).
/// The inner value is private to maintain this invariant.
///
/// # Examples
///
/// ```
/// use narket_core::types::Price;
///
/// // Valid price
/// let price = Price::new(100.5).unwrap();
/// assert_eq!(price.value(), 100.5);
///
/// // Invalid prices
/// assert!(Price::new(-10.0).is_err());
/// assert!(Price::new(0.0).is_err());
/// assert!(Price::new(f64::NAN).is_err());
/// assert!(Price::new(f64::INFINITY).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Price(f64);

impl Price {
    /// Creates a new Price if the value is positive and finite.
    ///
    /// # Errors
    ///
    /// Returns `PriceError::NotFinite` if value is NaN or infinite.
    /// Returns `PriceError::NotPositive` if value is zero or negative.
    pub fn new(value: f64) -> Result<Self, PriceError> {
        if !value.is_finite() {
            return Err(PriceError::NotFinite);
        }
        if value <= 0.0 {
            return Err(PriceError::NotPositive);
        }
        Ok(Price(value))
    }

    /// Returns the inner value of the price.
    pub fn value(&self) -> f64 {
        self.0
    }
}

/// Error type for Quantity validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantityError {
    /// Quantity is not a finite number (NaN or infinity).
    NotFinite,
    /// Quantity is not positive (zero or negative).
    NotPositive,
}

impl std::fmt::Display for QuantityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            QuantityError::NotFinite => write!(f, "Quantity must be a finite number"),
            QuantityError::NotPositive => write!(f, "Quantity must be positive"),
        }
    }
}

impl std::error::Error for QuantityError {}

/// Represents a quantity, guaranteed to be positive and finite.
///
/// Quantities must be strictly positive (> 0.0) and finite (not NaN or infinity).
/// The inner value is private to maintain this invariant.
///
/// # Examples
///
/// ```
/// use narket_core::types::Quantity;
///
/// // Valid quantity
/// let qty = Quantity::new(10.5).unwrap();
/// assert_eq!(qty.value(), 10.5);
///
/// // Invalid quantities
/// assert!(Quantity::new(-5.0).is_err());
/// assert!(Quantity::new(0.0).is_err());
/// assert!(Quantity::new(f64::NAN).is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct Quantity(f64);

impl Quantity {
    /// Creates a new Quantity if the value is positive and finite.
    ///
    /// # Errors
    ///
    /// Returns `QuantityError::NotFinite` if value is NaN or infinite.
    /// Returns `QuantityError::NotPositive` if value is zero or negative.
    pub fn new(value: f64) -> Result<Self, QuantityError> {
        if !value.is_finite() {
            return Err(QuantityError::NotFinite);
        }
        if value <= 0.0 {
            return Err(QuantityError::NotPositive);
        }
        Ok(Quantity(value))
    }

    /// Returns the inner value of the quantity.
    pub fn value(&self) -> f64 {
        self.0
    }
}

/// Side of an order: Buy or Sell.
///
/// # Examples
///
/// ```
/// use narket_core::types::OrderSide;
///
/// let buy = OrderSide::Buy;
/// let sell = OrderSide::Sell;
/// assert_ne!(buy, sell);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrderSide {
    /// A buy order (bid).
    Buy,
    /// A sell order (ask).
    Sell,
}

/// Represents a market order.
///
/// Orders contain all information needed for matching and execution.
/// All fields are public for easy access.
///
/// # Examples
///
/// ```
/// use narket_core::types::{Order, OrderId, OrderSide, AgentId, AssetId, Price, Quantity, TimeStep};
///
/// let order = Order {
///     id: OrderId(1),
///     agent_id: AgentId(42),
///     asset_id: AssetId(1),
///     side: OrderSide::Buy,
///     quantity: Quantity::new(10.0).unwrap(),
///     price: Price::new(100.0).unwrap(),
///     timestamp: TimeStep(0),
/// };
///
/// assert_eq!(order.id, OrderId(1));
/// assert_eq!(order.side, OrderSide::Buy);
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Order {
    /// Unique identifier for this order.
    pub id: OrderId,
    /// Agent who placed the order.
    pub agent_id: AgentId,
    /// Asset being traded.
    pub asset_id: AssetId,
    /// Buy or Sell.
    pub side: OrderSide,
    /// Quantity to trade.
    pub quantity: Quantity,
    /// Price per unit.
    pub price: Price,
    /// When the order was placed.
    pub timestamp: TimeStep,
}

/// Represents an executed trade.
///
/// Trades are immutable records of order matches and executions.
/// All fields are public for easy access.
///
/// # Examples
///
/// ```
/// use narket_core::types::{Trade, AgentId, AssetId, Price, Quantity, TimeStep};
///
/// let trade = Trade {
///     buyer_id: AgentId(1),
///     seller_id: AgentId(2),
///     asset_id: AssetId(1),
///     quantity: Quantity::new(5.0).unwrap(),
///     price: Price::new(100.0).unwrap(),
///     timestamp: TimeStep(10),
/// };
///
/// assert_eq!(trade.buyer_id, AgentId(1));
/// assert_eq!(trade.seller_id, AgentId(2));
/// ```
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Trade {
    /// Agent who bought.
    pub buyer_id: AgentId,
    /// Agent who sold.
    pub seller_id: AgentId,
    /// Asset that was traded.
    pub asset_id: AssetId,
    /// Quantity traded.
    pub quantity: Quantity,
    /// Price per unit.
    pub price: Price,
    /// When the trade was executed.
    pub timestamp: TimeStep,
}

// ============================================================================
// Observation and Outcome Types
// ============================================================================

/// Represents what an agent observes at a given time step.
///
/// This struct encapsulates all information available to an agent, including
/// market data, public states of other agents, and messages.
///
/// The generic parameters allow for flexible market observables and agent states.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Observation<M, P> {
    /// Current time step.
    pub time: TimeStep,
    /// Observables from the market (e.g., prices, order book depth).
    pub market_observables: M,
    /// Public states of other agents (e.g., visible actions, reputation).
    pub public_states: Vec<(AgentId, P)>,
    // messages: Vec<Message>, // TODO: Add when Message type is defined
}

/// Represents the outcome of an agent's action.
///
/// This enum covers all possible results of an action, including market
/// interactions, direct agent interactions, and errors.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActionOutcome {
    /// Outcome of a market-mediated action.
    Market(MarketOutcome),
    // Direct(DirectOutcome), // TODO: Add when Direct interactions are defined
    /// No outcome or action was a no-op.
    None,
}

/// Specific outcomes from market interactions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MarketOutcome {
    /// A trade was executed.
    TradeExecuted {
        /// Price at which the trade occurred.
        price: f64,
        /// Quantity traded.
        quantity: f64,
        /// ID of the counterparty (if known/public).
        counterparty: Option<AgentId>,
    },
    /// An order was accepted by the market.
    OrderAccepted(OrderId),
    /// An order was rejected by the market.
    OrderRejected(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    // AgentId tests
    #[test]
    fn test_agent_id_equality() {
        let id1 = AgentId(42);
        let id2 = AgentId(42);
        let id3 = AgentId(43);

        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_agent_id_hash() {
        let mut map = HashMap::new();
        map.insert(AgentId(1), "agent1");
        map.insert(AgentId(2), "agent2");

        assert_eq!(map.get(&AgentId(1)), Some(&"agent1"));
        assert_eq!(map.get(&AgentId(2)), Some(&"agent2"));
        assert_eq!(map.get(&AgentId(3)), None);
    }

    #[test]
    fn test_agent_id_copy() {
        let id1 = AgentId(42);
        let id2 = id1; // Copy
        assert_eq!(id1, id2);
        // id1 is still usable after copy
        assert_eq!(id1.0, 42);
    }

    // TimeStep tests
    #[test]
    fn test_timestep_equality() {
        let t1 = TimeStep(100);
        let t2 = TimeStep(100);
        let t3 = TimeStep(200);

        assert_eq!(t1, t2);
        assert_ne!(t1, t3);
    }

    #[test]
    fn test_timestep_ordering() {
        let t1 = TimeStep(10);
        let t2 = TimeStep(20);
        let t3 = TimeStep(30);

        assert!(t1 < t2);
        assert!(t2 > t1);
        assert!(t1 < t3);
        assert!(t3 > t2);
        assert_eq!(t1.cmp(&t2), std::cmp::Ordering::Less);
    }

    #[test]
    fn test_timestep_copy() {
        let t1 = TimeStep(100);
        let t2 = t1; // Copy
        assert_eq!(t1, t2);
        // t1 is still usable after copy
        assert_eq!(t1.0, 100);
    }

    // AssetId tests
    #[test]
    fn test_asset_id_equality() {
        let a1 = AssetId(1);
        let a2 = AssetId(1);
        let a3 = AssetId(2);

        assert_eq!(a1, a2);
        assert_ne!(a1, a3);
    }

    #[test]
    fn test_asset_id_hash() {
        let mut map = HashMap::new();
        map.insert(AssetId(1), "BTC");
        map.insert(AssetId(2), "ETH");

        assert_eq!(map.get(&AssetId(1)), Some(&"BTC"));
        assert_eq!(map.get(&AssetId(2)), Some(&"ETH"));
        assert_eq!(map.get(&AssetId(3)), None);
    }

    #[test]
    fn test_asset_id_copy() {
        let a1 = AssetId(1);
        let a2 = a1; // Copy
        assert_eq!(a1, a2);
        // a1 is still usable after copy
        assert_eq!(a1.0, 1);
    }

    // Type safety and zero overhead tests
    #[test]
    fn test_zero_overhead() {
        use std::mem::size_of;

        // Verify newtypes have same size as inner types (zero overhead)
        assert_eq!(size_of::<AgentId>(), size_of::<usize>());
        assert_eq!(size_of::<TimeStep>(), size_of::<u64>());
        assert_eq!(size_of::<AssetId>(), size_of::<u32>());
    }

    #[test]
    fn test_edge_cases() {
        // Zero values are valid
        let agent_zero = AgentId(0);
        let time_zero = TimeStep(0);
        let asset_zero = AssetId(0);

        assert_eq!(agent_zero.0, 0);
        assert_eq!(time_zero.0, 0);
        assert_eq!(asset_zero.0, 0);

        // Maximum values are valid
        let agent_max = AgentId(usize::MAX);
        let time_max = TimeStep(u64::MAX);
        let asset_max = AssetId(u32::MAX);

        assert_eq!(agent_max.0, usize::MAX);
        assert_eq!(time_max.0, u64::MAX);
        assert_eq!(asset_max.0, u32::MAX);
    }

    // OrderId tests
    #[test]
    fn test_order_id_equality() {
        let id1 = OrderId(1);
        let id2 = OrderId(1);
        let id3 = OrderId(2);

        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }

    #[test]
    fn test_order_id_hash() {
        let mut map = HashMap::new();
        map.insert(OrderId(1), "order1");
        map.insert(OrderId(2), "order2");

        assert_eq!(map.get(&OrderId(1)), Some(&"order1"));
        assert_eq!(map.get(&OrderId(2)), Some(&"order2"));
    }

    #[test]
    fn test_order_id_copy() {
        let id1 = OrderId(100);
        let id2 = id1;
        assert_eq!(id1, id2);
        assert_eq!(id1.0, 100);
    }

    // Price tests
    #[test]
    fn test_price_valid() {
        let price = Price::new(100.0).unwrap();
        assert_eq!(price.value(), 100.0);

        let price2 = Price::new(0.001).unwrap();
        assert_eq!(price2.value(), 0.001);

        let price3 = Price::new(1e10).unwrap();
        assert_eq!(price3.value(), 1e10);
    }

    #[test]
    fn test_price_negative() {
        assert_eq!(Price::new(-10.0), Err(PriceError::NotPositive));
        assert_eq!(Price::new(-0.001), Err(PriceError::NotPositive));
    }

    #[test]
    fn test_price_zero() {
        assert_eq!(Price::new(0.0), Err(PriceError::NotPositive));
    }

    #[test]
    fn test_price_nan() {
        assert_eq!(Price::new(f64::NAN), Err(PriceError::NotFinite));
    }

    #[test]
    fn test_price_infinity() {
        assert_eq!(Price::new(f64::INFINITY), Err(PriceError::NotFinite));
        assert_eq!(Price::new(f64::NEG_INFINITY), Err(PriceError::NotFinite));
    }

    #[test]
    fn test_price_comparison() {
        let p1 = Price::new(10.0).unwrap();
        let p2 = Price::new(20.0).unwrap();
        let p3 = Price::new(10.0).unwrap();

        assert!(p1 < p2);
        assert!(p2 > p1);
        assert_eq!(p1, p3);
    }

    #[test]
    fn test_price_value_access() {
        let price = Price::new(123.45).unwrap();
        assert_eq!(price.value(), 123.45);
    }

    // Quantity tests
    #[test]
    fn test_quantity_valid() {
        let qty = Quantity::new(10.0).unwrap();
        assert_eq!(qty.value(), 10.0);

        let qty2 = Quantity::new(0.5).unwrap();
        assert_eq!(qty2.value(), 0.5);
    }

    #[test]
    fn test_quantity_negative() {
        assert_eq!(Quantity::new(-5.0), Err(QuantityError::NotPositive));
    }

    #[test]
    fn test_quantity_zero() {
        assert_eq!(Quantity::new(0.0), Err(QuantityError::NotPositive));
    }

    #[test]
    fn test_quantity_nan() {
        assert_eq!(Quantity::new(f64::NAN), Err(QuantityError::NotFinite));
    }

    #[test]
    fn test_quantity_infinity() {
        assert_eq!(Quantity::new(f64::INFINITY), Err(QuantityError::NotFinite));
    }

    #[test]
    fn test_quantity_comparison() {
        let q1 = Quantity::new(5.0).unwrap();
        let q2 = Quantity::new(10.0).unwrap();

        assert!(q1 < q2);
        assert!(q2 > q1);
    }

    // OrderSide tests
    #[test]
    fn test_order_side_equality() {
        let buy1 = OrderSide::Buy;
        let buy2 = OrderSide::Buy;
        let sell = OrderSide::Sell;

        assert_eq!(buy1, buy2);
        assert_ne!(buy1, sell);
    }

    #[test]
    fn test_order_side_hash() {
        let mut map = HashMap::new();
        map.insert(OrderSide::Buy, "bids");
        map.insert(OrderSide::Sell, "asks");

        assert_eq!(map.get(&OrderSide::Buy), Some(&"bids"));
        assert_eq!(map.get(&OrderSide::Sell), Some(&"asks"));
    }

    // Order tests
    #[test]
    fn test_order_creation() {
        let order = Order {
            id: OrderId(1),
            agent_id: AgentId(42),
            asset_id: AssetId(1),
            side: OrderSide::Buy,
            quantity: Quantity::new(10.0).unwrap(),
            price: Price::new(100.0).unwrap(),
            timestamp: TimeStep(0),
        };

        assert_eq!(order.id, OrderId(1));
        assert_eq!(order.agent_id, AgentId(42));
        assert_eq!(order.asset_id, AssetId(1));
        assert_eq!(order.side, OrderSide::Buy);
        assert_eq!(order.quantity.value(), 10.0);
        assert_eq!(order.price.value(), 100.0);
        assert_eq!(order.timestamp, TimeStep(0));
    }

    #[test]
    fn test_order_fields_access() {
        let order = Order {
            id: OrderId(123),
            agent_id: AgentId(1),
            asset_id: AssetId(2),
            side: OrderSide::Sell,
            quantity: Quantity::new(5.0).unwrap(),
            price: Price::new(50.0).unwrap(),
            timestamp: TimeStep(100),
        };

        // All fields are public and accessible
        assert_eq!(order.id.0, 123);
        assert_eq!(order.agent_id.0, 1);
        assert_eq!(order.asset_id.0, 2);
        assert_eq!(order.quantity.value(), 5.0);
        assert_eq!(order.price.value(), 50.0);
        assert_eq!(order.timestamp.0, 100);
    }

    #[test]
    fn test_order_clone() {
        let order1 = Order {
            id: OrderId(1),
            agent_id: AgentId(1),
            asset_id: AssetId(1),
            side: OrderSide::Buy,
            quantity: Quantity::new(10.0).unwrap(),
            price: Price::new(100.0).unwrap(),
            timestamp: TimeStep(0),
        };

        let order2 = order1.clone();
        assert_eq!(order1, order2);
    }

    // Trade tests
    #[test]
    fn test_trade_creation() {
        let trade = Trade {
            buyer_id: AgentId(1),
            seller_id: AgentId(2),
            asset_id: AssetId(1),
            quantity: Quantity::new(5.0).unwrap(),
            price: Price::new(100.0).unwrap(),
            timestamp: TimeStep(10),
        };

        assert_eq!(trade.buyer_id, AgentId(1));
        assert_eq!(trade.seller_id, AgentId(2));
        assert_eq!(trade.asset_id, AssetId(1));
        assert_eq!(trade.quantity.value(), 5.0);
        assert_eq!(trade.price.value(), 100.0);
        assert_eq!(trade.timestamp, TimeStep(10));
    }

    #[test]
    fn test_trade_fields_access() {
        let trade = Trade {
            buyer_id: AgentId(10),
            seller_id: AgentId(20),
            asset_id: AssetId(3),
            quantity: Quantity::new(7.5).unwrap(),
            price: Price::new(125.0).unwrap(),
            timestamp: TimeStep(50),
        };

        // All fields are public and accessible
        assert_eq!(trade.buyer_id.0, 10);
        assert_eq!(trade.seller_id.0, 20);
        assert_eq!(trade.asset_id.0, 3);
        assert_eq!(trade.quantity.value(), 7.5);
        assert_eq!(trade.price.value(), 125.0);
        assert_eq!(trade.timestamp.0, 50);
    }

    #[test]
    fn test_trade_clone() {
        let trade1 = Trade {
            buyer_id: AgentId(1),
            seller_id: AgentId(2),
            asset_id: AssetId(1),
            quantity: Quantity::new(5.0).unwrap(),
            price: Price::new(100.0).unwrap(),
            timestamp: TimeStep(10),
        };

        let trade2 = trade1.clone();
        assert_eq!(trade1, trade2);
    }

    // Error display tests
    #[test]
    fn test_price_error_display() {
        let err1 = PriceError::NotFinite;
        let err2 = PriceError::NotPositive;

        assert_eq!(format!("{}", err1), "Price must be a finite number");
        assert_eq!(format!("{}", err2), "Price must be positive");
    }

    #[test]
    fn test_quantity_error_display() {
        let err1 = QuantityError::NotFinite;
        let err2 = QuantityError::NotPositive;

        assert_eq!(format!("{}", err1), "Quantity must be a finite number");
        assert_eq!(format!("{}", err2), "Quantity must be positive");
    }

    // Observation and Outcome tests
    #[test]
    fn test_observation_creation() {
        let obs = Observation {
            time: TimeStep(10),
            market_observables: "MarketData".to_string(),
            public_states: vec![(AgentId(1), "AgentState".to_string())],
        };

        assert_eq!(obs.time, TimeStep(10));
        assert_eq!(obs.market_observables, "MarketData");
        assert_eq!(obs.public_states.len(), 1);
    }

    #[test]
    fn test_observation_serialization() {
        let obs: Observation<f64, String> = Observation {
            time: TimeStep(10),
            market_observables: 100.0,
            public_states: vec![],
        };

        let json = serde_json::to_string(&obs).unwrap();
        let deserialized: Observation<f64, String> = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.time, TimeStep(10));
        assert_eq!(deserialized.market_observables, 100.0);
    }

    #[test]
    fn test_action_outcome_variants() {
        let market_outcome = ActionOutcome::Market(MarketOutcome::OrderAccepted(OrderId(1)));
        let none_outcome = ActionOutcome::None;

        match market_outcome {
            ActionOutcome::Market(MarketOutcome::OrderAccepted(id)) => assert_eq!(id, OrderId(1)),
            _ => panic!("Wrong variant"),
        }

        match none_outcome {
            ActionOutcome::None => (),
            _ => panic!("Wrong variant"),
        }
    }

    #[test]
    fn test_market_outcome_serialization() {
        let outcome = MarketOutcome::TradeExecuted {
            price: 100.0,
            quantity: 10.0,
            counterparty: Some(AgentId(2)),
        };

        let json = serde_json::to_string(&outcome).unwrap();
        let deserialized: MarketOutcome = serde_json::from_str(&json).unwrap();

        match deserialized {
            MarketOutcome::TradeExecuted {
                price,
                quantity,
                counterparty,
            } => {
                assert_eq!(price, 100.0);
                assert_eq!(quantity, 10.0);
                assert_eq!(counterparty, Some(AgentId(2)));
            }
            _ => panic!("Wrong variant"),
        }
    }
}
