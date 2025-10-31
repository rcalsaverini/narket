# Quick Start Guide for Contributors

This is a condensed guide to get you started quickly. For complete details, see [CONTRIBUTION_GUIDE.md](../process/CONTRIBUTION_GUIDE.md).

## Setup (5 minutes)

```bash
# Clone and enter repo
git clone https://github.com/rcalsaverini/narket.git
cd narket

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup component add clippy rustfmt

# Install uv (fast Python package manager)
curl -LsSf https://astral.sh/uv/install.sh | sh

# Install maturin
uv tool install maturin

# Build and test
cd narket-core && cargo build && cargo test
```

## Contribution Workflow (The DPE Process)

### Step 0: Always Start from Main

```bash
# ALWAYS start from main branch
git checkout main
git pull origin main
```

### Step 1: Pick a Task (2 minutes)

```bash
# View available tasks on GitHub
gh issue list

# View a specific task
gh issue view 2

# Assign yourself to the task
gh issue edit 2 --add-assignee @me

# Or use GitHub web interface:
# https://github.com/rcalsaverini/narket/issues
```

**Note:** TODO.md has been deprecated. All tasks are now in GitHub Issues.

### Step 2: Create Branch (1 minute)

```bash
# Create branch with naming convention
git checkout -b feature/E01-US1.1-T1.1.1-rust-workspace

# Git will auto-setup remote on first push (configured)
```

### Step 3: Create DPE Document (5 minutes)

```bash
# Copy template
cp docs/templates/DPE_TEMPLATE.md dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md

# Fill in:
# - Metadata (epic, story, task, date, your name)
# - Task Description (what you're building)
# - Design Plan (your approach)
# - Testing Strategy (how you'll test)

# Commit the plan
git add dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
git commit -m "[1.1.1] Initial design plan for Rust workspace

DPE: dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md"
git push
```

### Step 4: Implement with Commits (ongoing)

For each logical change:

```bash
# 1. Make your code changes
vim src/file.rs

# 2. Test
cargo test

# 3. Add DPE log entry to your DPE document
# Add this to Implementation Log section:
#
# ### [2025-10-31 14:30] - Added workspace Cargo.toml
#
# **Changes Made:**
# - Created workspace-level Cargo.toml
# - Configured workspace members
#
# **Rationale:**
# Needed to set up multi-crate structure.
#
# **Testing:**
# - Verified cargo build succeeds
#
# **Commit Hash:** `will add after commit`

# 4. Commit both code and DPE update
git add src/file.rs dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
git commit -m "[1.1.1] Add workspace Cargo.toml

- Created workspace configuration
- Added narket-core as member

DPE: dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md"

# 5. Add commit hash to DPE log entry
# Edit DPE and add: **Commit Hash:** `abc1234`
git add dpe/DPE_20251031_E01_US1.1_T1.1.1_rust-workspace-init.md
git commit --amend --no-edit

git push
```

### Step 5: Complete DPE (10 minutes)

Before opening PR, complete these DPE sections:
- ✅ All commits logged in Implementation Log
- ✅ Testing Strategy with results
- ✅ Outcomes section (what was accomplished)
- ✅ Lessons Learned
- ✅ Any deviations documented

### Step 6: Open PR (5 minutes)

```bash
# Push final changes
git push

# Open PR using GitHub CLI
gh pr create --base main --title "[1.1.1] Your task title" \
  --body "$(cat dpe/your-dpe-file.md | grep -A 50 '## Summary')"

# Or manually on GitHub web interface
# Use DPE document to write PR description:
# - Copy Summary from DPE
# - Copy Design Approach
# - Copy key changes from Implementation Log
# - Copy Testing results
# - Note any deviations
# - Link to issue: "Closes #2"
```

### Step 7: After Merge - Create New Issues

```bash
# If you discovered new work during development:
gh issue create --title "[Epic X] New task discovered" \
  --body "Description of new work needed..."
```

## DPE Document Structure

Your DPE document should have:

1. **Metadata** - Task info, dates, status
2. **Task Description** - What and why
3. **Design Plan** - How you'll build it
4. **Implementation Log** - Chronological commit history (append-only!)
5. **Testing Strategy** - Test cases and results
6. **Outcomes** - What was accomplished
7. **Lessons Learned** - Insights gained

