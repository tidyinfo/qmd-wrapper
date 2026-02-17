use clap::{Parser, Subcommand, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "qmd")]
#[command(about = "QMD CLI Wrapper - Remote MCP Client")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Use custom index name (default: index)
    #[arg(long, global = true)]
    pub index: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Collection management commands
    #[command(subcommand)]
    Collection(CollectionCommands),

    /// Context management commands
    #[command(subcommand)]
    Context(ContextCommands),

    /// List collections or files in a collection
    Ls {
        /// Optional collection[/path] to list
        path: Option<String>,
    },

    /// Get document (optionally from line, max N lines)
    Get {
        /// File path with optional :line suffix
        file: String,
        /// Number of lines to return
        #[arg(short = 'l', long)]
        lines: Option<usize>,
        /// Start from this line number
        #[arg(long)]
        from: Option<usize>,
    },

    /// Get multiple docs by glob or comma-separated list
    MultiGet {
        /// Glob pattern or comma-separated file list
        pattern: String,
        /// Maximum lines per file
        #[arg(short = 'l', long)]
        lines: Option<usize>,
        /// Skip files larger than N bytes (default: 10240)
        #[arg(long, default_value = "10240")]
        max_bytes: usize,
    },

    /// Show index status and collections
    Status,

    /// Re-index all collections
    Update {
        /// Git pull first
        #[arg(long)]
        pull: bool,
    },

    /// Create vector embeddings
    Embed {
        /// Force rebuild
        #[arg(short = 'f', long)]
        force: bool,
    },

    /// Remove cache and orphaned data, vacuum DB
    Cleanup,

    /// Search with query expansion + reranking (recommended)
    Query {
        /// Search query
        query: String,
        /// Number of results (default: 5, or 20 for --files)
        #[arg(short = 'n', long)]
        num: Option<usize>,
        /// Return all matches
        #[arg(long)]
        all: bool,
        /// Minimum similarity score
        #[arg(long)]
        min_score: Option<f64>,
        /// Output full document instead of snippet
        #[arg(long)]
        full: bool,
        /// Add line numbers to output
        #[arg(long)]
        line_numbers: bool,
        /// Output docid,score,filepath,context (default: 20 results)
        #[arg(long)]
        files: bool,
        /// JSON output with snippets (default: 20 results)
        #[arg(long)]
        json: bool,
        /// CSV output with snippets
        #[arg(long)]
        csv: bool,
        /// Markdown output
        #[arg(long)]
        md: bool,
        /// XML output
        #[arg(long)]
        xml: bool,
        /// Filter results to a specific collection
        #[arg(short = 'c', long)]
        collection: Option<String>,
    },

    /// Full-text keyword search (BM25, no LLM)
    Search {
        /// Search query
        query: String,
        /// Number of results (default: 5, or 20 for --files)
        #[arg(short = 'n', long)]
        num: Option<usize>,
        /// Return all matches
        #[arg(long)]
        all: bool,
        /// Minimum similarity score
        #[arg(long)]
        min_score: Option<f64>,
        /// Output full document instead of snippet
        #[arg(long)]
        full: bool,
        /// Add line numbers to output
        #[arg(long)]
        line_numbers: bool,
        /// Output docid,score,filepath,context (default: 20 results)
        #[arg(long)]
        files: bool,
        /// JSON output with snippets (default: 20 results)
        #[arg(long)]
        json: bool,
        /// CSV output with snippets
        #[arg(long)]
        csv: bool,
        /// Markdown output
        #[arg(long)]
        md: bool,
        /// XML output
        #[arg(long)]
        xml: bool,
        /// Filter results to a specific collection
        #[arg(short = 'c', long)]
        collection: Option<String>,
    },

    /// Vector similarity search (no reranking)
    Vsearch {
        /// Search query
        query: String,
        /// Number of results (default: 5, or 20 for --files)
        #[arg(short = 'n', long)]
        num: Option<usize>,
        /// Return all matches
        #[arg(long)]
        all: bool,
        /// Minimum similarity score
        #[arg(long)]
        min_score: Option<f64>,
        /// Output full document instead of snippet
        #[arg(long)]
        full: bool,
        /// Add line numbers to output
        #[arg(long)]
        line_numbers: bool,
        /// Output docid,score,filepath,context (default: 20 results)
        #[arg(long)]
        files: bool,
        /// JSON output with snippets (default: 20 results)
        #[arg(long)]
        json: bool,
        /// CSV output with snippets
        #[arg(long)]
        csv: bool,
        /// Markdown output
        #[arg(long)]
        md: bool,
        /// XML output
        #[arg(long)]
        xml: bool,
        /// Filter results to a specific collection
        #[arg(short = 'c', long)]
        collection: Option<String>,
    },

    /// MCP server commands
    Mcp {
        /// Use HTTP transport
        #[arg(long)]
        http: bool,
        /// Run as background daemon
        #[arg(long)]
        daemon: bool,
        /// Port for HTTP transport (default: 8181)
        #[arg(long, default_value = "8181")]
        port: u16,
    },

    /// Connect to a remote MCP server
    #[command(disable_version_flag = false)]
    Connect {
        /// Remote server hostname
        #[arg(long)]
        hostname: Option<String>,
        /// Remote server port
        #[arg(long)]
        port: Option<u16>,
    },
}

#[derive(Subcommand, Debug)]
pub enum CollectionCommands {
    /// Create/index collection
    Add {
        /// Path to collection
        path: Option<String>,
        /// Collection name
        #[arg(long)]
        name: String,
        /// File pattern mask
        #[arg(long)]
        mask: String,
    },
    /// List all collections with details
    List,
    /// Remove a collection by name
    Remove {
        /// Collection name
        name: String,
    },
    /// Rename a collection
    Rename {
        /// Old name
        old: String,
        /// New name
        new: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ContextCommands {
    /// Add context for path
    Add {
        /// Path (defaults to current dir)
        path: Option<String>,
        /// Context text
        text: String,
    },
    /// List all contexts
    List,
    /// Remove context
    Rm {
        /// Path to remove
        path: String,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum OutputFormat {
    Json,
    Csv,
    Md,
    Xml,
    Files,
}
