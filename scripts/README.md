# Narket Scripts

Utility scripts to help with the development workflow.

## Available Scripts

### `setup_git.sh`

Configures git for the Narket project.

**What it does:**
- Sets up commit message template
- Enables color output
- Configures helpful git settings

**Usage:**
```bash
./scripts/setup_git.sh
```

**Run this once** when you first clone the repository.

---

### `create_dpe.sh`

Interactive script to create a new DPE document from the template.

**What it does:**
- Prompts for epic, story, task, and description
- Creates properly named DPE document
- Provides next steps and branch name suggestion
- Optionally opens in your editor

**Usage:**
```bash
./scripts/create_dpe.sh
```

**Example session:**
```
Create a new DPE document
=========================

Epic number (e.g., 01): 1
User Story number (e.g., 1.1): 1.2
Task number (e.g., 1.1.1): 1.2.1
Short description (kebab-case, e.g., rust-workspace-init): identifier-types
Your name/username: alice

[INFO] Created DPE document: dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md
[INFO]
[INFO] Next steps:
[INFO] 1. Edit dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md
[INFO] 2. Fill in the metadata section with:
[INFO]    - Epic: E01
[INFO]    - User Story: US1.2
[INFO]    - Task: T1.2.1
[INFO]    - Created: 2025-10-31
[INFO]    - Contributor: @alice
[INFO] 3. Fill in Task Description and Design Plan
[INFO] 4. Commit with: git add dpe/DPE_20251031_E01_US1.2_T1.2.1_identifier-types.md && git commit -m "[1.2.1] Initial design plan for identifier-types"
[INFO]
[INFO] Branch name suggestion: feature/E01-US1.2-T1.2.1-identifier-types
```

---

## Future Scripts

Planned utility scripts:

- `validate_dpe.sh` - Validate DPE document completeness
- `check_commit.sh` - Verify commit message references DPE
- `update_todo.sh` - Helper to update TODO.md status
- `generate_pr.sh` - Generate PR description from DPE

## Contributing Scripts

If you create a new utility script:

1. Make it executable: `chmod +x scripts/your_script.sh`
2. Add documentation to this README
3. Include helpful output and error messages
4. Follow the existing script style (colors, error handling)

## Script Style Guide

**Use colors for output:**
```bash
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}
```

**Use `set -e` for safety:**
```bash
#!/bin/bash
set -e  # Exit on error
```

**Validate inputs:**
```bash
if [ -z "$REQUIRED_VAR" ]; then
    print_error "Required variable not set!"
    exit 1
fi
```

**Provide helpful messages:**
```bash
print_info "Next steps:"
print_info "1. Do this"
print_info "2. Then do that"
```

