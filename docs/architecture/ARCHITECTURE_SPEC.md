# Narket Architecture Specification

## 1. Overview

Narket is an agent-based market simulation library designed for economic modeling and analysis. It provides a flexible framework for simulating markets with thousands of heterogeneous agents making decisions based on observations, policies, and private information.

### 1.1 Design Philosophy

- **Separation of Concerns**: Clear boundaries between agent logic, market mechanics, and simulation orchestration
- **Extensibility**: Support for custom agent types, market mechanisms, and interaction protocols
- **Performance**: Efficient execution for large-scale simulations (1000+ agents over 10000+ time steps)
- **Type Safety**: Leverage Rust's type system to enforce invariants and prevent invalid states
- **Ease of Use**: Python interface for configuration, execution, and analysis

### 1.2 Key Abstractions

1. **Agents**: Autonomous entities that observe, decide, and act
2. **Policies**: Decision-making rules mapping observations to actions
3. **Market**: Central coordination mechanism with hidden state and public observables
4. **Information**: Public vs. private data available to agents
5. **Simulation**: Orchestration layer managing time steps and interactions

---

## 2. Core Abstractions

### 2.1 Agent

An **Agent** is an autonomous entity that participates in the market by observing its environment and making decisions according to its policy.

#### 2.1.1 Agent Components

```rust
trait Agent {
    type PrivateState: AgentPrivateState;
    type PublicState: AgentPublicState;
    type Action: AgentAction;
    type Policy: AgentPolicy<Self>;
    
    fn id(&self) -> AgentId;
    fn private_state(&self) -> &Self::PrivateState;
    fn public_state(&self) -> &Self::PublicState;
    fn policy(&self) -> &Self::Policy;
    
    fn observe(&self, context: &ObservationContext) -> Observation;
    fn decide(&self, observation: Observation) -> Self::Action;
    fn update_state(&mut self, outcome: ActionOutcome);
}
```

#### 2.1.2 Private State

Agent's internal state not visible to other agents or the market:
- Wealth/capital
- Risk preferences
- Strategy parameters
- Belief models
- Memory/history
- Learning state

```rust
trait AgentPrivateState: Clone + Send + Sync {
    fn serialize(&self) -> PrivateStateSnapshot;
}

// Example: Producer Agent
struct ProducerPrivateState {
    total_wealth: f64,
    production_capacity: f64,
    cost_structure: CostFunction,
    inventory: HashMap<ResourceId, f64>,
    pricing_policy: PricingStrategy,
    target_profit_margin: f64,
}

// Example: Financial Trader Agent
struct TraderPrivateState {
    cash: f64,
    portfolio: HashMap<AssetId, f64>,
    risk_tolerance: f64,
    valuation_model: ValuationModel,
    trading_strategy: TradingStrategy,
}

// Example: Bank Agent
struct BankPrivateState {
    reserves: f64,
    loan_portfolio: Vec<LoanContract>,
    risk_assessment_model: RiskModel,
    lending_policy: LendingPolicy,
    interest_rate_policy: InterestRatePolicy,
}
```

#### 2.1.3 Public State

Agent's information that must be disclosed to others:
- Regulatory filings
- Earnings reports
- Market participation status
- Public commitments

```rust
trait AgentPublicState: Clone + Send + Sync {
    fn serialize(&self) -> PublicStateSnapshot;
}

// Example: Company Public State
struct CompanyPublicState {
    name: String,
    industry: Industry,
    reported_earnings: Option<EarningsReport>,
    produced_goods: HashSet<ResourceId>,
    is_actively_trading: bool,
}

// Example: Bank Public State
struct BankPublicState {
    name: String,
    average_lending_rate: f64,
    accepts_deposits: bool,
    capital_adequacy_ratio: f64,
}
```

#### 2.1.4 Actions

Actions agents can take:

