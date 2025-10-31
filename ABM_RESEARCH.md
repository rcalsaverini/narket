# Agent-Based Models in Economics: Research Summary for Narket

## Overview

Agent-Based Models (ABMs) are computational simulation frameworks where autonomous agents interact according to defined rules, producing emergent macro-level phenomena from micro-level behaviors. In economics, ABMs offer an alternative to traditional equilibrium models by explicitly modeling heterogeneous agents, bounded rationality, and complex interactions.

## Key Characteristics

### 1. Heterogeneous Agents
- Each agent can have unique characteristics (wealth, preferences, strategies, memory)
- Agents maintain individual state and decision-making processes
- Population diversity drives realistic market dynamics

### 2. Bounded Rationality
- Agents use heuristics and adaptive learning rather than perfect optimization
- Limited information and computational capacity
- Realistic cognitive constraints (satisficing vs. maximizing)

### 3. Spatial and Network Structure
- Agents interact through networks (social, spatial, trading)
- Local interactions can produce global patterns
- Geography and topology matter for information diffusion

### 4. Emergence
- Macro patterns arise from micro interactions (e.g., market crashes, bubbles)
- System behavior not reducible to individual components
- Non-linear dynamics and feedback loops

### 5. Adaptive Behavior
- Learning mechanisms (reinforcement learning, genetic algorithms, imitation)
- Strategy evolution over time
- Path dependence and historical contingency

### 6. Discrete Time Steps
- Simulation proceeds in iterative rounds
- Agent actions, market clearing, and state updates occur each step
- Allows observation of dynamic processes

## Common Economic Applications

### Financial Markets
- **Price formation**: Order book dynamics, bid-ask spreads
- **Market microstructure**: High-frequency trading, liquidity
- **Asset price bubbles**: Herding behavior, momentum trading
- **Systemic risk**: Contagion, cascading failures
- **Volatility clustering**: Fat-tailed returns distributions

### Macroeconomics
- **Business cycles**: Aggregate fluctuations from firm interactions
- **Labor markets**: Job matching, unemployment dynamics
- **Monetary policy**: Interest rate transmission mechanisms
- **Innovation diffusion**: Technology adoption patterns

### Industrial Organization
- **Market structure evolution**: Entry, exit, and competition
- **Supply chain dynamics**: Production networks, bottlenecks
- **Firm growth**: Size distributions, productivity heterogeneity

### Behavioral Economics
- **Bounded rationality**: Rule-based decision making
- **Social learning**: Imitation, word-of-mouth effects
- **Fairness and reciprocity**: Ultimatum games, trust formation

## Typical Implementation Approaches

### Agent Architecture

```
Agent {
  - State: {wealth, inventory, beliefs, memory, strategy}
  - Perception: observe market/neighbors
  - Decision: action selection based on rules/learning
  - Action: submit orders, update prices, trade
}
```

### Core Components

#### 1. Agent Types
- **Traders**: Noise traders, fundamentalists, chartists, market makers
- **Firms**: Producers with production functions, pricing strategies
- **Households**: Consumers with utility functions, labor supply
- **Banks/Intermediaries**: Credit creation, risk management

#### 2. Market Mechanisms
- **Continuous double auction**: Limit order book matching
- **Call markets**: Batch clearing at equilibrium price
- **Bilateral bargaining**: Decentralized price discovery
- **Walrasian auctioneer**: Centralized price adjustment

#### 3. Interaction Protocols
- **Order submission**: Market/limit orders with price-time priority
- **Matching algorithms**: Pro-rata, FIFO, price-time priority
- **Clearing frequency**: Synchronous vs. asynchronous updates
- **Information dissemination**: Public prices, private signals

#### 4. Decision-Making Rules

**Zero Intelligence (ZI)**: Random actions within constraints
```
price = random(min_price, max_price)
quantity = random(min_quantity, max_quantity)
```

**Zero Intelligence Plus (ZIP)**: Adaptive pricing rules
```
if order_accepted:
    margin *= (1 + learning_rate)
else:
    margin *= (1 - learning_rate)
```

**Fundamentalist**: Value-based strategies
```
if price < fundamental_value:
    buy()
else:
    sell()
```

**Chartist/Technical**: Trend-following
```
if price_trend > 0:
    buy()
else:
    sell()
```

**Reinforcement Learning**: Update strategy weights based on rewards
```
strategy_weight[i] += learning_rate * (reward - avg_reward)
```

#### 5. Learning and Adaptation
- **Roth-Erev reinforcement learning**: Probabilistic strategy selection
- **Genetic algorithms**: Strategy evolution through selection/mutation
- **Social learning**: Copy successful neighbors
- **Bayesian updating**: Belief revision with new information

### Simulation Loop Pattern

