mod cli;
mod config;
mod mcp_client;

use anyhow::{Context, Result};
use clap::Parser;
use serde_json::json;

use cli::{Cli, Commands, CollectionCommands, ContextCommands};
use config::Config;
use mcp_client::McpClient;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Handle connect command first (before loading config)
    if let Commands::Connect { hostname, port } = cli.command {
        return handle_connect(hostname, port).await;
    }
    
    let config = Config::load()
        .context("Failed to load configuration")?;
    let config_path = Config::get_config_path()
        .context("Failed to get config path")?;
    let client = McpClient::new(config, config_path);
    
    // Initialize MCP session (get session ID from server)
    client.initialize().await
        .context("Failed to initialize MCP session")?;

    match cli.command {
        Commands::Collection(sub) => handle_collection(&client, sub).await?,
        Commands::Context(sub) => handle_context(&client, sub).await?,
        Commands::Ls { path } => {
            let result = client.ls(path.as_deref()).await?;
            println!("{}", result);
        }
        Commands::Get { file, lines, from } => {
            let result = client.get(&file, lines, from).await?;
            println!("{}", result);
        }
        Commands::MultiGet { pattern, lines, max_bytes } => {
            let result = client.multi_get(&pattern, lines, max_bytes).await?;
            println!("{}", result);
        }
        Commands::Status => {
            let result = client.status().await?;
            println!("{}", result);
        }
        Commands::Update { pull } => {
            let result = client.update(pull).await?;
            println!("{}", result);
        }
        Commands::Embed { force } => {
            let result = client.embed(force).await?;
            println!("{}", result);
        }
        Commands::Cleanup => {
            let result = client.cleanup().await?;
            println!("{}", result);
        }
        Commands::Query { query, num, all, min_score, full, line_numbers, files, json, csv, md, xml, collection } => {
            let opts = build_search_options(num, all, min_score, full, line_numbers, files, json, csv, md, xml, collection, &cli.index);
            let result = client.query(&query, &opts).await?;
            println!("{}", result);
        }
        Commands::Search { query, num, all, min_score, full, line_numbers, files, json, csv, md, xml, collection } => {
            let opts = build_search_options(num, all, min_score, full, line_numbers, files, json, csv, md, xml, collection, &cli.index);
            let result = client.search(&query, &opts).await?;
            println!("{}", result);
        }
        Commands::Vsearch { query, num, all, min_score, full, line_numbers, files, json, csv, md, xml, collection } => {
            let opts = build_search_options(num, all, min_score, full, line_numbers, files, json, csv, md, xml, collection, &cli.index);
            let result = client.vsearch(&query, &opts).await?;
            println!("{}", result);
        }
        Commands::Mcp { http, daemon, port } => {
            handle_mcp(http, daemon, port).await?;
        }
        Commands::Connect { .. } => {
            // Already handled above before config loading
        }
    }

    Ok(())
}

fn build_search_options(
    num: Option<usize>,
    all: bool,
    min_score: Option<f64>,
    full: bool,
    line_numbers: bool,
    files: bool,
    json: bool,
    csv: bool,
    md: bool,
    xml: bool,
    collection: Option<String>,
    index: &Option<String>,
) -> serde_json::Value {
    let mut opts = json!({});
    
    if let Some(n) = num {
        opts["num"] = json!(n);
    }
    if all {
        opts["all"] = json!(true);
    }
    if let Some(score) = min_score {
        opts["min_score"] = json!(score);
    }
    if full {
        opts["full"] = json!(true);
    }
    if line_numbers {
        opts["line_numbers"] = json!(true);
    }
    if files {
        opts["files"] = json!(true);
    }
    if json {
        opts["json"] = json!(true);
    }
    if csv {
        opts["csv"] = json!(true);
    }
    if md {
        opts["md"] = json!(true);
    }
    if xml {
        opts["xml"] = json!(true);
    }
    if let Some(ref c) = collection {
        opts["collection"] = json!(c);
    }
    if let Some(i) = index {
        opts["index"] = json!(i);
    }
    
    opts
}