```rust
trait AgentAction: Clone + Send + Sync {
    fn validate(&self) -> Result<(), ValidationError>;
}

// Market-mediated actions
enum MarketAction {
    SubmitBuyOrder { asset: AssetId, quantity: f64, price: Option<f64> },
    SubmitSellOrder { asset: AssetId, quantity: f64, price: Option<f64> },
    CancelOrder { order_id: OrderId },
    UpdateProduction { resource: ResourceId, quantity: f64 },
    PostAsk { resource: ResourceId, quantity: f64, price: f64 },
    PostBid { resource: ResourceId, quantity: f64, price: f64 },
}

// Direct agent-to-agent actions
enum DirectAction {
    RequestLoan { lender: AgentId, amount: f64, duration: u32 },
    AcceptLoan { borrower: AgentId, terms: LoanTerms },
    RejectLoan { borrower: AgentId, reason: String },
    SendMessage { recipient: AgentId, content: Message },
    ProposeContract { counterparty: AgentId, terms: ContractTerms },
}

// Combined action type
enum Action {
    Market(MarketAction),
    Direct(DirectAction),
    Composite(Vec<Action>),
    NoOp,
}
```

---

### 2.2 Policy

A **Policy** maps observations to actions. Policies can be simple (static rules) or complex (learning algorithms).

#### 2.2.1 Policy Interface

```rust
trait AgentPolicy<A: Agent>: Send + Sync {
    fn choose_action(
        &mut self,
        observation: &Observation,
        private_state: &A::PrivateState,
    ) -> A::Action;
    
    fn update(&mut self, experience: &Experience);
}
```

#### 2.2.2 Policy Types

**Static Policy**: Fixed mapping
```rust
struct StaticPolicy {
    rules: HashMap<ObservationPattern, Action>,
}
```

**Parametric Policy**: Rules with learnable parameters
```rust
struct ParametricPolicy {
    parameters: Vec<f64>,
    rule_generator: Box<dyn Fn(&[f64], &Observation) -> Action>,
}
```

**Learning Policy**: Adaptive behavior
```rust
struct ReinforcementLearningPolicy {
    q_table: HashMap<StateActionPair, f64>,
    learning_rate: f64,
    exploration_rate: f64,
    discount_factor: f64,
}

struct GeneticAlgorithmPolicy {
    strategy_population: Vec<Strategy>,
    fitness_scores: Vec<f64>,
    mutation_rate: f64,
    crossover_rate: f64,
}
```

---

### 2.3 Market

The **Market** is the central coordination mechanism that maintains hidden state and provides public observables to agents.

#### 2.3.1 Market Interface

```rust
trait Market: Send + Sync {
    type State: MarketState;
    type Observables: MarketObservables;
    type Action: AgentAction;
    
    fn state(&self) -> &Self::State;
    fn observables(&self) -> Self::Observables;
    
    fn submit_action(&mut self, agent_id: AgentId, action: Self::Action) 
        -> Result<Receipt, MarketError>;
    fn process_actions(&mut self) -> Vec<ActionOutcome>;
    fn update_state(&mut self);
}
```

#### 2.3.2 Market State (Hidden)

Internal market state not directly observable:

```rust
trait MarketState: Clone + Send + Sync {
    fn snapshot(&self) -> StateSnapshot;
}

// Example: Order Book Market State
struct OrderBookState {
    order_book: OrderBook,
    pending_orders: HashMap<OrderId, Order>,
    trade_history: VecDeque<Trade>,
    asset_supply: HashMap<AssetId, f64>,
    clearing_mechanism: ClearingMechanism,
}

struct OrderBook {
    bids: BTreeMap<OrderedFloat<f64>, Vec<Order>>,
    asks: BTreeMap<OrderedFloat<f64>, Vec<Order>>,
    order_index: HashMap<OrderId, OrderedFloat<f64>>,
}

// Example: Production Market State
struct ProductionMarketState {
    resource_inventories: HashMap<ResourceId, f64>,
    producer_outputs: HashMap<AgentId, HashMap<ResourceId, f64>>,
    pending_requests: Vec<ResourceRequest>,
    supply_chain_graph: Graph<AgentId, ResourceFlow>,
}

// Example: Credit Market State
struct CreditMarketState {
    active_loans: Vec<Loan>,
    loan_requests: Vec<LoanRequest>,
    default_history: Vec<Default>,
    aggregate_credit_outstanding: f64,
}
```

#### 2.3.3 Market Observables (Public)

Information available to agents:

```rust
trait MarketObservables: Clone + Send + Sync {
    fn serialize(&self) -> ObservablesSnapshot;
}

// Example: Financial Market Observables
struct FinancialMarketObservables {
    current_prices: HashMap<AssetId, f64>,
    bid_ask_spreads: HashMap<AssetId, (f64, f64)>,
    trading_volumes: HashMap<AssetId, f64>,
    price_history: HashMap<AssetId, VecDeque<f64>>,
    volatility: HashMap<AssetId, f64>,
    market_depth: HashMap<AssetId, (usize, usize)>,
}

// Example: Production Market Observables
struct ProductionMarketObservables {
    resource_prices: HashMap<ResourceId, f64>,
    active_producers: HashMap<ResourceId, HashSet<AgentId>>,
    average_production_costs: HashMap<ResourceId, f64>,
    total_supply: HashMap<ResourceId, f64>,
    total_demand: HashMap<ResourceId, f64>,
}

// Example: Credit Market Observables
struct CreditMarketObservables {
    average_interest_rates: HashMap<LoanType, f64>,
    active_lenders: HashSet<AgentId>,
    aggregate_lending_volume: f64,
    default_rates: HashMap<LoanType, f64>,
}
```

#### 2.3.4 Market Mechanisms

Different matching and clearing algorithms:

```rust
trait MarketMechanism: Send + Sync {
    fn match_orders(&self, state: &mut dyn MarketState) -> Vec<Trade>;
    fn clear_market(&self, state: &mut dyn MarketState);
    fn update_prices(&self, state: &mut dyn MarketState);
}

// Continuous Double Auction
struct ContinuousDoubleAuction {
    matching_rule: MatchingRule,
    tick_size: f64,
}

// Walrasian Auctioneer
struct WalrasianAuctioneer {
    price_adjustment_speed: f64,
    convergence_tolerance: f64,
}

// Bilateral Matching
struct BilateralMatching {
    matching_algorithm: Box<dyn Fn(&[AgentId], &[AgentId]) -> Vec<Match>>,
}
```

---

### 2.4 Observation Context

The context provided to agents when they observe the environment:

```rust
struct ObservationContext<'a> {
    current_time: TimeStep,
    market_observables: &'a dyn MarketObservables,
    agent_public_states: &'a HashMap<AgentId, Box<dyn AgentPublicState>>,
    direct_messages: Vec<Message>,
    agent_relationships: &'a RelationshipGraph,
}

struct Observation {
    market_data: Box<dyn MarketObservables>,
    visible_agents: HashMap<AgentId, Box<dyn AgentPublicState>>,
    messages: Vec<Message>,
    neighbors: Vec<AgentId>,
    time_step: TimeStep,
}
```

---

## 3. Simulation Architecture

### 3.1 Simulation Loop

```rust
struct Simulation<M: Market> {
    market: M,
    agents: HashMap<AgentId, Box<dyn Agent>>,
    scheduler: Box<dyn Scheduler>,
    interaction_manager: InteractionManager,
    time_step: TimeStep,
    config: SimulationConfig,
    data_collector: DataCollector,
}

impl<M: Market> Simulation<M> {
    fn step(&mut self) -> Result<StepResult, SimulationError> {
        // 1. Collect market observables
        let market_observables = self.market.observables();
        
        // 2. Collect agent public states
        let public_states = self.collect_public_states();
        
        // 3. Build observation context
        let context = ObservationContext {
            current_time: self.time_step,
            market_observables: &market_observables,
            agent_public_states: &public_states,
            direct_messages: self.interaction_manager.get_messages(),
            agent_relationships: self.interaction_manager.relationships(),
        };
        
        // 4. Agents observe and decide (potentially parallel)
        let actions = self.scheduler.schedule_agents(&mut self.agents, &context);
        
        // 5. Separate market actions from direct actions
        let (market_actions, direct_actions) = self.separate_actions(actions);
        
        // 6. Submit market actions
        for (agent_id, action) in market_actions {
            self.market.submit_action(agent_id, action)?;
        }
        
        // 7. Process direct agent-to-agent interactions
        let direct_outcomes = self.interaction_manager
            .process_direct_interactions(&mut self.agents, direct_actions);
        
        // 8. Market processes actions and clears
        let market_outcomes = self.market.process_actions();
        
        // 9. Market updates internal state
        self.market.update_state();
        
        // 10. Agents update their states based on outcomes
        self.update_agents(market_outcomes, direct_outcomes);
        
        // 11. Collect data for analysis
        self.data_collector.collect(self.time_step, &self.market, &self.agents);
        
        // 12. Increment time
        self.time_step += 1;
        
        Ok(StepResult { 
            time_step: self.time_step,
            num_trades: market_outcomes.len(),
            num_interactions: direct_outcomes.len(),
        })
    }
    
    fn run(&mut self, num_steps: usize) -> Result<SimulationResult, SimulationError> {
        for _ in 0..num_steps {
            self.step()?;
            if self.should_stop() {
                break;
            }
        }
        Ok(self.data_collector.finalize())
    }
}
```

