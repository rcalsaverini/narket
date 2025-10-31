# Narket Documentation Index

Complete guide to all documentation in the Narket repository.

## 🚀 Getting Started

**New to the project? Start here:**

1. **[README.md](../README.md)** - Project overview, features, and quick start
2. **[QUICK_START.md](guides/QUICK_START.md)** - 5-minute guide to contributing (⭐ **START HERE**)
3. **[dpe/DPE_EXAMPLE_*.md](../dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md)** - Complete example of a DPE document

## 📋 Planning & Tasks

| Document | Purpose | Audience |
|----------|---------|----------|
| [TODO.md](../TODO.md) | All project tasks organized by epic and user story | Everyone |
| [ARCHITECTURE_SPEC.md](architecture/ARCHITECTURE_SPEC.md) | System design, patterns, and abstractions | Developers, Architects |
| [TECH_STACK.md](architecture/TECH_STACK.md) | Technology choices and rationale | Developers |

## 📝 Contribution Process

| Document | Purpose | Audience |
|----------|---------|----------|
| [CONTRIBUTION_GUIDE.md](process/CONTRIBUTION_GUIDE.md) | Complete development workflow and guidelines | All Contributors |
| [DESIGN_DECISIONS.md](process/DESIGN_DECISIONS.md) | Framework for documenting design decisions | All Contributors |
| [DPE_TEMPLATE.md](templates/DPE_TEMPLATE.md) | Template for creating DPE documents | All Contributors |
| [PROCESS_SUMMARY.md](process/PROCESS_SUMMARY.md) | High-level overview of the DPE process | All Contributors |

## 📂 DPE Documents

| Document | Purpose | Audience |
|----------|---------|----------|
| [dpe/README.md](../dpe/README.md) | Overview of DPE directory and naming conventions | All Contributors |
| [dpe/DPE_EXAMPLE_*.md](../dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md) | Example of a complete DPE document | All Contributors |
| `dpe/DPE_*.md` | Individual task design documents | Contributors, Reviewers |

## 🤖 AI Development

| Document | Purpose | Audience |
|----------|---------|----------|
| [.cursorrules](../.cursorrules) | AI agent development guide and commands | AI Assistants |

## 🛠️ Scripts & Tools

| Document | Purpose | Audience |
|----------|---------|----------|
| [scripts/README.md](../scripts/README.md) | Overview of utility scripts | All Contributors |
| [scripts/setup_git.sh](../scripts/setup_git.sh) | Configure git for the project | All Contributors |
| [scripts/create_dpe.sh](../scripts/create_dpe.sh) | Create new DPE documents | All Contributors |
| [.gitmessage](../.gitmessage) | Git commit message template | All Contributors |

## 📚 Documentation by Use Case

### I want to understand the project

1. [README.md](../README.md) - Project overview
2. [ARCHITECTURE_SPEC.md](architecture/ARCHITECTURE_SPEC.md) - System design
3. [TECH_STACK.md](architecture/TECH_STACK.md) - Technology choices

### I want to contribute code

1. [QUICK_START.md](guides/QUICK_START.md) - Quick overview
2. [CONTRIBUTION_GUIDE.md](process/CONTRIBUTION_GUIDE.md) - Complete process
3. [TODO.md](../TODO.md) - Pick a task
4. [DPE_TEMPLATE.md](templates/DPE_TEMPLATE.md) - Create DPE document
5. [dpe/DPE_EXAMPLE_*.md](../dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md) - See example

### I want to understand the contribution process

1. [QUICK_START.md](guides/QUICK_START.md) - Quick overview
2. [PROCESS_SUMMARY.md](process/PROCESS_SUMMARY.md) - Process overview
3. [CONTRIBUTION_GUIDE.md](process/CONTRIBUTION_GUIDE.md) - Detailed workflow
4. [DESIGN_DECISIONS.md](process/DESIGN_DECISIONS.md) - Decision framework

### I want to document a design decision

