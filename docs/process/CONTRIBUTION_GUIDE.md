# Contribution Guide

Welcome to the Narket project! This guide explains how to contribute to the codebase, whether you're a human developer or an AI assistant.

## Table of Contents

1. [Quick Start](#quick-start)
2. [Development Workflow](#development-workflow)
3. [Task Selection](#task-selection)
4. [Branch Management](#branch-management)
5. [Design-Plan-Execution (DPE) Process](#design-plan-execution-dpe-process)
6. [Development Guidelines](#development-guidelines)
7. [Testing Requirements](#testing-requirements)
8. [Pull Request Process](#pull-request-process)
9. [Code Review](#code-review)
10. [Communication](#communication)

---

## Quick Start

### Prerequisites

**Rust Development:**
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install development tools
rustup component add clippy rustfmt
```

**Python Development:**
```bash
# Install Python 3.9+
# Install uv (fast Python package manager)
curl -LsSf https://astral.sh/uv/install.sh | sh

# Install maturin for Python bindings
uv tool install maturin
```

### Initial Setup

```bash
# Clone the repository
git clone https://github.com/rcalsaverini/narket.git
cd narket

# Build the Rust core
cd narket-core
cargo build
cargo test

# Build Python bindings (if working on Python layer)
cd ../narket-py
maturin develop

# Run tests
uv run pytest
```

---

## Development Workflow

The Narket project follows a structured workflow to ensure quality and traceability:

```
┌─────────────────┐
│ Select Task     │
│ from TODO.md    │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Create Branch   │
│ & Mark Task     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Create DPE Doc  │
│ & Initial Plan  │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Commit Plan    │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Implement      │
│  with Commits   │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Update DPE for  │
│ Each Commit     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Open Pull       │
│ Request         │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Code Review &   │
│ Merge           │
└─────────────────┘
```

---

## Task Selection

### 1. Review Available Tasks

**All tasks are tracked in GitHub Issues:** https://github.com/rcalsaverini/narket/issues

Tasks are organized by:
- **Epics**: Major project phases (Epic 1-8)
- **User Stories**: Feature-level requirements
- **Tasks**: Specific, actionable work items

**Note:** `TODO.md` has been deprecated. Use GitHub Issues for all task tracking.

### 2. Choose an Appropriate Task

**Selection Criteria:**
- Task is not already assigned to someone
- No open PR is linked to the issue
- You have the necessary skills and context
- Task dependencies are satisfied (check "Dependencies" section in issue)
- Task aligns with current project priorities

**Finding Tasks:**
```bash
# View all open issues
gh issue list

# View issues by label
gh issue list --label "epic-1"

# View a specific issue
gh issue view 2
```

### 3. Assign Task to Yourself

Assign the issue to yourself on GitHub:

```bash
# Using GitHub CLI
gh issue edit 2 --add-assignee @me

# Or on GitHub web interface
# Click "Assignees" → Add yourself
```

**Important:** Always start from the `main` branch:
```bash
git checkout main
git pull origin main
```

---

## Branch Management

### Branch Naming Convention

```
feature/E{epic}-US{story}-T{task}-{short-description}
```

**Examples:**
```
feature/E01-US1.1-T1.1.1-rust-workspace
feature/E02-US2.1-T2.1.2-order-matching
feature/E03-US3.2-T3.2.1-random-policy
```

### Create Your Branch

```bash
# Create and switch to new branch
git checkout -b feature/E01-US1.1-T1.1.1-rust-workspace

# Push branch to remote
git push -u origin feature/E01-US1.1-T1.1.1-rust-workspace
```

### Branch Lifecycle

1. **Create**: Branch from `main` when starting a task
2. **Develop**: Make commits following DPE process
3. **Sync**: Regularly rebase on `main` to stay current
4. **Complete**: Open PR when task is done
5. **Merge**: Branch is merged and deleted after PR approval

---

## Design-Plan-Execution (DPE) Process

The DPE process is the core of our development workflow. See [DESIGN_DECISIONS.md](DESIGN_DECISIONS.md) for detailed framework.

### Step 1: Create DPE Document

**Immediately after creating your branch**, create a DPE document:

```bash
# Create DPE document with proper naming
touch dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
```

**Use the template** from [DPE_TEMPLATE.md](../templates/DPE_TEMPLATE.md) (copy the entire template).

### Step 2: Fill in Initial Sections

Complete these sections before writing code:

1. **Metadata**: Task info, dates, status
2. **Task Description**: What you're building and why
3. **Design Plan**: Your approach, decisions, alternatives
4. **Testing Strategy**: How you'll validate the work

### Step 3: Commit the Plan

```bash
git add dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
git commit -m "[1.1.1] Initial design plan for Rust workspace

Created DPE document with design approach for workspace structure.

DPE: DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md"
git push
```

### Step 4: Implement with Continuous Updates

**For every commit you make:**

1. **Make your code changes**
2. **Test your changes**
3. **Update DPE document** with a new log entry
4. **Commit both code and DPE update together**

**Example workflow:**
```bash
# Make code changes
vim narket-core/Cargo.toml

# Test
cargo build
cargo test

# Update DPE with log entry
vim dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md

# Commit everything together
git add narket-core/Cargo.toml dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
git commit -m "[1.1.1] Add workspace Cargo.toml with narket-core member

- Created workspace-level Cargo.toml
- Configured workspace members
- Set up shared dependencies

DPE: DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md"
git push
```

### Step 5: Complete DPE Before PR

Before opening a PR, ensure your DPE document has:
- ✅ All commits logged in Implementation Log
- ✅ Testing results documented
- ✅ Outcomes section filled in
- ✅ Any deviations from plan explained
- ✅ Lessons learned captured

---

## Development Guidelines

### Code Standards

#### Rust Code

**Must follow:**
- `rustfmt` formatting: `cargo fmt`
- `clippy` lints: `cargo clippy -- -D warnings`
- Documentation comments on public APIs
- Unit tests for new functionality

**Example:**
```rust
/// Represents a unique identifier for an agent in the simulation.
///
/// This is a newtype wrapper around `usize` to provide type safety
/// and prevent mixing different types of identifiers.
///
/// # Examples
///
/// ```
/// use narket_core::types::AgentId;
///
/// let agent_id = AgentId(42);
/// ```
#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
pub struct AgentId(pub usize);
```

#### Python Code

**Must follow:**
- PEP 8 style guide
- Type hints for function signatures
- Docstrings for public functions
- Unit tests with pytest

**Example:**
```python
def plot_prices(
    result: SimulationResult,
    title: str = "Price Time Series"
) -> Figure:
    """
    Plot the price time series from a simulation result.
    
    Args:
        result: The simulation result containing price data
        title: The title for the plot
        
    Returns:
        A matplotlib Figure object
        
    Example:
        >>> result = run_simulation(config, agents)
        >>> fig = plot_prices(result)
        >>> fig.savefig("prices.png")
    """
    fig, ax = plt.subplots(figsize=(10, 6))
    ax.plot(result.prices)
    ax.set_title(title)
    ax.set_xlabel("Time Step")
    ax.set_ylabel("Price")
    return fig
```

### Commit Standards

#### Commit Message Format

```
[Epic.Story.Task] Brief description (50 chars or less)

More detailed explanation if needed. Wrap at 72 characters.
Explain what changed and why, not how (the code shows how).

- Bullet points for multiple changes
- Each point should be specific
- Reference any issues or discussions

DPE: DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md
```

#### Commit Frequency

**Commit when:**
- A logical unit of work is complete
- Tests pass
- Code compiles without errors
- Before switching to a different subtask

**Good commit sizes:**
- ✅ Single function implementation
- ✅ One test suite added
- ✅ One bug fix
- ✅ One refactoring

**Bad commit sizes:**
- ❌ Entire feature with 10 files changed
- ❌ Multiple unrelated changes
- ❌ Broken code "will fix later"

#### DPE Log Entry Format

For each commit, add an entry to your DPE document:

```markdown
### [2025-10-31 14:30] - Brief Commit Description

**Changes Made:**
- Specific change 1
- Specific change 2
- Specific change 3

**Rationale:**
Why these changes were necessary and how they fit the design.

**Testing:**
- Test 1 passed
- Validated behavior X
- Checked edge case Y

**Issues Encountered:**
- Problem discovered: [description]
- Resolution: [how it was fixed]

**Commit Hash:** `abc1234`
```

### Design Documentation

#### When to Document Design Decisions

Document a design decision when:
- Choosing between multiple approaches
- Making an architectural choice
- Selecting a data structure or algorithm
- Deciding on an API design
- Deviating from the original plan

#### Design Decision Template

```markdown
## [Architectural/Implementation] Decision: [Title]

**Context**: [What problem are we solving?]

**Decision**: [What did we decide?]

**Rationale**: [Why this approach?]

**Alternatives Considered**:
1. [Alternative 1] - Rejected because [reason]
2. [Alternative 2] - Rejected because [reason]

**Consequences**:
- Positive: [benefits]
- Negative: [tradeoffs]
- Risks: [potential issues]
```

---

## Testing Requirements

### Test Coverage Requirements

**All code must include tests:**
- Unit tests for individual functions/methods
- Integration tests for component interactions
- Property tests for invariants (where applicable)

### Rust Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_order_book_matching

# Run tests with coverage (requires cargo-tarpaulin)
cargo tarpaulin --out Html
```

**Test organization:**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_id_equality() {
        let id1 = AgentId(42);
        let id2 = AgentId(42);
        let id3 = AgentId(43);
        
        assert_eq!(id1, id2);
        assert_ne!(id1, id3);
    }
    
    #[test]
    fn test_order_book_add_order() {
        let mut book = OrderBook::new();
        let order = Order::new(AgentId(1), 100.0, 10.0, OrderSide::Buy);
        
        book.add_order(order.clone());
        
        assert_eq!(book.best_bid(), Some(100.0));
    }
}
```

### Python Testing

```bash
# Run all tests
uv run pytest

# Run with coverage
uv run pytest --cov=narket --cov-report=html

# Run specific test file
uv run pytest tests/test_simulation.py

# Run specific test
uv run pytest tests/test_simulation.py::test_random_agent_creation
```

**Test organization:**
```python
import pytest
from narket import create_random_agents, SimulationConfig, run_simulation


def test_create_random_agents():
    """Test that random agents are created with correct parameters."""
    agents = create_random_agents(
        count=10,
        initial_cash=100000.0,
        initial_holdings=100.0,
        seed=42
    )
    
    assert len(agents) == 10
    assert all(agent.cash == 100000.0 for agent in agents)
    assert all(agent.holdings == 100.0 for agent in agents)


def test_simulation_reproducibility():
    """Test that simulations with same seed produce same results."""
    config = SimulationConfig(num_steps=100, seed=42)
    agents1 = create_random_agents(count=10, seed=42)
    agents2 = create_random_agents(count=10, seed=42)
    
    result1 = run_simulation(config, agents1)
    result2 = run_simulation(config, agents2)
    
    assert result1.prices == result2.prices
```

### Testing Strategy in DPE

Document your testing approach in the DPE:

```markdown
## Testing Strategy

### Unit Tests
- Test `AgentId` type safety and equality
- Test `OrderBook::add_order()` with various order types
- Test `OrderBook::match_orders()` with edge cases

### Integration Tests
- Test full order submission and matching flow
- Test price impact calculation across multiple trades

### Property Tests
- Verify order book maintains price-time priority
- Verify wealth conservation (sum of cash + holdings constant)

### Edge Cases
- Empty order book
- Single order in book
- Exact price match
- Partial fills
- Order cancellation
```

---

## Pull Request Process

### Before Opening a PR

Complete this checklist:

- [ ] All commits have corresponding DPE log entries
- [ ] DPE document is complete (all sections filled)
- [ ] All tests pass (`cargo test` and/or `uv run pytest`)
- [ ] Code is formatted (`cargo fmt`, `uv run black`)
- [ ] Lints pass (`cargo clippy`)
- [ ] Documentation is updated
- [ ] No debugging code or commented-out code remains
- [ ] Branch is rebased on latest `main`

### Creating the PR

1. **Push your branch:**
```bash
git push origin feature/E01-US1.1-T1.1.1-rust-workspace
```

2. **Open PR on GitHub/GitLab**

3. **Use DPE to write PR description:**

```markdown
## Task: [1.1.1] Create Rust workspace structure

**DPE Document:** `dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md`

### Summary
Initialized the Rust workspace with `narket-core` crate, configured
dependencies, and set up basic module structure.

### Design Approach
- Used Cargo workspace to support multiple crates
- Organized modules by domain (agent, market, simulation, types)
- Selected dependencies: rand, serde, ordered-float for core functionality

### Changes Made
- Created workspace `Cargo.toml` with narket-core member
- Created `narket-core/Cargo.toml` with initial dependencies
- Created module structure: types, agent, market, simulation
- Added basic type definitions in `types.rs`

### Testing
- Verified workspace builds successfully
- Confirmed module structure compiles
- Validated dependencies resolve correctly

### Review Focus Areas
- Workspace configuration
- Module organization
- Dependency choices

### Related Issues
Closes #1
```

### PR Title Format

```
[Epic.Story.Task] Brief description of what was accomplished
```

**Examples:**
```
[1.1.1] Create Rust workspace structure with narket-core crate
[2.1.2] Implement order matching logic with price-time priority
[3.2.1] Add random policy for agent decision-making
```

---

## Code Review

### For Authors

**Respond to feedback:**
- Address all comments
- Explain decisions if reviewer misunderstood
- Update code based on valid suggestions
- Update DPE if changes are significant

**Making changes:**
```bash
# Make requested changes
vim src/file.rs

# Update DPE with review changes
vim dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md

# Commit
git add src/file.rs dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
git commit -m "[1.1.1] Address review feedback: improve error handling

- Added Result return type to function X
- Improved error messages
- Updated tests

DPE: DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md"
git push
```

### For Reviewers

**Review checklist:**
- [ ] Code follows project style and conventions
- [ ] Design decisions are reasonable and documented
- [ ] Tests are comprehensive and pass
- [ ] Documentation is clear and accurate
- [ ] DPE document is complete and well-organized
- [ ] No obvious bugs or performance issues
- [ ] Changes align with architecture specification

**Providing feedback:**
- Be constructive and specific
- Explain the "why" behind suggestions
- Distinguish between required changes and suggestions
- Acknowledge good decisions and clean code

**Approval:**
Once satisfied, approve the PR and it can be merged.

---

## Communication

### Asking Questions

**Before asking:**
1. Check existing documentation (README, ARCHITECTURE_SPEC, this guide)
2. Search existing issues and discussions
3. Review similar code in the codebase

**When asking:**
- Be specific about what you're trying to accomplish
- Include relevant context (task, code location, error messages)
- Show what you've already tried
- Ask in the appropriate channel (issue, discussion, PR comment)

### Reporting Issues

**Bug reports should include:**
- Clear description of the problem
- Steps to reproduce
- Expected vs. actual behavior
- Environment details (OS, Rust version, etc.)
- Relevant logs or error messages

**Feature requests should include:**
- Use case and motivation
- Proposed approach (if you have one)
- Potential alternatives
- Impact on existing functionality

### Discussions

Use GitHub Discussions for:
- Design questions
- Architecture proposals
- Process improvements
- General questions

---

## Special Cases

### Working on Multiple Tasks

**Don't do this unless necessary.** Focus on one task at a time.

If you must work on multiple tasks:
- Use separate branches for each task
- Use separate DPE documents
- Keep commits organized by task
- Open separate PRs

### Blocked Tasks

If you discover your task is blocked:

1. **Comment on the GitHub Issue:**
```markdown
This task is blocked by #7 (order book structure).
Pausing work until dependency is resolved.
```

2. **Document in DPE:**
```markdown
## Blocker Discovered

**Date:** 2025-10-31
**Issue:** Cannot implement matching logic without order book structure
**Dependency:** Issue #7 must be completed first
**Action:** Pausing work on this task, will resume when dependency is resolved
```

3. **Switch to another task or help with the blocking task**

### Discovering Issues and New Work

If you discover a bug or new work while working:

1. **Create a GitHub Issue** for tracking:
```bash
gh issue create --title "Bug: Order book allows negative prices" \
  --body "Discovered while working on #7. Need to add validation."
```

2. **Document in DPE:**
```markdown
## Issue Discovered

**Date:** 2025-10-31
**Description:** Order book allows negative prices
**Impact:** Could cause invalid market states
**Resolution:** Added validation in `add_order()` method
**GitHub Issue:** Created #59 for tracking
```

3. **Fix if within scope, otherwise defer:**
- **Within scope**: Fix it in your current PR, reference the issue
- **Out of scope**: Create issue and move on

### Unplanned Tasks

Sometimes you need to do work that's not in the planned issues (bug fixes, documentation improvements, refactoring):

**Process:**
1. **Create a GitHub Issue** (if substantial):
```bash
gh issue create --title "[Unplanned] Improve error messages in market module" \
  --body "Discovered need for better error context during development."
```

2. **Use unplanned naming scheme:**
   - Branch: `feature/unplanned-{short-description}` or `fix/unplanned-{bug-description}`
   - DPE: `DPE_YYYYMMDD_UNPLANNED_{short-description}.md`

3. **Follow normal DPE process** - even unplanned work needs documentation

4. **In DPE metadata:**
```markdown
| **Epic** | Unplanned: Bug Fix / Documentation / Refactoring |
| **User Story** | N/A - Unplanned task |
| **Task** | [Brief description] |
```

5. **Open PR** with reference to issue (if created) or explanation of why unplanned

**When to use unplanned process:**
- Bug fixes discovered during development
- Documentation improvements
- Process improvements
- Refactoring not in original plan
- Small improvements

### Deviating from Plan

If you need to deviate from your original design:

1. **Document the deviation in DPE:**
```markdown
## Deviation: Changed Matching Algorithm

**Original Plan:** Use simple price-time priority

**Actual Implementation:** Implemented pro-rata matching for better fairness

**Reason for Change:** 
Discovered that price-time priority creates unfair advantages for
high-frequency agents. Pro-rata matching better aligns with project goals.

**Impact:**
- Matching logic more complex
- Better fairness properties
- Slightly slower performance (acceptable tradeoff)

**Updated Plan:**
Continue with pro-rata matching, document tradeoffs in code comments
```

2. **Update design sections if needed**

3. **Continue with new approach**

---

## Tips for Success

### For All Contributors

1. **Read before writing**: Understand the architecture and existing code
2. **Plan before implementing**: Think through your approach
3. **Test as you go**: Don't wait until the end to test
4. **Document continuously**: Update DPE with each commit
5. **Ask for help**: Don't struggle alone
6. **Review your own work**: Self-review before opening PR

### For AI Contributors

1. **Be explicit**: Document all assumptions and decisions
2. **Show alternatives**: Always consider multiple approaches
3. **Explain reasoning**: Don't just state decisions, explain why
4. **Test thoroughly**: Validate all code paths
5. **Stay focused**: Complete one task fully before moving on
6. **Maintain context**: Reference relevant docs and prior decisions

### For Human Contributors

1. **Mentor AI contributors**: Review AI-generated PRs carefully
2. **Improve documentation**: Update guides based on experience
3. **Share knowledge**: Document tribal knowledge in DPE
4. **Be patient**: Development takes time, quality matters
5. **Celebrate progress**: Acknowledge good work

---

## Getting Help

### Resources

- **Architecture**: See [ARCHITECTURE_SPEC.md](../architecture/ARCHITECTURE_SPEC.md)
- **Tech Stack**: See [TECH_STACK.md](../architecture/TECH_STACK.md)
- **Design Framework**: See [DESIGN_DECISIONS.md](DESIGN_DECISIONS.md)
- **DPE Template**: See [DPE_TEMPLATE.md](../templates/DPE_TEMPLATE.md)
- **Tasks**: See [TODO.md](../../TODO.md)

### Contacts

- **Questions**: Open a GitHub Discussion
- **Bugs**: Open a GitHub Issue
- **Urgent**: Contact project maintainers

---

## Summary

The contribution process ensures quality and traceability:

1. ✅ **Select** a task from TODO.md
2. ✅ **Create** a branch with proper naming
3. ✅ **Document** your design in a DPE document
4. ✅ **Implement** with frequent, well-documented commits
5. ✅ **Update** DPE for every commit
6. ✅ **Test** thoroughly
7. ✅ **Review** your own work
8. ✅ **Submit** a PR with complete DPE documentation

**Remember**: The goal is to build a high-quality, maintainable codebase with clear documentation and traceability. The process supports this goal.

Welcome to the team, and happy coding! 🚀

