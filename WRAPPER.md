# QMD Wrapper - Technical Documentation

## Project Overview

QMD Wrapper is a Rust-based command-line client that provides remote access to the QMD (Query Markup Documents) MCP server. It allows users to interact with a QMD server running on a different machine or in a containerized environment, without needing to install the full QMD Node.js application locally.

### Project Goals

1. **Remote Access**: Enable CLI access to QMD search functionality over HTTP
2. **Static Binary**: Produce a single, statically-linked binary with no external dependencies
3. **Session Persistence**: Maintain MCP session state across CLI invocations
4. **Full CLI Parity**: Support all major QMD commands via the MCP protocol

## Architecture

### High-Level Design

```
┌─────────────────┐     HTTP POST      ┌─────────────────────┐
│   qmd wrapper   │ ─────────────────> │  QMD MCP Server     │
│   (Rust CLI)    │    JSON-RPC        │  (Node.js + Bun)    │
│                 │ <───────────────── │  http://host:port   │
│  - CLI parsing  │    MCP Response    │                     │
│  - Session mgmt │                    │  - Tool registry    │
│  - Config mgmt  │                    │  - Search engine    │
│                 │                    │  - Vector DB        │
└─────────────────┘                    └─────────────────────┘
```

### Key Components

#### 1. CLI Parser (`src/cli.rs`)
- Built with `clap` derive macros
- Mirrors the original `qmd` CLI interface
- Supports all commands: `collection`, `context`, `ls`, `get`, `multi-get`, `status`, `update`, `embed`, `cleanup`, `query`, `search`, `vsearch`, `connect`, `mcp`

#### 2. Configuration Manager (`src/config.rs`)
- TOML-based configuration
- Session ID persistence for cross-invocation state
- Config file locations (priority order):
  1. `./qmd.toml` (binary directory)
  2. `./config.toml` (binary directory)
  3. `/etc/qmd/config.toml`
  4. `~/.config/qmd/config.toml`
  5. `~/.qmd.toml`

#### 3. MCP Client (`src/mcp_client.rs`)
- HTTP client with proper MCP headers
- Session initialization and management
- JSON-RPC 2.0 protocol implementation
- Tool call abstraction

#### 4. Main Entry Point (`src/main.rs`)
- Command routing
- Session initialization flow
- Error handling

## MCP Protocol Implementation

### Session Lifecycle

The MCP (Model Context Protocol) HTTP transport requires session management:

1. **Initialization**: First call must be `initialize` method
2. **Session ID**: Server returns `Mcp-Session-Id` header
3. **Subsequent Calls**: Include session ID in `Mcp-Session-Id` header
4. **Persistence**: Session ID saved to config file for reuse

### Request Format

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "search",
    "arguments": {
      "query": "search term",
      "limit": 10
    }
  }
}
```

### Required Headers

```
Content-Type: application/json
Accept: application/json, text/event-stream
Mcp-Session-Id: <uuid-from-initialize>
```

### Initialize Request

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": {
    "protocolVersion": "2024-11-05",
    "capabilities": {},
    "clientInfo": {
      "name": "qmd-wrapper",
      "version": "0.1.0"
    }
  }
}
```

## Building

### Prerequisites

- Rust 1.92 or later (tested with 1.93.1)
- musl-tools for static linking (Linux)

### Build Commands

```bash
# Install Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable

# Add musl target
rustup target add x86_64-unknown-linux-musl

# Install musl tools (Debian/Ubuntu)
sudo apt-get install musl-tools musl-dev

# Build static binary
cd qmd-wrapper
cargo build --release --target x86_64-unknown-linux-musl
```

### Output

- Binary: `target/x86_64-unknown-linux-musl/release/qmd`
- Size: ~3.5 MB (stripped, LTO optimized)
- Type: ELF 64-bit statically linked

### Cargo Configuration

```toml
[profile.release]
lto = true           # Link-time optimization
codegen-units = 1    # Single codegen unit for better optimization
panic = "abort"      # Smaller binary, no unwind
strip = true         # Remove debug symbols
```

## Usage

### Initial Setup

```bash
# Configure remote server connection
qmd connect --hostname <host> --port <port>

# Example
qmd connect --hostname 192.168.1.100 --port 8181
```

### Interactive Configuration

```bash
qmd connect
# Prompts for hostname and port with defaults
```

### Available Commands

```bash
# Search commands
qmd search "query" [--json|--csv|--md|--xml|--files] [-n NUM] [--full]
qmd query "query" [options]     # Not supported by all servers
qmd vsearch "query" [options]   # Not supported by all servers

# Document retrieval
qmd get <file>[:line] [-l N] [--from N]
qmd multi-get <pattern> [-l N] [--max-bytes N]

# Index management
qmd status
qmd update [--pull]
qmd embed [-f]
qmd cleanup

# Collection management (server-dependent)
qmd collection list
qmd collection add <path> --name <name> --mask <pattern>
qmd collection remove <name>
qmd collection rename <old> <new>

# Context management (server-dependent)
qmd context list
qmd context add <path> "text"
qmd context rm <path>

# Listing
qmd ls [collection[/path]]
```