1. [DESIGN_DECISIONS.md](process/DESIGN_DECISIONS.md) - Framework and templates
2. [DPE_TEMPLATE.md](templates/DPE_TEMPLATE.md) - Document structure
3. [dpe/DPE_EXAMPLE_*.md](../dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md) - See example

### I want to review a pull request

1. Read the DPE document referenced in PR description
2. [CONTRIBUTION_GUIDE.md](process/CONTRIBUTION_GUIDE.md) - Section on Code Review
3. [DESIGN_DECISIONS.md](process/DESIGN_DECISIONS.md) - Quality standards

### I'm an AI assistant working on a task

1. [.cursorrules](../.cursorrules) - AI-specific guidance
2. [CONTRIBUTION_GUIDE.md](process/CONTRIBUTION_GUIDE.md) - Complete workflow
3. [ARCHITECTURE_SPEC.md](architecture/ARCHITECTURE_SPEC.md) - System design
4. [DPE_TEMPLATE.md](templates/DPE_TEMPLATE.md) - Document structure
5. [dpe/DPE_EXAMPLE_*.md](../dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md) - See example

## 📖 Documentation by Type

### Process Documentation

- [CONTRIBUTION_GUIDE.md](process/CONTRIBUTION_GUIDE.md) - Development workflow
- [DESIGN_DECISIONS.md](process/DESIGN_DECISIONS.md) - Design decision framework
- [PROCESS_SUMMARY.md](process/PROCESS_SUMMARY.md) - Process overview
- [QUICK_START.md](guides/QUICK_START.md) - Quick reference

### Technical Documentation

- [ARCHITECTURE_SPEC.md](architecture/ARCHITECTURE_SPEC.md) - System architecture
- [TECH_STACK.md](architecture/TECH_STACK.md) - Technology stack
- [TODO.md](../TODO.md) - Task breakdown

### Templates & Examples

- [DPE_TEMPLATE.md](templates/DPE_TEMPLATE.md) - DPE document template
- [dpe/DPE_EXAMPLE_*.md](../dpe/DPE_EXAMPLE_E01_US1.2_T1.2.1_identifier-types.md) - Complete example
- [.gitmessage](../.gitmessage) - Commit message template

### Tools & Utilities

- [scripts/README.md](../scripts/README.md) - Script documentation
- [scripts/setup_git.sh](../scripts/setup_git.sh) - Git configuration
- [scripts/create_dpe.sh](../scripts/create_dpe.sh) - DPE creation

## 🎯 Quick Reference

### File Naming Conventions

**Branches:**
```
feature/E{epic}-US{story}-T{task}-{description}
Example: feature/E01-US1.1-T1.1.1-rust-workspace
```

**DPE Documents:**
```
dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md
Example: dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
```

**Commit Messages:**
```
[Epic.Story.Task] Brief description

Detailed explanation.

DPE: dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md
```

### Workflow Summary

```
1. Pick task from TODO.md → Mark as [P]
2. Create branch → feature/E{epic}-US{story}-T{task}-{desc}
3. Create DPE → dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{desc}.md
4. Write design plan → Commit
5. Implement → Update DPE for each commit
6. Complete DPE → Open PR
7. Merge → Mark task [X] in TODO.md
```

### Key Principles

1. **Documentation is mandatory** - No code without DPE
2. **Design before implementation** - Plan first, code second
3. **Append-only DPE** - Never delete, only add
4. **Commit discipline** - Every commit has DPE entry
5. **One task at a time** - Focus and complete

## 📊 Documentation Statistics

| Category | Count | Notes |
|----------|-------|-------|
| Process Docs | 4 | Contribution, Design, Process, Quick Start |
| Technical Docs | 3 | Architecture, Tech Stack, TODO |
| Templates | 2 | DPE Template, Commit Template |
| Examples | 1 | Complete DPE example |
| Scripts | 2 | Git setup, DPE creation |
| Support Docs | 4 | READMEs, Index, Cursorrules |

## 🔄 Document Relationships

