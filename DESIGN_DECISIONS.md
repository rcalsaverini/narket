# Design Decisions Framework

## Purpose

This document establishes the framework for documenting design decisions in the Narket project. All contributors, whether human or AI, must follow these guidelines to maintain consistency, traceability, and quality throughout the development process.

## Core Principles

1. **Documentation is Mandatory**: No code change is complete without corresponding documentation
2. **Design Before Implementation**: Think through the approach before writing code
3. **Append-Only History**: Never delete information from DPE documents; only add to them
4. **Commit Discipline**: Every significant change requires a commit with DPE documentation
5. **Traceability**: Every task must be traceable from TODO → Branch → DPE → Commits → PR

## Design-Plan-Execution (DPE) Process

### Overview

The DPE process ensures that all development work is:
- **Planned**: Design decisions are made explicitly and documented
- **Tracked**: Progress is visible and changes are logged
- **Reviewable**: Pull requests have complete context for reviewers

### DPE Document Lifecycle

```
Task Selection → Branch Creation → DPE Creation → Implementation → Continuous Updates → PR Submission
```

## DPE Document Structure

Each DPE document follows a standardized structure (see `DPE_TEMPLATE.md`) with these sections:

### 1. Metadata
- Epic, User Story, and Task identifiers
- Creation date and contributor
- Status tracking

### 2. Task Description
- What needs to be accomplished
- Why it's important
- Success criteria

### 3. Design Plan
- Initial approach and architecture
- Key decisions and rationale
- Dependencies and constraints
- Alternatives considered

### 4. Implementation Log
- Chronological append-only log of all changes
- Each commit corresponds to a log entry
- Format: `[YYYY-MM-DD HH:MM] - Title - Description`

### 5. Testing Strategy
- Test cases planned and executed
- Validation approach

### 6. Outcomes
- What was accomplished
- Deviations from plan
- Lessons learned

## File Naming Convention

DPE documents use a hierarchical naming scheme for easy sorting and discovery:

```
DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{short-description}.md
```

**Examples:**
```
DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
DPE_20251031_E02_US2.1_T2.1.1_order-book-structure.md
DPE_20251101_E03_US3.2_T3.2.1_random-policy.md
```

**Components:**
- `YYYYMMDD`: Date started (allows chronological sorting)
- `E{epic}`: Epic number (e.g., E01, E02)
- `US{story}`: User Story number (e.g., US1.1, US2.3)
- `T{task}`: Task number (e.g., T1.1.1, T2.3.4)
- `{short-description}`: Brief kebab-case description

## Design Decision Categories

### Architectural Decisions

Document decisions that affect system structure:
- Module organization
- Trait hierarchies
- Data flow patterns
- State management approaches

**Template:**
```markdown
## Architectural Decision: [Title]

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

**References**: [Links to relevant docs, discussions, or code]
```

### Implementation Decisions

Document tactical choices during development:
- Algorithm selection
- Data structure choices
- Library usage
- Performance optimizations

**Template:**
```markdown
## Implementation Decision: [Title]

**Problem**: [What needs to be implemented?]

**Solution**: [How are we implementing it?]

**Rationale**: [Why this way?]

**Tradeoffs**: [What are we giving up?]

**Code Location**: [Where is this implemented?]
```

### Deviation Decisions

Document when and why you deviate from the original plan:

**Template:**
```markdown
## Deviation: [Title]

**Original Plan**: [What was planned?]

**Actual Implementation**: [What was done instead?]

**Reason for Change**: [Why did we deviate?]

**Impact**: [How does this affect other parts of the system?]

**Updated Plan**: [What's the new direction?]
```

## Commit Discipline

### Commit Frequency

**Commit when:**
- A logical unit of work is complete
- Tests pass for the current change
- A meaningful milestone is reached
- Before switching context to a different subtask

**Don't commit:**
- Broken code (unless explicitly marked as WIP)
- Untested changes
- Without updating the DPE document

### Commit Message Format