### Search Options

| Option | Description | Default |
|--------|-------------|---------|
| `-n, --num <NUM>` | Number of results | 5 |
| `--all` | Return all matches | false |
| `--min-score <SCORE>` | Minimum similarity score | 0 |
| `--full` | Full document output | false |
| `--line-numbers` | Add line numbers | false |
| `--files` | File list output | false |
| `--json` | JSON output | false |
| `--csv` | CSV output | false |
| `--md` | Markdown output | false |
| `--xml` | XML output | false |
| `-c, --collection <NAME>` | Filter by collection | - |
| `--index <NAME>` | Custom index name | index |

## Configuration File Format

```toml
[server]
host = "localhost"
port = 8181

# Session ID is automatically added after first connection
session_id = "2ea4ff4d-f02e-430a-8c34-0999ea2b90e9"
```

## Error Handling

### Common Errors

| Error | Cause | Solution |
|-------|-------|----------|
| `Failed to connect to MCP server` | Server not running or wrong address | Check server status and config |
| `Server already initialized` | Session ID mismatch | Delete session_id from config |
| `Tool not found` | Server doesn't support the tool | Check server capabilities |
| `Mcp-Session-Id header is required` | Session not initialized | Run any command to trigger init |

### Exit Codes

- `0`: Success
- `1`: General error (connection, server error, etc.)

## Testing

### Manual Testing

```bash
# Start QMD MCP server
cd /path/to/qmd
bun src/qmd.ts mcp --http --port 8282

# In another terminal, test wrapper
./qmd connect --hostname localhost --port 8282
./qmd search "test query" --json
./qmd status
```

### Verification Checklist

- [ ] `connect` creates config file
- [ ] `connect` verifies server health
- [ ] First command initializes session
- [ ] Session ID persisted in config
- [ ] Subsequent commands reuse session
- [ ] Multiple invocations work correctly
- [ ] Search returns proper results
- [ ] Error messages are informative

## Dependencies

### Rust Crates

| Crate | Version | Purpose |
|-------|---------|---------|
| clap | 4.5 | CLI argument parsing |
| reqwest | 0.12 | HTTP client |
| tokio | 1 | Async runtime |
| serde | 1.0 | Serialization |
| serde_json | 1.0 | JSON handling |
| toml | 0.8 | Config file parsing |
| anyhow | 1.0 | Error handling |
| dirs | 6.0 | Directory discovery |
| dialoguer | 0.11 | Interactive prompts |

### TLS Backend

Uses `rustls` for TLS support (via `reqwest` with `rustls-tls` feature), avoiding OpenSSL dependencies for easier cross-compilation.

## Limitations

1. **Server Compatibility**: Only works with QMD MCP HTTP servers (stdio transport not supported)
2. **Tool Availability**: Some tools may not be available on all servers (e.g., `collection_*`, `context_*`)
3. **Session Expiry**: If server restarts, client must re-initialize (automatic on first command)
4. **No Daemon Mode**: `qmd mcp --daemon` not supported (wrapper is client-only)

## Future Improvements

1. **Session Refresh**: Automatic session renewal on expiry
2. **Connection Pooling**: Reuse TCP connections for better performance
3. **Caching**: Local caching of search results
4. **Batch Operations**: Support for batch tool calls
5. **WebSocket Support**: Alternative transport for real-time updates

## Troubleshooting

### Server Not Responding

```bash
# Check server health
curl http://host:port/health

# Expected: {"status":"ok","uptime":N}
```

### Session Issues

```bash
# Reset session by editing config
# Remove the session_id line from qmd.toml
```

### Build Errors

```bash
# Clean and rebuild
cargo clean
cargo build --release --target x86_64-unknown-linux-musl

# Check Rust version
rustc --version  # Should be >= 1.92
```

## Development

### Project Structure

```
qmd-wrapper/
├── Cargo.toml          # Rust dependencies
├── qmd.toml            # Sample config
├── README.md           # User documentation
├── WRAPPER.md          # This file (technical docs)
├── src/
│   ├── main.rs         # Entry point
│   ├── cli.rs          # CLI definitions
│   ├── config.rs       # Config management
│   └── mcp_client.rs   # MCP client
└── dist/               # Built binaries
```

### Code Style

- Follow Rust idioms and conventions
- Use `anyhow` for error handling
- Async/await with tokio
- Minimal comments (self-documenting code)

### Release Process

1. Update version in `Cargo.toml`
2. Build release binary
3. Test with target server
4. Update documentation
5. Tag release in git

## License

Same as the parent QMD project (see LICENSE file).

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make changes with tests
4. Submit a pull request

## Contact

For issues related to the wrapper, file an issue in the qmd-wrapper repository.
For QMD server issues, refer to the main QMD project.
