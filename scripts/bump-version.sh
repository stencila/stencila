#!/bin/bash

# Unified script to bump the version across all Stencila components
# Usage: bash scripts/bump-version.sh 3.0.0-alpha.1
#        bash scripts/bump-version.sh 3.0.0

set -e

VERSION=$1
NUMBER='(0|[1-9][0-9]*)'
SEMVER="^${NUMBER}\\.${NUMBER}\\.${NUMBER}(-alpha\\.${NUMBER})?$"

# Validate inputs
if [[ $# -ne 1 || ! "$VERSION" =~ $SEMVER ]]; then
    echo "Expected X.Y.Z or X.Y.Z-alpha.N (e.g. 3.0.0-alpha.1), got '$VERSION'" >&2
    exit 1
fi

# PEP 440 spells 3.0.0-alpha.1 as 3.0.0a1. Cargo (including the Python
# extension crate), npm and Git tags all use the SemVer spelling.
PYTHON_VERSION=${VERSION/-alpha./a}

if [[ -n $(git status -s) ]]; then
    echo 'Modified and/or untracked files! Commit or stash first.'
    exit 1
fi

if git show-ref --verify --quiet "refs/tags/v$VERSION"; then
    echo "Tag v$VERSION already exists." >&2
    exit 1
fi

echo "Bumping all components to version $VERSION (Python $PYTHON_VERSION)"

# 0. Ensure generated files are up-to-date
echo "Checking generated files are up-to-date..."
make -C rust generated

if [[ -n $(git status -s) ]]; then
    echo ""
    echo "⚠️  Generated files are out of date. The following files were modified:"
    git status -s
    echo ""
    read -p "Would you like to commit these changes now? [y/N] " -r REPLY
    echo ""
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        git add .
        git commit -m "chore(rust): update generated files"
        echo "✅ Generated files committed."
    else
        echo "Aborting release. Please commit or stash the generated file changes first."
        exit 1
    fi
fi

# 1. Update workspace version in root Cargo.toml (source of truth)
echo "Updating root Cargo.toml..."
sed -i -e "s/^version = .*/version = \"$VERSION\"/" Cargo.toml

# 2. Update npm packages
echo "Updating npm packages..."
sed -i -e "s/\"version\": .*/\"version\": \"$VERSION\",/" ts/package.json
sed -i -e "s/\"version\": .*/\"version\": \"$VERSION\",/" node/package.json
sed -i -e "s/^version = .*/version = \"$VERSION\"/" node/Cargo.toml
sed -i -e "s/\"version\": .*/\"version\": \"$VERSION\",/" web/package.json

# 3. Update Python packages
echo "Updating Python packages..."
sed -i -e "s/^version = .*/version = \"$PYTHON_VERSION\"/" python/stencila_types/pyproject.toml python/stencila/pyproject.toml
sed -i -e "s/\"stencila-types>=[^\"]*\"/\"stencila-types>=$PYTHON_VERSION\"/" python/stencila/pyproject.toml
sed -i -e "s/^version = .*/version = \"$VERSION\"/" python/stencila/Cargo.toml

# 4. Build and update lock files
echo "Building version crate and updating lock files..."
# Building the version crate is sufficient to update Cargo.lock with the new version
# Note: DO NOT use `cargo generate-lockfile` as it would update ALL dependencies to their
# latest versions, which is not desired during a version bump
cargo build -p stencila-version
npm install --package-lock-only --ignore-scripts
# A uv lockfile records the version of the package it locks, so both go stale on a
# bump. Update them here, so that the tagged commit is self-consistent and can be
# built and published as-is, rather than having CI commit the lockfiles back after
# the tag has already been cut.
(cd python/stencila_types && uv lock)
(cd python/stencila && uv lock)

# 5. Update main CHANGELOG
echo "Updating main CHANGELOG..."
# Get the previous version tag for the compare link
PREV_VERSION=$(git describe --tags --match 'v[0-9]*' --abbrev=0 2>/dev/null || echo "vX.X.X")
sed -i "1i# [$VERSION](https://github.com/stencila/stencila/compare/$PREV_VERSION...v$VERSION) ($(date '+%Y-%m-%d'))\n\n\n### Bug Fixes\n\n\n### Features\n\n\n" CHANGELOG.md

# 6. Prompt user to update changelogs before committing
echo ""
echo "✏️  Please update CHANGELOG.md with release notes for v$VERSION."
echo ""
echo "   Tips for writing release notes:"
echo "   - Focus on user-facing changes and highlights, not every commit"
echo "   - Group related changes into paragraphs rather than listing individually"
echo "   - Emphasize new features, important fixes, and breaking changes"
echo "   - Use 'git log --oneline $PREV_VERSION..HEAD' to review commits"
echo ""
read -p "Press Enter when you have updated the changelog and are ready to commit..." -r
echo ""

# 7. Commit and tag
echo "Creating git commit and tag..."
git add .
git commit -m "chore(release): bump version to $VERSION"
git tag "v$VERSION"

echo ""
echo "✅ Version bumped to $VERSION across all components!"
echo ""
echo "Updated:"
echo "  - CLI (Rust workspace)"
echo "  - Main CHANGELOG.md"
echo "  - npm packages (@stencila/types, @stencila/node, @stencila/web)"
echo "  - Python packages (stencila_types, stencila), including uv.lock"
echo ""
echo "Next steps:"
echo "  1. Review the commit: git show"
echo "  2. Push the release: git push && git push origin v$VERSION"
