use anyhow::{Result, anyhow};
use serde_json::{json, Value};
use tracing::info;

use crate::cloudreve::CloudreveClient;

#[derive(Clone)]
pub struct ServerState {
    pub client: CloudreveClient,
    pub initialized: std::sync::Arc<tokio::sync::RwLock<bool>>,
}

pub struct CloudreveMcpServer {
    state: ServerState,
}

impl CloudreveMcpServer {
    pub fn new(client: CloudreveClient) -> Self {
        let state = ServerState {
            client: client.clone(),
            initialized: std::sync::Arc::new(tokio::sync::RwLock::new(false)),
        };
        Self { state }
    }

    pub async fn run(self) -> Result<()> {
        info!("Starting Cloudreve MCP server...");
        
        // For now, we'll implement a simple stdio-based server
        // In a real implementation, you would use the rmcp crate's serve method
        info!("MCP server would run here with stdio transport");
        
        // Keep the server running
        tokio::signal::ctrl_c().await?;
        info!("Server stopped");
        Ok(())
    }
}

// Compatibility functions for the web server
pub fn tools_definition() -> Vec<Value> {
    vec![
        json!({
            "name": "get_user_info",
            "description": "Get current user information from Cloudreve",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "required": []
            }
        }),
        json!({
            "name": "list_files",
            "description": "List files and directories in a given path",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Directory path to list (default: root)",
                        "default": "/"
                    }
                },
                "required": []
            }
        }),
        json!({
            "name": "create_directory",
            "description": "Create a new directory",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Parent directory path"
                    },
                    "name": {
                        "type": "string",
                        "description": "Name of the new directory"
                    }
                },
                "required": ["path", "name"]
            }
        }),
        json!({
            "name": "delete_file",
            "description": "Delete a file or directory",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "Path to the file or directory to delete"
                    }
                },
                "required": ["path"]
            }
        }),
        json!({
            "name": "rename_file",
            "description": "Rename a file or directory",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "old_path": {
                        "type": "string",
                        "description": "Current path of the file/directory"
                    },
                    "new_name": {
                        "type": "string",
                        "description": "New name for the file/directory"
                    }
                },
                "required": ["old_path", "new_name"]
            }
        }),
        json!({
            "name": "move_file",
            "description": "Move a file or directory to a different location",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "src_path": {
                        "type": "string",
                        "description": "Source path of the file/directory"
                    },
                    "dst_path": {
                        "type": "string",
                        "description": "Destination path"
                    }
                },
                "required": ["src_path", "dst_path"]
            }
        }),
        json!({
            "name": "copy_file",
            "description": "Copy a file or directory to a different location",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "src_path": {
                        "type": "string",
                        "description": "Source path of the file/directory"
                    },
                    "dst_path": {
                        "type": "string",
                        "description": "Destination path"
                    }
                },
                "required": ["src_path", "dst_path"]
            }
        }),
        json!({
            "name": "authenticate",
            "description": "Authenticate with Cloudreve using username and password",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "username": {
                        "type": "string",
                        "description": "Username for authentication"
                    },
                    "password": {
                        "type": "string",
                        "description": "Password for authentication"
                    }
                },
                "required": ["username", "password"]
            }
        }),
        json!({
            "name": "get_site_info",
            "description": "Get Cloudreve site information and configuration",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "required": []
            }
        }),
    ]
}

pub async fn handle_tools_call(
    state: &ServerState,
    params: Value,
) -> Result<Value> {
    let name = params.get("name")
        .and_then(|v| v.as_str())
        .ok_or_else(|| anyhow!("Tool name required"))?;
    
    let arguments = params.get("arguments").cloned();

    let result = match name {
        "get_user_info" => {
            let user_info = state.client.get_user_info().await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("User: {} ({})", user_info.user_name, user_info.email)
                }],
                "isError": false
            })
        }
        "list_files" => {
            let path = arguments
                .as_ref()
                .and_then(|v| v.get("path"))
                .and_then(|p| p.as_str())
                .unwrap_or("/");
            
            let files = state.client.list_files(path).await?;
            let file_list: Vec<String> = files.iter()
                .map(|f| format!("{} ({})", f.name, f.file_type))
                .collect();
            
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("Files in {}: {}", path, file_list.join(", "))
                }],
                "isError": false
            })
        }
        "create_directory" => {
            let args = arguments.ok_or_else(|| anyhow!("Arguments required"))?;
            let path = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Path required"))?;
            let name = args.get("name").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Name required"))?;
            
            let dir_info = state.client.create_directory(path, name).await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("Directory created: {} at {}", dir_info.name, dir_info.path)
                }],
                "isError": false
            })
        }
        "delete_file" => {
            let args = arguments.ok_or_else(|| anyhow!("Arguments required"))?;
            let path = args.get("path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Path required"))?;
            
            state.client.delete_file(path).await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("File deleted: {}", path)
                }],
                "isError": false
            })
        }
        "get_site_info" => {
            let site_info = state.client.get_site_info().await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": serde_json::to_string_pretty(&site_info)?
                }],
                "isError": false
            })
        }
        "rename_file" => {
            let args = arguments.ok_or_else(|| anyhow!("Arguments required"))?;
            let old_path = args.get("old_path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Old path required"))?;
            let new_name = args.get("new_name").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("New name required"))?;
            
            let file_info = state.client.rename_file(old_path, new_name).await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("File renamed: {} to {}", file_info.name, new_name)
                }],
                "isError": false
            })
        }
        "move_file" => {
            let args = arguments.ok_or_else(|| anyhow!("Arguments required"))?;
            let src_path = args.get("src_path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Source path required"))?;
            let dst_path = args.get("dst_path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Destination path required"))?;
            
            state.client.move_file(src_path, dst_path).await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("File moved: {} to {}", src_path, dst_path)
                }],
                "isError": false
            })
        }
        "copy_file" => {
            let args = arguments.ok_or_else(|| anyhow!("Arguments required"))?;
            let src_path = args.get("src_path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Source path required"))?;
            let dst_path = args.get("dst_path").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Destination path required"))?;
            
            state.client.copy_file(src_path, dst_path).await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("File copied: {} to {}", src_path, dst_path)
                }],
                "isError": false
            })
        }
        "authenticate" => {
            let args = arguments.ok_or_else(|| anyhow!("Arguments required"))?;
            let username = args.get("username").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Username required"))?;
            let password = args.get("password").and_then(|v| v.as_str()).ok_or_else(|| anyhow!("Password required"))?;
            
            let token = state.client.authenticate(username, password).await?;
            json!({
                "content": [{
                    "type": "text",
                    "text": format!("Authentication successful. Token: {}", token.chars().take(20).collect::<String>() + "...")
                }],
                "isError": false
            })
        }
        _ => return Err(anyhow!("Unknown tool: {}", name)),
    };

    Ok(result)
}