```
README.md (Entry Point)
    │
    ├─→ docs/guides/QUICK_START.md (New Contributors)
    │       │
    │       ├─→ TODO.md (Pick Task)
    │       ├─→ docs/process/CONTRIBUTION_GUIDE.md (Process)
    │       └─→ docs/templates/DPE_TEMPLATE.md (Create Doc)
    │
    ├─→ docs/architecture/ARCHITECTURE_SPEC.md (Technical)
    │       └─→ docs/architecture/TECH_STACK.md
    │
    ├─→ docs/process/CONTRIBUTION_GUIDE.md (Detailed Process)
    │       ├─→ docs/process/DESIGN_DECISIONS.md (Framework)
    │       ├─→ docs/templates/DPE_TEMPLATE.md (Template)
    │       └─→ dpe/DPE_EXAMPLE_*.md (Example)
    │
    └─→ docs/process/PROCESS_SUMMARY.md (Overview)
            └─→ All process docs
```

## 🆘 Getting Help

### Process Questions

1. Check [QUICK_START.md](guides/QUICK_START.md)
2. Read [CONTRIBUTION_GUIDE.md](process/CONTRIBUTION_GUIDE.md)
3. Review [PROCESS_SUMMARY.md](process/PROCESS_SUMMARY.md)
4. Look at example DPE documents
5. Open a GitHub Discussion

### Technical Questions

1. Read [ARCHITECTURE_SPEC.md](architecture/ARCHITECTURE_SPEC.md)
2. Check [TECH_STACK.md](architecture/TECH_STACK.md)
3. Review existing code
4. Look at related DPE documents
5. Open a GitHub Issue

### Task Questions

1. Read task in [TODO.md](../TODO.md)
2. Check dependencies
3. Look at related tasks
4. Open a GitHub Issue

## 📝 Document Maintenance

### Updating Documentation

When updating documentation:
1. Keep this index up to date
2. Update cross-references
3. Maintain consistency in formatting
4. Add to document history (if applicable)

### Adding New Documentation

When adding new documentation:
1. Add entry to this index
2. Add to appropriate section
3. Update related documents
4. Update README if needed

### Deprecating Documentation

When deprecating documentation:
1. Mark as deprecated in this index
2. Add deprecation notice to document
3. Provide migration path
4. Update cross-references

## 🏆 Best Practices

### For Documentation Writers

- ✅ Use clear, concise language
- ✅ Include examples
- ✅ Provide context and rationale
- ✅ Link to related documents
- ✅ Keep formatting consistent
- ✅ Update cross-references

### For Documentation Readers

- ✅ Start with overview documents
- ✅ Follow recommended reading order
- ✅ Check document dates for currency
- ✅ Read related documents for context
- ✅ Provide feedback on clarity

## 📅 Document Status

| Document | Status | Last Updated | Notes |
|----------|--------|--------------|-------|
| README.md | ✅ Current | 2025-10-31 | Entry point |
| docs/guides/QUICK_START.md | ✅ Current | 2025-10-31 | New contributor guide |
| docs/process/CONTRIBUTION_GUIDE.md | ✅ Current | 2025-10-31 | Complete workflow |
| docs/process/DESIGN_DECISIONS.md | ✅ Current | 2025-10-31 | Decision framework |
| docs/templates/DPE_TEMPLATE.md | ✅ Current | 2025-10-31 | Document template |
| docs/process/PROCESS_SUMMARY.md | ✅ Current | 2025-10-31 | Process overview |
| docs/architecture/ARCHITECTURE_SPEC.md | ✅ Current | 2025-10-31 | System design |
| docs/architecture/TECH_STACK.md | ✅ Current | 2025-10-31 | Tech decisions |
| TODO.md | ✅ Current | 2025-10-31 | Task list |

---

**Last Updated:** 2025-10-31  
**Maintained By:** Project Team  
**Questions?** Open a GitHub Discussion

---

**Welcome to Narket! We're excited to have you here.** 🚀

