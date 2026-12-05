#!/usr/bin/env bash
set -e

# Pull latest changes and tags
echo "Fetching latest tags and commits from origin..."
git fetch --tags origin
git pull --rebase origin main

# Extract base version
ACTION="${1:-}"
LATEST_TAG=$(git tag --sort=-v:refname | head -n 1)
CURRENT_VER=$(grep '^version =' Cargo.toml | head -n 1 | cut -d'"' -f2)

if [ -n "$LATEST_TAG" ]; then
    BASE_VER="${LATEST_TAG#v}"
else
    BASE_VER="$CURRENT_VER"
fi

IFS='.' read -ra VER_PARTS <<< "$BASE_VER"
MAJOR=${VER_PARTS[0]:-0}
MINOR=${VER_PARTS[1]:-1}
PATCH=${VER_PARTS[2]:-0}

if [ -z "$ACTION" ]; then
    NEW_VER="${MAJOR}.${MINOR}.$((PATCH + 1))"
else
    case "$ACTION" in
        major)
            NEW_VER="$((MAJOR + 1)).0.0"
            ;;
        minor)
            NEW_VER="${MAJOR}.$((MINOR + 1)).0"
            ;;
        patch)
            NEW_VER="${MAJOR}.${MINOR}.$((PATCH + 1))"
            ;;
        v*)
            NEW_VER="${ACTION#v}"
            ;;
        [0-9]*)
            NEW_VER="$ACTION"
            ;;
        *)
            echo "Unknown release action: $ACTION. Use: patch, minor, major, or explicit version (e.g. 0.4.0)"
            exit 1
            ;;
    esac
fi
NEW_TAG="v$NEW_VER"

if git rev-parse "$NEW_TAG" >/dev/null 2>&1; then
    echo "Error: Git tag $NEW_TAG already exists."
    exit 1
fi

echo "Current version: ${LATEST_TAG:-none (Cargo.toml: $CURRENT_VER)}"
echo "Target version:  $NEW_TAG"

echo "Running pre-release validation (check & test)..."
task check
task test

if [ "$NEW_VER" != "$CURRENT_VER" ]; then
    echo "Validation passed. Bumping version in Cargo.toml and README.md..."
    uv run python3 -c '
import pathlib, re, sys
old_ver, new_ver = sys.argv[1], sys.argv[2]
cargo = pathlib.Path("Cargo.toml")
cargo.write_text(re.sub(r"^version = \"[^\"]+\"", f"version = \"{new_ver}\"", cargo.read_text(), count=1, flags=re.MULTILINE))
readme = pathlib.Path("README.md")
if readme.exists():
    readme.write_text(readme.read_text().replace(f"(v{old_ver})", f"(v{new_ver})", 1))
' "$CURRENT_VER" "$NEW_VER"

    cargo check --quiet

    echo "Checking git status..."
    if [ -z "$(git status --porcelain Cargo.toml Cargo.lock)" ]; then
        echo "Error: Cargo.toml or Cargo.lock was not modified."
        exit 1
    fi

    git add Cargo.toml Cargo.lock
    if [ -n "$(git status --porcelain README.md)" ]; then
        git add README.md
    fi
    git commit -m "chore(release): bump version to $NEW_TAG"
else
    echo "Validation passed. Cargo.toml already at $NEW_VER; skipping version bump commit."
fi

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
    echo "Error: Working directory not clean before tagging."
    exit 1
fi

echo "Tagging release..."
git tag -a "$NEW_TAG" -m "Release $NEW_TAG"

echo "Pushing atomically..."
git push --atomic origin main "$NEW_TAG"

echo "Release $NEW_TAG published successfully!"
