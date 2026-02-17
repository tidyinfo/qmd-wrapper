# qmd-wrapper

Rust CLI wrapper for QMD MCP server - remote access with zero dependencies.

## Quick Links

- [Main README](README.md) - User documentation
- [Release Guide](RELEASE.md) - How to publish to GitHub
- [Technical Docs](WRAPPER.md) - Architecture and API details
- [Session Notes](SESSION.md) - Development log (not for publishing)

## Files for GitHub Publishing

### Required Files

```
qmd-wrapper/
├── .github/
│   └── workflows/
│       └── release.yml       # Auto-build on tag push
├── src/
│   ├── cli.rs               # CLI definitions
│   ├── config.rs            # Configuration management
│   ├── main.rs              # Entry point
│   └── mcp_client.rs        # MCP HTTP client
├── Cargo.toml               # Dependencies
├── Cargo.lock               # Locked dependencies
├── LICENSE                  # MIT License
├── README.md                # Main documentation (bilingual)
├── .gitignore               # Git ignore rules
└── qmd.toml                 # Sample config (no session_id)
```

### Optional Files (Documentation)

- `WRAPPER.md` - Technical documentation (can be included)
- `RELEASE.md` - Release checklist (can be included)

### Files NOT to Publish

- `SESSION.md` - Development session notes
- `README.local.md` - Local backup
- `target/` - Build artifacts
- `dist/` - Local binaries
- Any `qmd.toml` with `session_id`

## Publish Steps

### 1. Clean Repository

```bash
cd /home/tias/tmp/qmd/qmd-wrapper

# Remove build artifacts
cargo clean
rm -rf target/

# Remove local configs
rm -f qmd.toml  # Keep sample, remove personal
```

### 2. Initialize Git

```bash
# Initialize if needed
git init

# Add all files
git add .

# Initial commit
git commit -m "Initial release: qmd-wrapper v0.1.0"
```

### 3. Add GitHub Remote

```bash
# Replace YOUR_USERNAME with your GitHub username
git remote add origin https://github.com/YOUR_USERNAME/qmd-wrapper.git

# Verify
git remote -v
```

### 4. Push to GitHub

```bash
# Rename branch to main
git branch -M main

# Push
git push -u origin main
```

### 5. Create Release

```bash
# Tag version
git tag v0.1.0

# Push tag (triggers GitHub Actions)
git push origin v0.1.0
```

### 6. Verify Release

1. Go to: `https://github.com/YOUR_USERNAME/qmd-wrapper`
2. Click "Releases" tab
3. Verify release was created automatically
4. Download and test binary

## Repository Settings

Update these in GitHub repository settings:

- **Description**: `Rust CLI wrapper for QMD MCP server - remote access with zero dependencies`
- **Website**: `https://github.com/yourusername/qmd` (if exists)
- **Topics**: `rust`, `cli`, `mcp`, `qmd`, `search`, `remote`, `static-binary`

## Update README Placeholders

Before publishing, replace in `README.md`:

- `yourusername` → Your actual GitHub username
- Release badge URL → Your repository URL

## Testing After Publish

```bash
# Clone fresh copy
git clone https://github.com/YOUR_USERNAME/qmd-wrapper.git
cd qmd-wrapper

# Build
cargo build --release --target x86_64-unknown-linux-musl

# Test
./target/x86_64-unknown-linux-musl/release/qmd --help
```

## Future Releases

```bash
# Update version in Cargo.toml
# Edit: version = "0.2.0"

# Commit changes
git commit -am "Release v0.2.0"

# Tag and push
git tag v0.2.0
git push origin v0.2.0
```