```
[Epic.Story.Task] Brief description

Detailed explanation of what changed and why.

DPE: DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md
```

**Example:**
```
[1.1.1] Initialize Rust workspace with narket-core crate

- Created workspace Cargo.toml
- Added narket-core directory with initial dependencies
- Configured workspace members

DPE: DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
```

### Commit Log Entry Format

Each commit must have a corresponding entry in the DPE document:

```markdown
### [YYYY-MM-DD HH:MM] - Commit Title

**Changes Made:**
- Bullet point list of changes
- Be specific about files and functions modified
- Include any new dependencies or configurations

**Rationale:**
- Why these changes were necessary
- How they fit into the overall design

**Testing:**
- What tests were run
- Any validation performed

**Issues Encountered:**
- Problems discovered (if any)
- How they were resolved

**Commit Hash:** `abc1234`
```

## Quality Standards

### Code Quality

All code must meet these standards before committing:
- **Compiles**: No compilation errors
- **Lints**: Passes `cargo clippy` (Rust) or equivalent linters
- **Formats**: Follows `rustfmt` (Rust) or project style guide
- **Tests**: Relevant tests pass
- **Documents**: Public APIs have documentation comments

### Documentation Quality

All DPE documents must:
- Use clear, concise language
- Include code examples where helpful
- Explain the "why" not just the "what"
- Be readable by someone unfamiliar with the task
- Follow the template structure

### Design Quality

All designs must:
- Align with project architecture (see `ARCHITECTURE_SPEC.md`)
- Consider extensibility and maintainability
- Document tradeoffs explicitly
- Include at least one alternative considered
- Address testing strategy

## Review Process

### Self-Review Checklist

Before opening a PR, verify:
- [ ] DPE document is complete and up-to-date
- [ ] All commits have corresponding DPE entries
- [ ] Design decisions are documented with rationale
- [ ] Code meets quality standards
- [ ] Tests are written and passing
- [ ] Documentation is updated
- [ ] No debugging code or commented-out code remains

### PR Description Template

Use the DPE document to create the PR description:

```markdown
## Task: [Epic.Story.Task] - [Title]

**DPE Document:** `DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md`

### Summary
[Brief overview of what was accomplished]

### Design Approach
[Key design decisions from DPE]

### Changes Made
[Organized summary of changes from DPE log]

### Testing
[Testing strategy and results]

### Deviations from Plan
[Any changes from original design, if applicable]

### Review Focus Areas
[Specific areas where reviewer feedback is desired]

### Related Issues
Closes #[issue number]
```

## Anti-Patterns to Avoid

### ❌ Don't Do This

1. **Committing without DPE updates**
   - Every commit needs a DPE entry
   
2. **Deleting DPE content**
   - DPE is append-only; mark sections as superseded instead

3. **Vague commit messages**
   - "fixed stuff" or "updates" are not acceptable

4. **Large, monolithic commits**
   - Break work into logical, reviewable chunks

5. **Design after implementation**
   - Design should be documented before or during, not after

6. **Copy-pasting without attribution**
   - Always document sources and inspirations

7. **Ignoring alternatives**
   - Must consider and document at least one alternative approach

### ✅ Do This Instead

1. **Commit with DPE entry**
   - Update DPE, then commit with reference

2. **Append superseding information**
   - Add "Update: [date] - This approach was superseded by..."

3. **Descriptive commit messages**
   - Explain what, why, and how

4. **Incremental commits**
   - Each commit is a logical step forward

5. **Design-first approach**
   - Write design section before implementation

6. **Proper attribution**
   - "Approach inspired by [source]" or "Algorithm from [paper]"

7. **Document alternatives**
   - "Considered using X but chose Y because..."

## Tools and Automation

### Recommended Tools

- **Git hooks**: Validate commit messages reference DPE documents
- **Templates**: Use DPE template for consistency
- **Checklists**: Use review checklist before PR submission
- **Scripts**: Automate DPE document creation with correct naming

### Git Hooks (Optional)

Create `.git/hooks/commit-msg`:

```bash
#!/bin/bash
# Validate commit message includes DPE reference

commit_msg=$(cat "$1")

if ! echo "$commit_msg" | grep -q "DPE:"; then
    echo "Error: Commit message must reference a DPE document"
    echo "Format: DPE: DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md"
    exit 1
fi
```

## Examples

### Example 1: Simple Task

**Task**: 1.2.1 - Implement basic identifier types

**DPE Document**: `DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md`

**Design Decision**:
```markdown
## Architectural Decision: Newtype Pattern for Identifiers

**Context**: Need type-safe identifiers for agents, assets, and time steps.

**Decision**: Use newtype pattern with tuple structs wrapping primitive types.

**Rationale**: 
- Prevents mixing different ID types
- Zero runtime cost
- Clear type signatures
- Enables custom trait implementations

**Alternatives Considered**:
1. Raw primitives (usize, u64) - Rejected: no type safety
2. Enum variants - Rejected: unnecessary overhead

**Consequences**:
- Positive: Type safety, clear APIs
- Negative: Slightly more verbose
- Risks: None significant
```

**Commit Log Entry**:
```markdown
### [2025-10-31 14:30] - Add AgentId, TimeStep, and AssetId types

**Changes Made:**
- Created `types.rs` module
- Implemented `AgentId` as newtype around `usize`
- Implemented `TimeStep` as newtype around `u64`
- Implemented `AssetId` as newtype around `u32`
- Derived Debug, Clone, Copy, Hash, Eq, PartialEq for all types

**Rationale:**
Using newtype pattern provides type safety without runtime overhead,
preventing accidental mixing of different identifier types.

**Testing:**
- Verified types compile correctly
- Confirmed zero-size overhead with `std::mem::size_of`
- Tested that different ID types cannot be mixed

**Commit Hash:** `a1b2c3d4`
```

### Example 2: Complex Task with Deviation

**Task**: 2.1.2 - Implement order matching logic

**DPE Document**: `DPE_20251031_E02_US2.1_T2.1.2_order-matching.md`

**Initial Design**:
```markdown
## Implementation Decision: Price-Time Priority Matching

**Problem**: Need to match buy and sell orders in order book.

**Solution**: Implement continuous double auction with price-time priority.

**Algorithm**:
1. Sort bids descending by price, then by timestamp
2. Sort asks ascending by price, then by timestamp
3. Match highest bid with lowest ask if bid >= ask
4. Generate Trade objects for matches
5. Remove or update orders based on fill status
```

**Deviation**:
```markdown
## Deviation: Partial Fill Handling

**Original Plan**: Handle partial fills by updating order quantities in place.

**Actual Implementation**: Create new order objects for partial fills.

**Reason for Change**: 
- Discovered that in-place updates complicated order book indexing
- Creating new orders simplifies tracking and maintains immutability
- Performance impact negligible based on profiling

**Impact**: 
- Order book implementation slightly different than planned
- Need to track order relationships for partial fills
- Cleaner separation between filled and unfilled portions

**Updated Plan**: 
- Use `PartialFillTracker` to maintain parent-child order relationships
- Add `parent_order_id` field to Order struct
```

## Continuous Improvement

This framework is living documentation. If you identify improvements:

1. **Propose changes**: Open an issue describing the improvement
2. **Discuss**: Get feedback from other contributors
3. **Update**: Submit PR updating this document
4. **Announce**: Notify team of changes to process

## Questions and Support

If you're unsure about any aspect of this process:

1. **Check examples**: Look at existing DPE documents in the repository
2. **Ask questions**: Open a discussion issue
3. **Iterate**: It's okay to refine your approach as you learn

## Summary

The DPE process ensures that:
- ✅ All work is planned and documented
- ✅ Design decisions are explicit and traceable
- ✅ Changes are logged chronologically
- ✅ Pull requests have complete context
- ✅ Knowledge is preserved for future contributors

**Remember**: The goal is not bureaucracy, but clarity, quality, and maintainability.