### 3.2 Scheduling Strategies

Control the order in which agents act:

```rust
trait Scheduler: Send + Sync {
    fn schedule_agents(
        &self,
        agents: &mut HashMap<AgentId, Box<dyn Agent>>,
        context: &ObservationContext,
    ) -> Vec<(AgentId, Action)>;
}

// Sequential: agents act one by one in order
struct SequentialScheduler {
    order: ScheduleOrder,
}

// Parallel: all agents observe and decide simultaneously
struct ParallelScheduler {
    thread_pool: rayon::ThreadPool,
}

// Asynchronous: agents act at random intervals
struct AsynchronousScheduler {
    arrival_rate: f64,
    rng: rand::rngs::StdRng,
}

// Priority-based: certain agents act first
struct PriorityScheduler {
    priority_fn: Box<dyn Fn(AgentId, &dyn Agent) -> f64 + Send + Sync>,
}
```

### 3.3 Agent-to-Agent Interactions

Direct interactions between agents:

```rust
struct InteractionManager {
    pending_requests: HashMap<AgentId, Vec<Request>>,
    relationships: RelationshipGraph,
    message_queue: VecDeque<Message>,
}

enum Request {
    LoanRequest { from: AgentId, to: AgentId, amount: f64, duration: u32 },
    ContractProposal { from: AgentId, to: AgentId, terms: ContractTerms },
    InformationQuery { from: AgentId, to: AgentId, query: Query },
    ResourcePurchase { from: AgentId, to: AgentId, resource: ResourceId, quantity: f64 },
}

enum Response {
    LoanAccepted { terms: LoanTerms },
    LoanRejected { reason: String },
    ContractAccepted,
    ContractCounterOffer { terms: ContractTerms },
    ContractRejected,
    Information { data: QueryResult },
    ResourceSold { quantity: f64, price: f64 },
    ResourceUnavailable,
}

struct RelationshipGraph {
    edges: HashMap<AgentId, HashMap<AgentId, Relationship>>,
}

struct Relationship {
    relationship_type: RelationshipType,
    strength: f64,
    history: Vec<InteractionSummary>,
}

enum RelationshipType {
    Competitor,
    Supplier,
    Customer,
    Partner,
    Lender,
    Borrower,
}
```

---

## 4. Extensibility

### 4.1 Custom Agent Types

Steps to define a new agent type:

1. **Define Private State**: Internal state not visible to others
2. **Define Public State**: Information disclosed to other agents
3. **Define Policy**: Decision-making logic
4. **Implement Agent Trait**: Wire components together

### 4.2 Custom Market Mechanisms

Steps to define a new market type:

1. **Define Market State**: Hidden internal state
2. **Define Observables**: Public information
3. **Implement Market Trait**: State management and action processing
4. **Implement MarketMechanism**: Matching and clearing logic

### 4.3 Custom Policies

Policies can range from simple to complex:

- **Static Rules**: Fixed mappings from observations to actions
- **Heuristic**: Rule-based with parameters
- **Adaptive**: Learning from experience
- **ML-Based**: Neural networks, reinforcement learning, genetic algorithms

---

## 5. Data Collection and Analysis

### 5.1 Data Collector

```rust
struct DataCollector {
    time_series: HashMap<String, Vec<f64>>,
    agent_data: HashMap<AgentId, AgentTimeSeries>,
    market_snapshots: Vec<MarketSnapshot>,
    custom_metrics: HashMap<String, Vec<f64>>,
}

impl DataCollector {
    fn collect(&mut self, time: TimeStep, market: &dyn Market, agents: &HashMap<AgentId, Box<dyn Agent>>) {
        // Collect market observables
        let observables = market.observables();
        self.record_market_data(time, observables);
        
        // Collect agent states
        for (id, agent) in agents {
            self.record_agent_data(time, *id, agent.public_state());
        }
        
        // Calculate custom metrics
        self.calculate_metrics(time, market, agents);
    }
    
    fn finalize(self) -> SimulationResult {
        SimulationResult {
            time_series: self.time_series,
            agent_data: self.agent_data,
            market_snapshots: self.market_snapshots,
            custom_metrics: self.custom_metrics,
        }
    }
}
```

