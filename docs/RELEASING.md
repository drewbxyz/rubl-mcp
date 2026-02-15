# Release Process

This project uses [`cargo-release`](https://github.com/crate-ci/cargo-release) for streamlined version management and releases.

## Versioning Strategy

This project follows [Semantic Versioning](https://semver.org/):

- **Patch** (0.1.0 → 0.1.1): Bug fixes, minor changes
- **Minor** (0.1.0 → 0.2.0): New features, backward compatible
- **Major** (0.1.0 → 1.0.0): Breaking changes

**Version synchronization:**

- Versions in `Cargo.toml` and `manifest.json` are automatically kept in sync
- `Cargo.toml` is the single source of truth

## Prerequisites

Install cargo-release (one-time global install):

```bash
cargo install cargo-release
```

## Release Steps

### 1. Ensure All Changes Are Committed

Make sure your working directory is clean and all changes are committed to `main`:

```bash
git status
```

### 2. Run Tests Locally

Verify everything passes:

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --all -- --check
```

### 3. Create a Release

Use cargo-release to bump version, tag, and publish:

```bash
# Stable releases
cargo release patch -x      # 0.1.0 → 0.1.1
cargo release minor -x      # 0.1.0 → 0.2.0
cargo release major -x      # 0.1.0 → 1.0.0

# Prerelease versions
cargo release alpha -x      # 0.1.0 → 0.1.1-alpha.1 or 0.1.0-alpha.6 → 0.1.0-alpha.7
cargo release beta -x       # 0.1.0 → 0.1.1-beta.1
cargo release rc -x         # 0.1.0 → 0.1.1-rc.1

# Remove prerelease suffix (go to stable)
cargo release release -x    # 0.1.0-alpha.6 → 0.1.0
```

**Note**: `-x` is short for `--execute`. Omit it to do a dry run first.

### 4. What Happens Automatically

When you run `cargo release`:

1. ✅ Updates `Cargo.toml` version
2. ✅ Updates `manifest.json` version (auto-synced)
3. ✅ Creates a git commit: `chore: release X.Y.Z`
4. ✅ Creates a git tag: `vX.Y.Z`
5. ✅ Pushes commit and tag to GitHub
6. ✅ Publishes crate to crates.io

Then, GitHub Actions automatically:

7. ✅ Verifies the tag matches Cargo.toml version
8. ✅ Builds MCPB bundles for macOS and Windows
9. ✅ Creates a GitHub Release with the bundles

**Note**: The version in `manifest.json` is automatically synchronized with `Cargo.toml` during the release process.

## Understanding Version Levels

### Stable Releases

**`patch`**, **`minor`**, **`major`** - Always produce stable versions:

- No prerelease suffixes
- `patch`: `0.1.0` → `0.1.1`
- `minor`: `0.1.0` → `0.2.0`
- `major`: `0.1.0` → `1.0.0`

### Prerelease Versions

**`alpha`**, **`beta`**, **`rc`** - Create or increment prerelease versions:

- `alpha`: `0.1.0` → `0.1.1-alpha.1`, then `→ 0.1.1-alpha.2`, etc.
- `beta`: `0.1.0` → `0.1.1-beta.1`, then `→ 0.1.1-beta.2`, etc.
- `rc`: `0.1.0` → `0.1.1-rc.1`, then `→ 0.1.1-rc.2`, etc.

### Release Level

**`release`** - Removes the prerelease suffix:

- `0.1.0-alpha.6` → `0.1.0`
- `0.3.0-beta.2` → `0.3.0`
- `0.2.1-rc.1` → `0.2.1`

## Common Workflows

### Simple Stable Releases

```bash
# 0.1.0 → 0.1.1 → 0.1.2 → 0.2.0
cargo release patch -x
cargo release patch -x
cargo release minor -x
```

### Beta Testing Workflow

```bash
# Start beta for next version
cargo release beta -x        # 0.2.0 → 0.2.1-beta.1

# Iterate on beta
cargo release beta -x        # 0.2.1-beta.1 → 0.2.1-beta.2
cargo release beta -x        # 0.2.1-beta.2 → 0.2.1-beta.3

# Release candidate
cargo release rc -x          # 0.2.1-beta.3 → 0.2.1-rc.1

# Final release
cargo release release -x     # 0.2.1-rc.1 → 0.2.1
```

### Transitioning from Prerelease to Stable

If you're currently on a prerelease version (e.g., `0.1.0-alpha.6`):

**Option 1: Remove suffix (recommended)**

```bash
# 0.1.0-alpha.6 → 0.1.0
cargo release release -x
```

**Option 2: Jump to next minor version**

```bash
# 0.1.0-alpha.6 → 0.2.0
cargo release minor -x
```

**Option 3: Continue with more prereleases**

```bash
# 0.1.0-alpha.6 → 0.1.0-alpha.7
cargo release alpha -x

# Then later, use Option 1 or 2
```

## Manual Alternative

If you prefer to manage versions manually:

1. Update versions in both files:

   ```toml
   # Cargo.toml
   version = "0.1.1"
   ```

   ```json
   # manifest.json
   "version": "0.1.1"
   ```

2. Commit and tag:

   ```bash
   git add Cargo.toml manifest.json
   git commit -m "chore: release 0.1.1"
   git tag v0.1.1
   git push origin main --tags
   ```

3. Publish to crates.io:

   ```bash
   cargo publish
   ```

4. GitHub Actions will handle the MCPB bundles automatically.

## Quick Reference

### Common Release Commands

```bash
# Stable releases
cargo release patch -x       # 0.2.0 → 0.2.1
cargo release minor -x       # 0.2.0 → 0.3.0
cargo release major -x       # 0.2.0 → 1.0.0

# Prerelease versions
cargo release alpha -x       # 0.2.0 → 0.2.1-alpha.1
cargo release beta -x        # 0.2.0 → 0.2.1-beta.1
cargo release rc -x          # 0.2.0 → 0.2.1-rc.1

# Remove prerelease suffix
cargo release release -x     # 0.2.1-alpha.6 → 0.2.1

# Dry run (see what would happen)
cargo release patch          # Preview changes
cargo release beta           # Preview prerelease
```

### Version Progression Examples

**Stable release cycle:**

```text
0.1.0 → 0.1.1 → 0.1.2 → 0.2.0 → 0.2.1 → 1.0.0
```

**Prerelease to stable:**

```text
0.2.0 → 0.3.0-beta.1 → 0.3.0-beta.2 → 0.3.0-rc.1 → 0.3.0
```

**Alpha development:**

```text
0.1.0-alpha.1 → 0.1.0-alpha.2 → 0.1.0-alpha.3 → 0.1.0
```

## Troubleshooting

### "Tag already exists"

If the tag was already created but publish failed:

```bash
cargo publish  # Manually publish to crates.io
```

### "Version already published"

If crates.io has the version but tag is missing:

```bash
git tag v0.1.X
git push origin --tags
```
