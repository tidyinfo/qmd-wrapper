use anyhow::{Context, Result};
use reqwest::{Client, header};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::config::Config;

/// MCP HTTP client that connects to a remote qmd MCP server.
/// 
/// The MCP HTTP transport requires session management:
/// 1. Call initialize() first to get a session ID
/// 2. Include the session ID in all subsequent requests
/// 
/// The session ID is persisted in the config file for reuse across CLI invocations.
pub struct McpClient {
    client: Client,
    mcp_url: String,
    session_id: Arc<RwLock<Option<String>>>,
    config: Arc<RwLock<Config>>,
    config_path: Arc<std::path::PathBuf>,
}

impl McpClient {
    pub fn new(config: Config, config_path: std::path::PathBuf) -> Self {
        // Create client with proper headers for MCP Streamable HTTP
        // Must accept both application/json and text/event-stream
        let client = Client::builder()
            .default_headers({
                let mut headers = header::HeaderMap::new();
                headers.insert(
                    header::ACCEPT,
                    header::HeaderValue::from_static("application/json, text/event-stream"),
                );
                headers
            })
            .build()
            .expect("Failed to create HTTP client");
        
        let session_id = config.get_session_id().map(|s| s.to_string());
        
        Self {
            client,
            mcp_url: format!("{}/mcp", config.server_url()),
            session_id: Arc::new(RwLock::new(session_id)),
            config: Arc::new(RwLock::new(config)),
            config_path: Arc::new(config_path),
        }
    }

    /// Initialize the MCP session by calling the initialize method.
    /// This must be called once per server lifetime.
    /// The session ID is extracted from the response headers and persisted.
    pub async fn initialize(&self) -> Result<()> {
        // Check if we already have a session ID
        {
            let sid = self.session_id.read().await;
            if sid.is_some() {
                return Ok(()); // Already initialized
            }
        }

        let body = json!({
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
        });

        let response = self.client
            .post(&self.mcp_url)
            .json(&body)
            .send()
            .await
            .with_context(|| format!("Failed to connect to MCP server at {}", self.mcp_url))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("MCP server error ({}): {}", status, error_text);
        }

        // Extract session ID from response headers
        if let Some(session_id) = response.headers().get("mcp-session-id") {
            let session_id = session_id.to_str()
                .context("Invalid session ID in response header")?
                .to_string();
            
            // Store in memory
            {
                let mut sid = self.session_id.write().await;
                *sid = Some(session_id.clone());
            }
            
            // Persist to config file
            {
                let mut config = self.config.write().await;
                config.set_session_id(session_id);
                
                // Save config to file
                let content = toml::to_string_pretty(&*config)
                    .context("Failed to serialize config")?;
                std::fs::write(&*self.config_path, content)
                    .with_context(|| format!("Failed to save config to {}", self.config_path.display()))?;
            }
        }

