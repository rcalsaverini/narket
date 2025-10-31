#!/bin/bash
# Script to create a new DPE document from template

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to print colored output
print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

# Check if we're in the narket repository
if [ ! -f "docs/templates/DPE_TEMPLATE.md" ]; then
    print_error "docs/templates/DPE_TEMPLATE.md not found. Are you in the narket repository root?"
    exit 1
fi

# Get current date
DATE=$(date +%Y%m%d)

# Prompt for epic, story, task
echo "Create a new DPE document"
echo "========================="
echo ""

read -p "Epic number (e.g., 01): " EPIC
read -p "User Story number (e.g., 1.1): " STORY
read -p "Task number (e.g., 1.1.1): " TASK
read -p "Short description (kebab-case, e.g., rust-workspace-init): " DESC
read -p "Your name/username: " AUTHOR

# Validate inputs
if [ -z "$EPIC" ] || [ -z "$STORY" ] || [ -z "$TASK" ] || [ -z "$DESC" ]; then
    print_error "All fields are required!"
    exit 1
fi

# Format epic number with leading zero if needed
EPIC_FORMATTED=$(printf "%02d" $EPIC)

# Create filename
FILENAME="dpe/DPE_${DATE}_E${EPIC_FORMATTED}_US${STORY}_T${TASK}_${DESC}.md"

# Check if file already exists
if [ -f "$FILENAME" ]; then
    print_error "File already exists: $FILENAME"
    exit 1
fi

# Copy template
cp docs/templates/DPE_TEMPLATE.md "$FILENAME"

# Replace placeholders in the file
# This is a simple version - you might want to use sed or a more sophisticated tool
print_info "Created DPE document: $FILENAME"
print_info ""
print_info "Next steps:"
print_info "1. Edit $FILENAME"
print_info "2. Fill in the metadata section with:"
print_info "   - Epic: E${EPIC_FORMATTED}"
print_info "   - User Story: US${STORY}"
print_info "   - Task: T${TASK}"
print_info "   - Created: $(date +%Y-%m-%d)"
print_info "   - Contributor: @${AUTHOR}"
print_info "3. Fill in Task Description and Design Plan"
print_info "4. Commit with: git add $FILENAME && git commit -m \"[${TASK}] Initial design plan for ${DESC}\""
print_info ""
print_info "Branch name suggestion: feature/E${EPIC_FORMATTED}-US${STORY}-T${TASK}-${DESC}"

# Open in editor if EDITOR is set
if [ -n "$EDITOR" ]; then
    print_info "Opening in $EDITOR..."
    $EDITOR "$FILENAME"
fi

