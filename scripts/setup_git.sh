#!/bin/bash
# Script to configure git for the Narket project

set -e

# Colors for output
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

# Check if we're in a git repository
if [ ! -d ".git" ]; then
    print_error "Not in a git repository!"
    exit 1
fi

print_info "Setting up git configuration for Narket project..."
echo ""

# Set commit template
if [ -f ".gitmessage" ]; then
    git config commit.template .gitmessage
    print_info "✓ Commit template configured"
else
    print_warning "✗ .gitmessage not found, skipping commit template setup"
fi

# Configure git to use color
git config color.ui auto
print_info "✓ Color output enabled"

# Show branch in prompt (optional)
git config --global color.branch auto
git config --global color.diff auto
git config --global color.status auto
print_info "✓ Color configuration updated"

echo ""
print_info "Git configuration complete!"
echo ""
print_info "Recommended additional configuration:"
echo ""
echo "  # Set your name and email (if not already set)"
echo "  git config user.name \"Your Name\""
echo "  git config user.email \"your.email@example.com\""
echo ""
echo "  # Enable helpful aliases"
echo "  git config alias.st status"
echo "  git config alias.co checkout"
echo "  git config alias.br branch"
echo "  git config alias.ci commit"
echo "  git config alias.unstage 'reset HEAD --'"
echo "  git config alias.last 'log -1 HEAD'"
echo ""
print_info "When you commit, the template will be pre-filled."
print_info "Remember to update the DPE reference with your actual DPE document!"