        Ok(())
    }

    /// Get the current session ID (if initialized)
    async fn get_session_id(&self) -> Option<String> {
        self.session_id.read().await.clone()
    }

    /// Call a tool on the remote MCP server using JSON-RPC over HTTP POST
    async fn call_tool(&self, tool: &str, params: Value) -> Result<String> {
        let body = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "tools/call",
            "params": {
                "name": tool,
                "arguments": params
            }
        });

        let mut request = self.client.post(&self.mcp_url).json(&body);
        
        // Add session ID header if we have one
        if let Some(ref sid) = self.get_session_id().await {
            request = request.header("Mcp-Session-Id", sid);
        }

        let response = request
            .send()
            .await
            .with_context(|| format!("Failed to call tool {} on MCP server", tool))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("MCP server error ({}): {}", status, error_text);
        }

        let result: Value = response.json().await.context("Failed to parse response")?;

        // Extract content from MCP JSON-RPC response
        // Response format: { "jsonrpc": "2.0", "id": 1, "result": { "content": [...] } }
        if let Some(result_obj) = result.get("result") {
            if let Some(content) = result_obj.get("content").and_then(|c| c.as_array()) {
                if let Some(first) = content.first() {
                    if let Some(text) = first.get("text").and_then(|t| t.as_str()) {
                        return Ok(text.to_string());
                    }
                }
            }
            // Return raw result if no text content
            return Ok(serde_json::to_string_pretty(result_obj)?);
        }

        // Return full response if no result field
        Ok(serde_json::to_string_pretty(&result)?)
    }

    pub async fn collection_add(&self, path: Option<&str>, name: &str, mask: &str) -> Result<String> {
        let mut params = json!({
            "name": name,
            "mask": mask,
        });
        if let Some(p) = path {
            params["path"] = json!(p);
        }
        self.call_tool("collection_add", params).await
    }

    pub async fn collection_list(&self) -> Result<String> {
        self.call_tool("collection_list", json!({})).await
    }

    pub async fn collection_remove(&self, name: &str) -> Result<String> {
        self.call_tool("collection_remove", json!({"name": name})).await
    }

    pub async fn collection_rename(&self, old: &str, new: &str) -> Result<String> {
        self.call_tool("collection_rename", json!({"old": old, "new": new})).await
    }

    pub async fn context_add(&self, path: Option<&str>, text: &str) -> Result<String> {
        let mut params = json!({"text": text});
        if let Some(p) = path {
            params["path"] = json!(p);
        }
        self.call_tool("context_add", params).await
    }

    pub async fn context_list(&self) -> Result<String> {
        self.call_tool("context_list", json!({})).await
    }

    pub async fn context_remove(&self, path: &str) -> Result<String> {
        self.call_tool("context_remove", json!({"path": path})).await
    }

    pub async fn ls(&self, path: Option<&str>) -> Result<String> {
        let mut params = json!({});
        if let Some(p) = path {
            params["path"] = json!(p);
        }
        self.call_tool("ls", params).await
    }

    pub async fn get(&self, file: &str, lines: Option<usize>, from: Option<usize>) -> Result<String> {
        let mut params = json!({"file": file});
        if let Some(l) = lines {
            params["lines"] = json!(l);
        }
        if let Some(f) = from {
            params["from"] = json!(f);
        }
        self.call_tool("get", params).await
    }

    pub async fn multi_get(&self, pattern: &str, lines: Option<usize>, max_bytes: usize) -> Result<String> {
        let mut params = json!({
            "pattern": pattern,
            "max_bytes": max_bytes,
        });
        if let Some(l) = lines {
            params["lines"] = json!(l);
        }
        self.call_tool("multi_get", params).await
    }

    pub async fn status(&self) -> Result<String> {
        self.call_tool("status", json!({})).await
    }

    pub async fn update(&self, pull: bool) -> Result<String> {
        self.call_tool("update", json!({"pull": pull})).await
    }

    pub async fn embed(&self, force: bool) -> Result<String> {
        self.call_tool("embed", json!({"force": force})).await
    }

    pub async fn cleanup(&self) -> Result<String> {
        self.call_tool("cleanup", json!({})).await
    }

    pub async fn query(&self, query: &str, opts: &Value) -> Result<String> {
        let mut params = json!({"query": query});
        params = merge_params(params, opts);
        self.call_tool("query", params).await
    }

    pub async fn search(&self, query: &str, opts: &Value) -> Result<String> {
        let mut params = json!({"query": query});
        params = merge_params(params, opts);
        self.call_tool("search", params).await
    }

    pub async fn vsearch(&self, query: &str, opts: &Value) -> Result<String> {
        let mut params = json!({"query": query});
        params = merge_params(params, opts);
        self.call_tool("vsearch", params).await
    }
}

fn merge_params(mut base: Value, opts: &Value) -> Value {
    if let (Some(base_obj), Some(opts_obj)) = (base.as_object_mut(), opts.as_object()) {
        for (k, v) in opts_obj {
            if !v.is_null() {
                base_obj.insert(k.clone(), v.clone());
            }
        }
    }
    base
}
