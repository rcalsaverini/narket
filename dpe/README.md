# Design-Plan-Execution (DPE) Documents

This directory contains all Design-Plan-Execution documents for the Narket project.

## Purpose

DPE documents serve as the source of truth for:
- Design decisions made during development
- Implementation progress and changes
- Testing strategies and results
- Lessons learned and insights gained

## Naming Convention

```
DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{short-description}.md
```

**Examples:**
- `DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md`
- `DPE_20251031_E02_US2.1_T2.1.2_order-matching-logic.md`
- `DPE_20251101_E03_US3.2_T3.2.1_random-policy-impl.md`

## Organization

Files are automatically sorted by:
1. **Date** (YYYYMMDD) - Chronological order
2. **Epic** (E##) - Project phase
3. **User Story** (US#.#) - Feature grouping
4. **Task** (T#.#.#) - Specific work item

## Usage

### For Contributors

1. **Create** a DPE document when starting a new task
2. **Use** the template from [DPE_TEMPLATE.md](../docs/templates/DPE_TEMPLATE.md)
3. **Update** the document with every commit
4. **Complete** all sections before opening a PR

### For Reviewers

1. **Read** the DPE document before reviewing code
2. **Verify** that all commits have corresponding log entries
3. **Check** that design decisions are well-documented
4. **Ensure** testing strategy is comprehensive

## Structure

Each DPE document contains:

1. **Metadata** - Task identification and tracking
2. **Task Description** - Objectives and success criteria
3. **Design Plan** - Approach, decisions, and alternatives
4. **Implementation Log** - Chronological commit history (append-only)
5. **Design Deviations** - Changes from original plan
6. **Testing Strategy** - Test cases and results
7. **Outcomes** - What was accomplished and learned
8. **References** - Related documents and resources

## Guidelines

### Append-Only Policy

- **Never delete** content from DPE documents
- **Never modify** previous log entries
- **Always add** new information to the end of sections
- **Mark superseded** information with updates

### Commit Discipline

Every commit must:
- Have a corresponding entry in the Implementation Log
- Reference the DPE document in the commit message
- Include what changed, why, and how it was tested

### Quality Standards

DPE documents must:
- Be clear and concise
- Explain the "why" not just the "what"
- Include code examples where helpful
- Document alternatives considered
- Be readable by someone unfamiliar with the task

## Examples

See existing DPE documents in this directory for examples of:
- Well-documented design decisions
- Comprehensive implementation logs
- Effective deviation documentation
- Thorough testing strategies

## Resources

- [Contribution Guide](../docs/process/CONTRIBUTION_GUIDE.md) - Full development workflow
- [Design Decisions Framework](../docs/process/DESIGN_DECISIONS.md) - Detailed DPE process
- [DPE Template](../docs/templates/DPE_TEMPLATE.md) - Template for new documents
- [Architecture Spec](../docs/architecture/ARCHITECTURE_SPEC.md) - System architecture reference

## Questions?

If you have questions about the DPE process:
1. Read the [Design Decisions Framework](../docs/process/DESIGN_DECISIONS.md)
2. Review existing DPE documents for examples
3. Open a discussion issue
4. Ask project maintainers

---

**Remember**: DPE documents are not bureaucracy—they're a tool for clarity, quality, and knowledge preservation.

