use crate::types::{Order, OrderId, OrderSide, Price};
use ordered_float::OrderedFloat;
use std::collections::{BTreeMap, HashMap, VecDeque};

/// Represents an order book for a single asset.
///
/// The order book maintains active buy and sell orders, sorted by price and time.
/// Bids (buy orders) are sorted descending by price (highest bid first).
/// Asks (sell orders) are sorted ascending by price (lowest ask first).
/// Orders at the same price are sorted by time (FIFO).
#[derive(Debug, Clone, Default)]
pub struct OrderBook {
    /// Buy orders: Price -> List of orders at that price.
    /// We use OrderedFloat to allow f64 as keys.
    /// BTreeMap sorts keys in ascending order, so we iterate in reverse for bids.
    bids: BTreeMap<OrderedFloat<f64>, VecDeque<Order>>,

    /// Sell orders: Price -> List of orders at that price.
    asks: BTreeMap<OrderedFloat<f64>, VecDeque<Order>>,

    /// Index for fast lookup and removal by OrderId.
    /// Maps OrderId -> (Side, Price)
    order_index: HashMap<OrderId, (OrderSide, OrderedFloat<f64>)>,
}

impl OrderBook {
    /// Creates a new empty order book.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds an order to the order book.
    pub fn add_order(&mut self, order: Order) {
        let price = OrderedFloat(order.price.value());
        let id = order.id;
        let side = order.side;

        // Add to index
        self.order_index.insert(id, (side, price));

        // Add to bids or asks
        match side {
            OrderSide::Buy => {
                self.bids
                    .entry(price)
                    .or_insert_with(VecDeque::new)
                    .push_back(order);
            }
            OrderSide::Sell => {
                self.asks
                    .entry(price)
                    .or_insert_with(VecDeque::new)
                    .push_back(order);
            }
        }
    }

    /// Removes an order from the order book by its ID.
    /// Returns the removed order if found, None otherwise.
    pub fn remove_order(&mut self, order_id: OrderId) -> Option<Order> {
        if let Some((side, price)) = self.order_index.remove(&order_id) {
            let orders = match side {
                OrderSide::Buy => self.bids.get_mut(&price),
                OrderSide::Sell => self.asks.get_mut(&price),
            }?;

            // Find and remove the order from the deque
            // This is O(N) for orders at the same price, but usually N is small
            if let Some(idx) = orders.iter().position(|o| o.id == order_id) {
                let order = orders.remove(idx);

                // Clean up empty price levels
                if orders.is_empty() {
                    match side {
                        OrderSide::Buy => {
                            self.bids.remove(&price);
                        }
                        OrderSide::Sell => {
                            self.asks.remove(&price);
                        }
                    }
                }

                return order;
            }
        }
        None
    }

    /// Returns the best bid price (highest buy price).
    pub fn best_bid(&self) -> Option<Price> {
        self.bids
            .keys()
            .next_back()
            .map(|p| Price::new(p.0).unwrap())
    }

    /// Returns the best ask price (lowest sell price).
    pub fn best_ask(&self) -> Option<Price> {
        self.asks.keys().next().map(|p| Price::new(p.0).unwrap())
    }

    /// Returns a reference to an order if it exists.
    pub fn get_order(&self, order_id: OrderId) -> Option<&Order> {
        if let Some((side, price)) = self.order_index.get(&order_id) {
            let orders = match side {
                OrderSide::Buy => self.bids.get(price),
                OrderSide::Sell => self.asks.get(price),
            }?;

            return orders.iter().find(|o| o.id == order_id);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{AgentId, AssetId, Quantity, TimeStep};

    fn create_order(id: u64, side: OrderSide, price: f64, time: u64) -> Order {
        Order {
            id: OrderId(id),
            agent_id: AgentId(1),
            asset_id: AssetId(1),
            side,
            quantity: Quantity::new(1.0).unwrap(),
            price: Price::new(price).unwrap(),
            timestamp: TimeStep(time),
        }
    }

    #[test]
    fn test_add_and_get_order() {
        let mut book = OrderBook::new();
        let order = create_order(1, OrderSide::Buy, 100.0, 10);

        book.add_order(order.clone());

        assert_eq!(book.get_order(OrderId(1)), Some(&order));
        assert_eq!(book.best_bid().unwrap().value(), 100.0);
    }

    #[test]
    fn test_remove_order() {
        let mut book = OrderBook::new();
        let order = create_order(1, OrderSide::Buy, 100.0, 10);

        book.add_order(order.clone());
        let removed = book.remove_order(OrderId(1));

        assert_eq!(removed, Some(order));
        assert_eq!(book.get_order(OrderId(1)), None);
        assert!(book.best_bid().is_none());
    }

    #[test]
    fn test_bid_ordering() {
        let mut book = OrderBook::new();
        book.add_order(create_order(1, OrderSide::Buy, 100.0, 10));
        book.add_order(create_order(2, OrderSide::Buy, 110.0, 10)); // Higher price
        book.add_order(create_order(3, OrderSide::Buy, 90.0, 10));

        assert_eq!(book.best_bid().unwrap().value(), 110.0);
    }

    #[test]
    fn test_ask_ordering() {
        let mut book = OrderBook::new();
        book.add_order(create_order(1, OrderSide::Sell, 100.0, 10));
        book.add_order(create_order(2, OrderSide::Sell, 110.0, 10));
        book.add_order(create_order(3, OrderSide::Sell, 90.0, 10)); // Lower price

        assert_eq!(book.best_ask().unwrap().value(), 90.0);
    }

    #[test]
    fn test_time_priority() {
        let mut book = OrderBook::new();
        // Same price, different times
        let o1 = create_order(1, OrderSide::Buy, 100.0, 10);
        let o2 = create_order(2, OrderSide::Buy, 100.0, 20);

        book.add_order(o1);
        book.add_order(o2);

        // We can inspect internal state via iteration or just trust VecDeque behavior
        // But let's verify via removal order if we were matching (simulated)
        let best_price = OrderedFloat(100.0);
        let orders = book.bids.get(&best_price).unwrap();

        assert_eq!(orders[0].id, OrderId(1));
        assert_eq!(orders[1].id, OrderId(2));
    }
}
