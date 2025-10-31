# Narket Development Process - Summary

This document provides a high-level overview of the Narket development process and how all the pieces fit together.

## Overview

Narket uses a structured **Design-Plan-Execution (DPE)** process to ensure quality, traceability, and knowledge preservation throughout development. This process applies to all contributors, whether human or AI.

## Core Documents

### 1. Project Planning & Architecture

| Document | Purpose | When to Read |
|----------|---------|--------------|
| [README.md](../../README.md) | Project overview and quick start | First time visiting repo |
| [TODO.md](../../TODO.md) | All tasks organized by epic/story | When picking work |
| [ARCHITECTURE_SPEC.md](../architecture/ARCHITECTURE_SPEC.md) | System design and patterns | Before designing features |
| [TECH_STACK.md](../architecture/TECH_STACK.md) | Technology choices and rationale | When making tech decisions |

### 2. Contribution Process

| Document | Purpose | When to Read |
|----------|---------|--------------|
| [QUICK_START.md](../guides/QUICK_START.md) | 5-minute guide to contributing | **Start here for new contributors** |
| [CONTRIBUTION_GUIDE.md](CONTRIBUTION_GUIDE.md) | Complete development workflow | For detailed process understanding |
| [DESIGN_DECISIONS.md](DESIGN_DECISIONS.md) | Design decision framework | When documenting design choices |
| [DPE_TEMPLATE.md](../templates/DPE_TEMPLATE.md) | Template for DPE documents | When starting a new task |

### 3. Examples & References

| Document | Purpose | When to Read |
|----------|---------|--------------|
| [dpe/README.md](dpe/README.md) | DPE directory overview | Understanding DPE organization |
| [dpe/DPE_EXAMPLE_*.md](dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md) | Complete DPE example | When creating your first DPE |
| [.cursorrules](.cursorrules) | AI agent development guide | For AI assistants |

## The DPE Process Flow

```
┌─────────────────────────────────────────────────────────────────┐
│                    DESIGN-PLAN-EXECUTION FLOW                    │
└─────────────────────────────────────────────────────────────────┘

1. SELECT TASK
   ├─ Open TODO.md
   ├─ Find available task: [ ] Task X.Y.Z
   ├─ Mark as picked: [P] Task X.Y.Z
   └─ Commit to main

2. CREATE BRANCH
   ├─ Name: feature/E{epic}-US{story}-T{task}-{description}
   ├─ Example: feature/E01-US1.1-T1.1.1-rust-workspace
   └─ Push to remote

3. CREATE DPE DOCUMENT
   ├─ Copy DPE_TEMPLATE.md
   ├─ Name: dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md
   ├─ Fill in metadata
   └─ Commit as first commit

4. WRITE DESIGN PLAN
   ├─ Task description and objectives
   ├─ Design approach and decisions
   ├─ Alternatives considered
   ├─ Testing strategy
   └─ Commit the plan

5. IMPLEMENT (LOOP)
   ├─ Write code
   ├─ Test code
   ├─ Update DPE with log entry
   ├─ Commit code + DPE together
   └─ Repeat until complete

6. COMPLETE DPE
   ├─ Fill in Outcomes section
   ├─ Document lessons learned
   ├─ Verify all sections complete
   └─ Final commit

7. OPEN PULL REQUEST
   ├─ Use DPE for PR description
   ├─ Reference DPE document
   ├─ Request review
   └─ Address feedback

8. MERGE & CLOSE
   ├─ PR approved and merged
   ├─ Mark task complete in TODO.md: [X]
   └─ Delete feature branch
```

## Key Principles

### 1. Documentation is Mandatory

Every code change must be documented in a DPE document. No exceptions.

**Why?** Ensures knowledge is preserved and decisions are traceable.

### 2. Design Before Implementation

Write your design plan before writing code.

**Why?** Prevents rework and ensures coherent architecture.

### 3. Append-Only DPE

Never delete content from DPE documents, only add to them.

**Why?** Preserves history and shows evolution of thinking.

### 4. Commit Discipline

Every commit must have a corresponding DPE log entry.

**Why?** Maintains traceability and provides context for changes.

### 5. One Task at a Time

Focus on completing one task fully before starting another.