## Key Rules

### ✅ Do This

- ✅ Write design plan BEFORE coding
- ✅ Update DPE for EVERY commit
- ✅ Test before committing
- ✅ Document WHY, not just WHAT
- ✅ Consider alternatives
- ✅ Commit frequently (small, logical changes)

### ❌ Don't Do This

- ❌ Commit without updating DPE
- ❌ Delete content from DPE (append-only!)
- ❌ Make large, monolithic commits
- ❌ Skip testing
- ❌ Leave debugging code
- ❌ Ignore linter warnings

## Commit Message Format

```
[Epic.Story.Task] Brief description (50 chars max)

Detailed explanation of what changed and why.
- Bullet points for multiple changes
- Be specific

DPE: dpe/DPE_YYYYMMDD_E{epic}_US{story}_T{task}_{description}.md
```

## DPE Log Entry Format

```markdown
### [YYYY-MM-DD HH:MM] - Commit Title

**Changes Made:**
- Change 1 (file: path/to/file.rs, function: name)
- Change 2

**Rationale:**
Why these changes were necessary.

**Testing:**
- Test 1 passed
- Validated behavior X

**Issues Encountered:**
- Problem: [description]
- Resolution: [how fixed]

**Commit Hash:** `abc1234`
```

## Example: Complete Workflow

```bash
# 1. Pick task
# Edit TODO.md: Mark Task 1.2.1 as [P]
git add TODO.md
git commit -m "Mark Task 1.2.1 as picked"
git push origin main

# 2. Create branch
git checkout -b feature/E01-US1.2-T1.2.1-identifier-types
git push -u origin feature/E01-US1.2-T1.2.1-identifier-types

# 3. Create DPE
cp DPE_TEMPLATE.md dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md
# Edit DPE: Fill in metadata, description, design plan
git add dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md
git commit -m "[1.2.1] Initial design plan for identifier types

DPE: dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md"
git push

# 4. Implement (repeat for each change)
vim narket-core/src/types.rs
# Add AgentId, TimeStep, AssetId types
cargo test

# Update DPE with log entry
vim dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md

git add narket-core/src/types.rs dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md
git commit -m "[1.2.1] Add AgentId, TimeStep, and AssetId types

- Implemented newtype wrappers for type safety
- Derived necessary traits
- Added basic tests

DPE: dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md"
git push

# 5. Complete DPE
# Edit DPE: Fill in Outcomes, Lessons Learned
git add dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md
git commit -m "[1.2.1] Complete DPE document

DPE: dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md"
git push

# 6. Open PR
# Go to GitHub/GitLab, create PR, use DPE for description
```

## Common Questions

**Q: How detailed should DPE log entries be?**  
A: Detailed enough that someone else can understand what changed and why. Include file names, function names, and rationale.

**Q: What if I need to change my design mid-implementation?**  
A: Document it in the "Design Deviations" section. Explain what changed, why, and the impact.

**Q: How often should I commit?**  
A: Whenever you complete a logical unit of work. Generally every 30-60 minutes of focused work.

**Q: Can I delete old DPE entries?**  
A: No! DPE is append-only. Mark superseded information with "Update: [date] - ..." instead.

**Q: What if my task is blocked?**  
A: Mark it as [B] in TODO.md, document the blocker in your DPE, and pick a different task.

## Resources

- **Full Guide**: [CONTRIBUTION_GUIDE.md](../process/CONTRIBUTION_GUIDE.md)
- **DPE Framework**: [DESIGN_DECISIONS.md](../process/DESIGN_DECISIONS.md)
- **Template**: [DPE_TEMPLATE.md](../templates/DPE_TEMPLATE.md)
- **Architecture**: [ARCHITECTURE_SPEC.md](../architecture/ARCHITECTURE_SPEC.md)
- **Tasks**: [TODO.md](../../TODO.md)

## Getting Help

- **Questions**: Open a GitHub Discussion
- **Bugs**: Open a GitHub Issue
- **Urgent**: Contact project maintainers

---

**Remember**: The DPE process ensures quality, traceability, and knowledge preservation. It may feel like extra work at first, but it pays off in better code and easier reviews!

Happy coding! 🚀

