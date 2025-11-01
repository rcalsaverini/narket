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
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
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
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, Ord, PartialOrd)]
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
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct AssetId(pub u32);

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
}
