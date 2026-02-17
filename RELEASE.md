# GitHub Release Checklist

## Preparation

- [ ] Update version in `Cargo.toml`
- [ ] Update CHANGELOG.md (if exists)
- [ ] Test all major commands
- [ ] Verify README.md is complete
- [ ] Remove local config files

## Build & Test

```bash
# Clean build
cargo clean
cargo build --release --target x86_64-unknown-linux-musl

# Test binary
./target/x86_64-unknown-linux-musl/release/qmd --help
./target/x86_64-unknown-linux-musl/release/qmd connect --help
```

## Git Setup

```bash
# Initialize git (if not done)
git init
git add .

# Create initial commit
git commit -m "Initial release of qmd-wrapper"

# Add remote (replace with your repo)
git remote add origin https://github.com/YOUR_USERNAME/qmd-wrapper.git

# Push to GitHub
git push -u origin main
```

## Create Release

### Option 1: Using Git Tag (Recommended)

```bash
# Create and push tag
git tag v0.1.0
git push origin v0.1.0

# GitHub Actions will automatically create release
```

### Option 2: Manual Release

1. Go to GitHub repository
2. Click "Releases" → "Create a new release"
3. Tag version: `v0.1.0`
4. Upload binary: `target/x86_64-unknown-linux-musl/release/qmd`
5. Add release notes
6. Publish

## Post-Release

- [ ] Verify release page shows correct files
- [ ] Test download and installation
- [ ] Update any documentation links
- [ ] Announce release (if applicable)

## Repository Settings

Recommended settings:

1. **Description**: "Rust CLI wrapper for QMD MCP server - remote access with zero dependencies"
2. **Website**: (optional) Link to QMD project
3. **Topics**: `rust`, `cli`, `mcp`, `qmd`, `search`, `remote`
4. **License**: MIT License
5. **Default branch**: main

## Files to Include

```
qmd-wrapper/
├── .github/
│   └── workflows/
│       └── release.yml
├── src/
│   ├── cli.rs
│   ├── config.rs
│   ├── main.rs
│   └── mcp_client.rs
├── Cargo.toml
├── Cargo.lock
├── LICENSE
├── README.md
├── .gitignore
└── qmd.toml (sample config, no session_id)
```

## Files to Exclude

- [ ] `target/` directory
- [ ] `dist/` directory (optional)
- [ ] `SESSION.md` (development notes)
- [ ] `WRAPPER.md` (technical docs - optional)
- [ ] `README.local.md` (local backup)
- [ ] Any `qmd.toml` with session_id

## Sample qmd.toml for Repository

```toml
# Sample configuration file for qmd-wrapper
# Copy to your binary directory or ~/.config/qmd/

[server]
host = "localhost"
port = 8181

# session_id will be automatically added after first connection
```
