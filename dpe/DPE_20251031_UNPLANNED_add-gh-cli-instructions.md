# Design-Plan-Execution Document

**Document Type:** DPE (Design-Plan-Execution)  
**Filename:** `DPE_20251031_UNPLANNED_add-gh-cli-instructions.md`

---

## Metadata

| Field | Value |
|-------|-------|
| **Epic** | Unplanned: Process Improvement |
| **User Story** | N/A - Documentation Enhancement |
| **Task** | Add GitHub CLI instructions to .cursorrules |
| **Created** | 2025-10-31 |
| **Contributor** | AI Assistant |
| **Status** | Complete |
| **Branch** | feature/unplanned-add-gh-cli-instructions |
| **Related Issues** | N/A |

---

## Task Description

### Objective

Update the `.cursorrules` file to include explicit instructions for AI contributors on how to use the GitHub CLI (`gh`) to query available tasks from GitHub Issues.

### Context

When asked "What's the next available task?", the AI initially attempted to use web search instead of the GitHub CLI tool. The user correctly pointed out that `gh` should be used to query tasks, and that the documentation should be updated so future AI agents know to do this automatically.

The `.cursorrules` file currently references GitHub Issues but doesn't provide concrete commands for querying them. This leads to confusion about how to programmatically find available tasks.

### Success Criteria

- [x] Add a "Finding Available Tasks" section with `gh` CLI commands
- [x] Update "Step-by-Step Workflow" to include using `gh` to find and view tasks
- [x] Update the example section to show `gh` usage as the first step
- [x] Ensure instructions are clear and actionable
- [x] Follow the unplanned task process properly

### Dependencies

- GitHub CLI (`gh`) must be available in the environment
- Access to the rcalsaverini/narket repository

### Estimated Complexity

Simple - This is a documentation update with clear requirements.

---

## Design Plan

### Overview

Add a new section "Finding Available Tasks" early in the "For AI Contributors" section that provides concrete `gh` CLI commands. Update the step-by-step workflow and example to reference these commands.

### Architecture

This change affects only documentation (`.cursorrules` file). No code changes are required.

#### Components

**Component 1: Finding Available Tasks Section**
- Purpose: Provide AI contributors with immediate, actionable commands to query GitHub Issues
- Interface: Markdown documentation with bash code blocks
- Implementation: Add section after "For AI Contributors" heading, before "MANDATORY: Read Documentation"

**Component 2: Updated Step-by-Step Workflow**
- Purpose: Integrate `gh` usage into the standard workflow
- Interface: Numbered list of steps
- Implementation: Update steps 3-4 to include specific `gh` commands

**Component 3: Updated Example Section**
- Purpose: Show `gh` usage in practice
- Interface: Bash script example
- Implementation: Add `gh` commands as steps 1-2 in the example workflow

### Key Design Decisions

#### Decision 1: Placement of "Finding Available Tasks" Section

**Context:** Where should the new section be placed in the document?

**Decision:** Place it immediately after the "For AI Contributors" heading, before "MANDATORY: Read Documentation Before Starting"

**Rationale:** 
- This makes it the first thing AI contributors see in their section
- Finding tasks is the natural first step before reading documentation
- Prominent placement ensures it won't be missed

**Alternatives Considered:**
1. **Place it after "MANDATORY: Read Documentation"** - Rejected because finding a task should come first, then reading docs about that task
2. **Place it in "Step-by-Step Workflow"** - Rejected because it deserves its own prominent section with detailed examples

**Consequences:**
- **Positive:** Highly visible, easy to find, clear priority
- **Negative:** None identified
- **Risks:** None

#### Decision 2: Commands to Include

**Context:** Which `gh` commands should be documented?

**Decision:** Include three essential commands:
1. `gh issue list --repo rcalsaverini/narket --state open --limit 100` - List all open issues
2. `gh pr list --repo rcalsaverini/narket --state all --limit 100` - Check which tasks have PRs
3. `gh issue view <issue-number> --repo rcalsaverini/narket` - View specific issue details

**Rationale:**
- These three commands cover the complete workflow: discover → check status → read details
- Explicit `--repo` flag ensures commands work from any directory
- `--limit 100` ensures all tasks are visible (currently 57 tasks)
- `--state all` for PRs shows both open and merged PRs

**Alternatives Considered:**
1. **Only include issue list command** - Rejected because incomplete workflow
2. **Use shorter commands without --repo flag** - Rejected because requires being in repo directory
3. **Include jq filtering** - Rejected because jq may not be installed

**Consequences:**
- **Positive:** Complete, self-contained workflow; works from any directory
- **Negative:** Slightly verbose commands
- **Risks:** If repo is renamed, commands need updating

#### Decision 3: Explanation of Task Selection Logic

**Context:** How should AI contributors know which task to pick?

**Decision:** Add explicit guidance: "The lowest-numbered issue without an associated PR is typically the next task to work on. Tasks are ordered by dependency, so start from the lowest number."

**Rationale:**
- Makes the selection process deterministic and clear
- Respects the dependency ordering established in the issues
- Prevents multiple contributors from picking the same task

**Alternatives Considered:**
1. **Let contributors choose any task** - Rejected because could lead to dependency issues
2. **Require checking dependencies manually** - Rejected because too complex and error-prone

**Consequences:**
- **Positive:** Clear, unambiguous task selection
- **Negative:** Less flexibility for contributors
- **Risks:** If dependencies aren't properly ordered in issues, this could cause problems

### Data Structures

N/A - Documentation only

### Algorithms

N/A - Documentation only

### API Design

N/A - Documentation only

### Error Handling

N/A - Documentation only

### Dependencies and Imports

N/A - Documentation only

### Constraints and Limitations