```
Initialize:
  - Create agents with initial endowments
  - Set up market structure
  - Initialize data collection

For each time step:
  1. Agents observe environment
  2. Agents make decisions (parallel or sequential)
  3. Market processes orders/interactions
  4. Prices and allocations determined
  5. Agents update states (wealth, beliefs, strategies)
  6. Record statistics
  7. Optional: agent entry/exit, structural changes

Analyze:
  - Time series (prices, volumes, volatility)
  - Distributions (wealth, returns, firm sizes)
  - Network metrics (connectivity, centrality)
  - Emergent patterns (bubbles, crashes, stylized facts)
```

## Key Design Decisions for Narket

### 1. Agent Granularity
- **Individual level**: Each agent fully modeled (computationally expensive)
- **Representative agents**: Agent types with populations (scalable)
- **Hybrid**: Key agents individual, others aggregated

### 2. Time Representation
- **Discrete event**: Events drive simulation (variable time steps)
- **Fixed time steps**: Regular intervals (easier analysis)
- **Mixed**: Market clearing discrete, agent actions continuous

### 3. Randomness and Reproducibility
- **Seeded random number generators**: Reproducible experiments
- **Stochastic vs. deterministic**: Noise in decisions/arrivals
- **Monte Carlo**: Multiple runs for statistical significance

### 4. State Management
- **Centralized**: Global market state (easier consistency)
- **Distributed**: Agents maintain local views (realistic information)
- **Synchronization**: When and how agents see updates

### 5. Performance Optimization
- **Vectorization**: Batch process similar agents
- **Parallel execution**: Multi-threading/processing
- **Caching**: Store computed values (order book, statistics)
- **Event-driven**: Only update when changes occur

### 6. Validation and Calibration
- **Stylized facts**: Match empirical regularities (fat tails, volatility clustering)
- **Parameter sweeps**: Sensitivity analysis
- **Historical data**: Fit to real market data
- **Statistical tests**: Compare simulated vs. real distributions

## Implementation Technologies

### Languages
- **Python**: Flexibility, libraries (NumPy, pandas, Mesa)
- **Julia**: Performance, mathematical notation
- **Java**: Object-oriented, NetLogo platform
- **C++**: Maximum performance for large-scale

### Frameworks
- **Mesa**: Python ABM framework with built-in schedulers, data collection
- **NetLogo**: Visual modeling, built-in primitives
- **MASON**: Java, high performance
- **AgentPy**: Python, network-aware
- **Custom**: Full control, optimized for specific use case

### Data Structures
- **Order book**: Sorted dictionaries, heaps, or specialized structures
- **Agent population**: Arrays, lists, or hash maps
- **Networks**: Graph libraries (NetworkX, igraph)
- **Time series**: Circular buffers for recent history

## Essential Validation Criteria

ABMs should reproduce key **stylized facts** from real markets:

1. **Fat-tailed return distributions**: Returns more extreme than normal
2. **Volatility clustering**: High volatility periods persist
3. **Absence of autocorrelation**: Returns uncorrelated over time
4. **Long memory in volatility**: Volatility autocorrelated
5. **Volume-volatility correlation**: High volume with high volatility
6. **Asymmetric response**: Stronger reaction to negative shocks

## Recommended Starting Architecture for Narket

### Phase 1: Core Foundation
1. **Simple agent types**: Fundamentalists and noise traders
2. **Continuous double auction**: Limit order book
3. **Fixed time steps**: Regular market clearing
4. **Basic learning**: Price adjustment based on success
5. **Essential metrics**: Price, volume, volatility, returns

### Phase 2: Complexity
1. **Additional agent types**: Chartists, market makers
2. **Heterogeneous agents**: Distribution of parameters
3. **Advanced learning**: Reinforcement learning, strategy evolution
4. **Network effects**: Information diffusion, social learning
5. **Extended metrics**: Wealth distribution, order book depth

### Phase 3: Realism
1. **Multiple assets**: Portfolio formation, correlations
2. **Institutional features**: Circuit breakers, trading halts
3. **Market microstructure**: Tick sizes, order types
4. **Calibration**: Fit to real market data
5. **Scenarios**: Test interventions, policy experiments

## References and Further Reading

### Seminal Papers
- Santa Fe Artificial Stock Market (Arthur et al., 1997)
- Zero Intelligence Traders (Gode & Sunder, 1993)
- Heterogeneous Agent Models (Brock & Hommes, 1998)

### Books
- "Agent-Based Computational Economics" (Tesfatsion & Judd, 2006)
- "Agent-Based Models of Financial Markets" (LeBaron, 2006)
- "Simulating Economics" (Hamill & Gilbert, 2016)

### Key Concepts to Explore
- Order flow toxicity and adverse selection
- Market maker inventory management
- Limit order book modeling (Cont et al.)
- Flash crashes and market fragility
- Algorithmic trading strategies

---

**Summary for Narket Design**: Start with a simple double auction market with heterogeneous agents (fundamentalists, chartists, noise traders) using adaptive learning rules. Implement as discrete time steps with a centralized order book. Focus on reproducibility, modularity, and validation against stylized facts. Design for extensibility to add complexity (networks, multiple assets, institutional features) in future iterations.