### 5.2 Python Analysis Interface

```python
# Python interface for running simulations and analyzing results
import narket

# Configure simulation
config = narket.SimulationConfig(
    num_steps=10000,
    num_agents=1000,
    market_type="continuous_double_auction",
)

# Create agents
agents = [
    narket.TrendFollower(wealth=100000),
    narket.ValueTrader(wealth=100000, fundamental_value=100),
    narket.NoiseTrader(wealth=50000),
]

# Run simulation
results = narket.run_simulation(config, agents)

# Analyze results
import matplotlib.pyplot as plt
plt.plot(results.prices)
plt.title("Price Time Series")
plt.show()

# Statistical analysis
print(f"Mean return: {results.returns.mean()}")
print(f"Volatility: {results.returns.std()}")
print(f"Sharpe ratio: {results.sharpe_ratio()}")
```

---

## 6. Performance Considerations

### 6.1 Scalability

**For 1000+ agents:**
- Use parallel scheduling where possible
- Implement efficient data structures (order books use BTreeMap)
- Minimize allocations in hot paths
- Use object pooling for frequently created objects

### 6.2 Optimization Strategies

- **Vectorization**: Batch process similar agents
- **Caching**: Store computed values (market statistics, distances)
- **Event-driven**: Only update when state changes
- **Profiling**: Identify bottlenecks with flamegraphs

### 6.3 Memory Management

- Use arena allocation for short-lived objects
- Implement circular buffers for time series data
- Consider agent population management (entry/exit)

---

## 7. Module Structure

```
narket/
├── narket-core/           # Rust simulation engine
│   ├── src/
│   │   ├── agent/        # Agent traits and implementations
│   │   ├── market/       # Market traits and implementations
│   │   ├── policy/       # Policy implementations
│   │   ├── simulation/   # Simulation loop and orchestration
│   │   ├── types/        # Common types (AgentId, TimeStep, etc.)
│   │   └── lib.rs
│   └── Cargo.toml
│
├── narket-py/            # Python bindings
│   ├── src/
│   │   └── lib.rs       # PyO3 bindings
│   ├── python/
│   │   └── narket/
│   │       ├── __init__.py
│   │       ├── agents.py
│   │       ├── markets.py
│   │       └── analysis.py
│   └── pyproject.toml
│
└── examples/             # Example simulations
    ├── financial_market.rs
    ├── production_economy.rs
    └── credit_market.rs
```

---

## 8. Key Design Patterns

### 8.1 Trait-Based Extensibility

All core abstractions are traits, allowing custom implementations while maintaining type safety.

### 8.2 State Separation

Clear separation between:
- Agent private state (hidden)
- Agent public state (observable)
- Market state (hidden)
- Market observables (public)

### 8.3 Action-Outcome Pattern

Agents produce actions, market produces outcomes, maintaining clear data flow.

### 8.4 Builder Pattern

Complex objects use builders for readable configuration:

```rust
let simulation = Simulation::builder()
    .market(OrderBookMarket::new())
    .add_agents(agents)
    .scheduler(ParallelScheduler::new())
    .config(config)
    .build()?;
```

---

## 9. Testing Strategy

### 9.1 Unit Tests

- Test individual agent policies
- Test market mechanisms in isolation
- Test data structures (order book operations)

### 9.2 Integration Tests

- Test full simulation loops
- Test agent-market interactions
- Test data collection

### 9.3 Property-Based Testing

- Market conservation laws (wealth, assets)
- Order book invariants
- Statistical properties

### 9.4 Benchmarks

- Simulation speed vs. number of agents
- Memory usage scaling
- Comparison with reference implementations

---

## 10. Future Enhancements

### 10.1 Phase 1 (MVP)
- Core agent and market traits
- Basic policies (static, threshold)
- Order book market
- Sequential scheduler
- Python bindings

### 10.2 Phase 2
- Learning policies (RL, GA)
- Multiple market types
- Parallel scheduler
- Relationship graphs
- Advanced data collection

### 10.3 Phase 3
- Multi-asset markets
- Network effects
- Institutional features
- Calibration tools
- Visualization dashboard