**Why?** Prevents context switching and ensures quality.

## Document Relationships

```
                    ┌──────────────┐
                    │  README.md   │
                    │  (Overview)  │
                    └──────┬───────┘
                           │
            ┌──────────────┼──────────────┐
            │              │              │
    ┌───────▼────────┐ ┌──▼──────┐ ┌────▼──────────┐
    │ QUICK_START.md │ │ TODO.md │ │ ARCHITECTURE  │
    │ (How to start) │ │ (Tasks) │ │ _SPEC.md      │
    └───────┬────────┘ └──┬──────┘ └────┬──────────┘
            │              │              │
            │      ┌───────▼──────┐       │
            │      │ Pick a Task  │       │
            │      └───────┬──────┘       │
            │              │              │
    ┌───────▼──────────────▼──────────────▼───────┐
    │        CONTRIBUTION_GUIDE.md                 │
    │        (Complete workflow)                   │
    └───────┬──────────────┬──────────────┬────────┘
            │              │              │
    ┌───────▼────────┐ ┌──▼──────────┐ ┌─▼─────────────┐
    │ DESIGN_        │ │ DPE_        │ │ dpe/          │
    │ DECISIONS.md   │ │ TEMPLATE.md │ │ DPE_*.md      │
    │ (Framework)    │ │ (Template)  │ │ (Documents)   │
    └────────────────┘ └─────────────┘ └───────────────┘
```

## File Naming Conventions

### Branches

```
feature/E{epic}-US{story}-T{task}-{short-description}
```

Examples:
- `feature/E01-US1.1-T1.1.1-rust-workspace`
- `feature/E02-US2.1-T2.1.2-order-matching`

### DPE Documents

```
dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{short-description}.md
```

Examples:
- `dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md`
- `dpe/DPE_20251031_E02_US2.1_T2.1.2_order-matching-logic.md`

### Commit Messages

```
[Epic.Story.Task] Brief description

Detailed explanation.

DPE: dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md
```

Example:
```
[1.1.1] Initialize Rust workspace with narket-core crate

- Created workspace Cargo.toml
- Added narket-core directory
- Configured dependencies

DPE: dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
```

## Common Workflows

### Starting a New Task

1. Read [QUICK_START.md](../guides/QUICK_START.md) if first time
2. Open [TODO.md](../../TODO.md) and pick a task
3. Mark task as picked and commit
4. Create branch with naming convention
5. Copy [DPE_TEMPLATE.md](../templates/DPE_TEMPLATE.md) to new DPE document
6. Fill in metadata and design plan
7. Commit the plan
8. Start implementing

### Making a Code Change

1. Write code
2. Test code (`cargo test` or `pytest`)
3. Add log entry to DPE document
4. Commit code + DPE together with proper message
5. Push to remote

### Completing a Task

1. Ensure all commits have DPE entries
2. Fill in DPE Outcomes section
3. Document lessons learned
4. Run final tests and linting
5. Self-review checklist
6. Open PR using DPE for description
7. Address review feedback
8. Merge when approved
9. Mark task complete in TODO.md

### Handling Blockers

1. Document blocker in DPE
2. Mark task as [B] in TODO.md
3. Pick a different task or help unblock

### Deviating from Plan

1. Document deviation in DPE "Design Deviations" section
2. Explain why and impact
3. Update plan going forward
4. Continue with new approach

## Quality Standards

### Code Quality

- ✅ Compiles without errors
- ✅ Passes all tests
- ✅ Passes linting (`cargo clippy`, `black`)
- ✅ Formatted correctly (`cargo fmt`)
- ✅ Documented (doc comments for public APIs)
- ✅ No debugging code or commented-out code

### DPE Quality

- ✅ All sections filled in
- ✅ Every commit has log entry
- ✅ Design decisions explained with rationale
- ✅ Alternatives considered and documented
- ✅ Testing strategy comprehensive
- ✅ Outcomes and lessons learned captured
- ✅ Clear and readable

### PR Quality

- ✅ DPE document complete
- ✅ All tests pass
- ✅ Code reviewed by self first
- ✅ PR description uses DPE content
- ✅ No merge conflicts
- ✅ Branch up to date with main

## For Different Audiences