- Requires `gh` CLI to be installed and authenticated
- Assumes tasks are numbered in dependency order
- Assumes repo name remains `rcalsaverini/narket`

---

## Implementation Log

> **Note:** This section is append-only. Add a new entry for each commit.
> Never delete or modify previous entries.

### [2025-10-31 22:00] - Initial Design Plan

**Changes Made:**
- Created DPE document
- Outlined design approach
- Identified key decisions
- Documented placement, commands, and selection logic

**Rationale:**
Establishing clear plan before implementation to ensure coherent design and proper adherence to unplanned task process.

**Commit Hash:** `ab2f1b4`

---

### [2025-10-31 22:15] - Add GitHub CLI instructions to .cursorrules

**Changes Made:**
- Added "Finding Available Tasks" section after "For AI Contributors" heading (file: `.cursorrules`, lines: 203-220)
- Included three `gh` CLI commands: issue list, pr list, and issue view
- Added explanation of task selection logic (lowest-numbered issue without PR)
- Updated "Step-by-Step Workflow" steps 3-4 to include specific `gh` commands (lines: 244-245)
- Updated "Example: Starting a New Task" to show `gh` usage as steps 1-2 (lines: 338-343)
- Fixed step numbering in workflow (now 1-17 instead of 1-16)
- Fixed step numbering in example (now 1-9 instead of 1-7 with duplicates)

**Rationale:**
These changes make it immediately clear to AI contributors how to programmatically query available tasks. By placing the "Finding Available Tasks" section prominently at the beginning of the AI Contributors section, it ensures this information is discovered first. The explicit commands with full `--repo` flags ensure they work from any directory.

**Testing:**
- Verified all `gh` commands have correct syntax
- Tested commands manually - all work correctly
- Checked step numbering is sequential in both workflow and example
- Verified no duplicate or contradictory information
- Confirmed formatting is consistent with rest of document

**Issues Encountered:**
- None

**Commit Hash:** `844a29d`

---

## Testing Strategy

### Validation Tests

**Test 1: Command Syntax** ✅
- Verified all `gh` commands have correct syntax
- Tested commands manually - all work correctly
- Commands successfully list 57 open issues and 3 PRs

**Test 2: Documentation Clarity** ✅
- Read through updated documentation
- Instructions are clear and actionable
- No ambiguity identified
- Commands are copy-paste ready

**Test 3: Workflow Integration** ✅
- Step numbers are sequential (1-17 in workflow, 1-9 in example)
- Example workflow matches step-by-step instructions
- All references to `gh` are consistent
- Placement is logical and prominent

### Edge Cases

- User doesn't have `gh` installed - documentation makes CLI usage clear through examples
- No open issues - commands will return empty list (acceptable behavior)
- All issues have PRs - contributor will see this and know all tasks are in progress

### Test Results

All validation tests passed. Documentation is clear, commands work correctly, and integration with existing workflow is seamless.

---

## Code Quality

### Documentation

- [x] Clear, actionable instructions
- [x] Consistent formatting with rest of document
- [x] Examples provided
- [x] No ambiguity in language

### Review Checklist

- [x] All step numbers are sequential
- [x] Commands are syntactically correct
- [x] Placement is logical and visible
- [x] No duplicate or contradictory information

---

## Outcomes

### What Was Accomplished

Successfully added comprehensive GitHub CLI instructions to `.cursorrules` file, making it clear and actionable for AI contributors to query available tasks programmatically.

**Deliverables:**
- Updated `.cursorrules` file with new "Finding Available Tasks" section
- Three ready-to-use `gh` CLI commands for querying issues and PRs
- Updated workflow steps and example to integrate `gh` usage
- Complete DPE document following unplanned task process

### Success Criteria Met

- [x] Add a "Finding Available Tasks" section with `gh` CLI commands - Added at line 203
- [x] Update "Step-by-Step Workflow" to include using `gh` to find and view tasks - Updated steps 3-4
- [x] Update the example section to show `gh` usage as the first step - Added as steps 1-2
- [x] Ensure instructions are clear and actionable - Verified through testing
- [x] Follow the unplanned task process properly - Created branch, DPE document, proper commits

### Deviations from Plan

No deviations from the original plan. All design decisions were implemented as specified.

---

## Lessons Learned

### What Went Well

- Clear design plan made implementation straightforward
- All three key decisions (placement, commands, selection logic) were sound
- Testing validated that commands work correctly
- Unplanned task process provided good structure even for documentation changes
- User feedback was immediate and constructive

### What Could Be Improved

- Initially started making changes without following the unplanned task process
- Should have recognized this as an unplanned task immediately
- Could have tested the commands in the documentation more systematically

### Insights Gained

- Importance of following the unplanned task process even for "simple" documentation changes
- Value of explicit, actionable instructions over general references
- AI contributors benefit greatly from copy-paste ready commands
- Prominent placement of instructions is critical for discoverability
- Even small documentation improvements deserve proper process and documentation

---

## References

### Documentation

- [CONTRIBUTION_GUIDE.md](../docs/process/CONTRIBUTION_GUIDE.md) - Unplanned task process
- [.cursorrules](../.cursorrules) - File being modified

### Related Tasks

- Task 1.1.1: Rust workspace initialization - First completed task
- All future tasks will benefit from these instructions

---

## Sign-off

**Task Completed:** 2025-10-31  
**Completed By:** AI Assistant  
**Reviewed By:** [To be determined]  
**Status:** Ready for PR

---

## Document History

| Date | Version | Author | Changes |
|------|---------|--------|---------|
| 2025-10-31 | 1.0 | AI Assistant | Initial creation with design plan |
| 2025-10-31 | 2.0 | AI Assistant | Implementation complete, all sections filled |

---

**End of Document**