async fn handle_collection(client: &McpClient, cmd: CollectionCommands) -> Result<()> {
    match cmd {
        CollectionCommands::Add { path, name, mask } => {
            let result = client.collection_add(path.as_deref(), &name, &mask).await?;
            println!("{}", result);
        }
        CollectionCommands::List => {
            let result = client.collection_list().await?;
            println!("{}", result);
        }
        CollectionCommands::Remove { name } => {
            let result = client.collection_remove(&name).await?;
            println!("{}", result);
        }
        CollectionCommands::Rename { old, new } => {
            let result = client.collection_rename(&old, &new).await?;
            println!("{}", result);
        }
    }
    Ok(())
}

async fn handle_context(client: &McpClient, cmd: ContextCommands) -> Result<()> {
    match cmd {
        ContextCommands::Add { path, text } => {
            let result = client.context_add(path.as_deref(), &text).await?;
            println!("{}", result);
        }
        ContextCommands::List => {
            let result = client.context_list().await?;
            println!("{}", result);
        }
        ContextCommands::Rm { path } => {
            let result = client.context_remove(&path).await?;
            println!("{}", result);
        }
    }
    Ok(())
}

async fn handle_mcp(http: bool, daemon: bool, _port: u16) -> Result<()> {
    // MCP commands are not supported in remote mode
    if http || daemon {
        anyhow::bail!(
            "MCP server cannot be started in remote mode.\n\
             This wrapper connects to a remote MCP server.\n\
             Please configure the server address in the config file."
        );
    }
    
    anyhow::bail!(
        "MCP stop command is not supported in remote mode.\n\
         Please stop the remote MCP server directly."
    );
}

async fn handle_connect(hostname: Option<String>, port: Option<u16>) -> Result<()> {
    use dialoguer::{Input, Confirm};
    
    let interactive = hostname.is_none() || port.is_none();
    
    let (host, port_val) = match (hostname, port) {
        // Both provided - use directly
        (Some(host), Some(port)) => (host, port),
        // Partial args - enter interactive mode
        _ => {
            println!("QMD Remote Server Configuration");
            println!("================================\n");
            
            // Hostname input
            let host: String = Input::new()
                .with_prompt("Remote server hostname")
                .default("localhost".to_string())
                .interact_text()?;
            
            // Port input
            let port: u16 = Input::new()
                .with_prompt("Remote server port")
                .default(8181u16)
                .interact_text()?;
            
            (host, port)
        }
    };
    
    let server_url = format!("http://{}:{}/health", host, port_val);
    
    // Verify connection by calling /health endpoint
    println!("\nVerifying connection to {}...", server_url);
    
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .build()?;
    
    match client.get(&server_url).send().await {
        Ok(response) => {
            if response.status().is_success() {
                let health: serde_json::Value = response.json().await?;
                println!("✓ Server is healthy");
                if let Some(status) = health.get("status").and_then(|s| s.as_str()) {
                    println!("  Status: {}", status);
                }
                if let Some(uptime) = health.get("uptime").and_then(|u| u.as_u64()) {
                    println!("  Uptime: {}s", uptime);
                }
            } else {
                println!("✗ Server returned status: {}", response.status());
                println!("  Continuing anyway...");
            }
        }
        Err(e) => {
            println!("✗ Failed to connect: {}", e);
            println!("  Server may be offline or unreachable.");
            
            if interactive {
                let continue_anyway = Confirm::new()
                    .with_prompt("Continue anyway?")
                    .default(false)
                    .interact()?;
                
                if !continue_anyway {
                    println!("Configuration cancelled.");
                    return Ok(());
                }
            } else {
                // Non-interactive mode: fail if server is unreachable
                anyhow::bail!("Cannot connect to server at {}", server_url);
            }
        }
    }
    
    // Confirm before saving (only in interactive mode)
    if interactive {
        let confirmed = Confirm::new()
            .with_prompt(&format!("Save config to connect to http://{}:{}?", host, port_val))
            .default(true)
            .interact()?;
        
        if !confirmed {
            println!("Configuration cancelled.");
            return Ok(());
        }
    }
    
    // Create and save config
    let config = Config::new(host.clone(), port_val);
    let config_path = Config::get_config_path()?;
    
    config.save(&config_path)?;
    
    println!("\nConfiguration saved to: {}", config_path.display());
    println!("Server: http://{}:{}", host, port_val);
    println!("\nYou can now use qmd commands to interact with the remote server.");
    
    Ok(())
}