### New Contributors

**Start here:**
1. Read [README.md](../../README.md) for project overview
2. Read [QUICK_START.md](../guides/QUICK_START.md) for process overview
3. Look at [dpe/DPE_EXAMPLE_*.md](dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md) for example
4. Pick a simple task from [TODO.md](../../TODO.md)
5. Follow [QUICK_START.md](../guides/QUICK_START.md) step by step

### Experienced Contributors

**Your workflow:**
1. Pick task from [TODO.md](../../TODO.md)
2. Create branch and DPE document
3. Implement following DPE process
4. Open PR when complete

**Reference as needed:**
- [ARCHITECTURE_SPEC.md](../architecture/ARCHITECTURE_SPEC.md) for design patterns
- [DESIGN_DECISIONS.md](DESIGN_DECISIONS.md) for decision framework
- [CONTRIBUTION_GUIDE.md](CONTRIBUTION_GUIDE.md) for process details

### AI Contributors

**Your workflow:**
1. Read relevant documentation first
2. Create comprehensive DPE document
3. Explain all decisions and alternatives
4. Test thoroughly
5. Update DPE after each commit
6. Complete all sections before PR

**Key documents:**
- [.cursorrules](.cursorrules) for AI-specific guidance
- [CONTRIBUTION_GUIDE.md](CONTRIBUTION_GUIDE.md) for complete process
- [DPE_TEMPLATE.md](../templates/DPE_TEMPLATE.md) for document structure

### Reviewers

**Your checklist:**
1. Read DPE document first for context
2. Verify all commits have DPE entries
3. Check design decisions are well-reasoned
4. Ensure testing is comprehensive
5. Verify code quality standards met
6. Provide constructive feedback

## Getting Help

### Questions About Process

1. Check [QUICK_START.md](../guides/QUICK_START.md) for quick answers
2. Read [CONTRIBUTION_GUIDE.md](CONTRIBUTION_GUIDE.md) for details
3. Look at example DPE documents
4. Open a GitHub Discussion
5. Ask project maintainers

### Questions About Design

1. Read [ARCHITECTURE_SPEC.md](../architecture/ARCHITECTURE_SPEC.md)
2. Review existing code
3. Look at related DPE documents
4. Open a GitHub Discussion
5. Ask in PR comments

### Questions About Tasks

1. Read task description in [TODO.md](../../TODO.md)
2. Check dependencies
3. Look at related tasks
4. Open a GitHub Issue
5. Ask project maintainers

## Success Metrics

A successful contribution has:

- ✅ Clear, well-documented design
- ✅ Complete DPE document with all sections
- ✅ Every commit logged and explained
- ✅ Comprehensive tests
- ✅ Clean, maintainable code
- ✅ Thoughtful consideration of alternatives
- ✅ Lessons learned captured

## Summary

The Narket development process ensures:

1. **Quality**: Design before implementation, comprehensive testing
2. **Traceability**: Every change documented and explained
3. **Knowledge Preservation**: DPE documents capture decisions and learnings
4. **Consistency**: Standard process for all contributors
5. **Reviewability**: Complete context for reviewers

**The goal is not bureaucracy, but clarity, quality, and maintainability.**

---

## Quick Reference Card

```
┌─────────────────────────────────────────────────────────────┐
│                  NARKET CONTRIBUTION CHEAT SHEET             │
├─────────────────────────────────────────────────────────────┤
│                                                              │
│  1. Pick task from TODO.md, mark as [P]                     │
│  2. Create branch: feature/E{epic}-US{story}-T{task}-{desc} │
│  3. Create DPE: dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}  │
│  4. Write design plan, commit                                │
│  5. For each change:                                         │
│     - Write code                                             │
│     - Test                                                   │
│     - Update DPE log                                         │
│     - Commit code + DPE together                             │
│  6. Complete DPE (outcomes, lessons)                         │
│  7. Open PR using DPE for description                        │
│  8. Merge, mark task [X] in TODO.md                          │
│                                                              │
│  Remember: DPE is append-only, design before code!           │
│                                                              │
└─────────────────────────────────────────────────────────────┘
```

---

**Welcome to the Narket project! We're excited to have you contribute.** 🚀

