use actix_web::{web, HttpResponse, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::cloudreve::CloudreveClient;
use crate::mcp::{tools_definition, handle_tools_call};

#[derive(Clone)]
pub struct WebServerState {
    pub client: CloudreveClient,
    pub initialized: Arc<RwLock<bool>>,
}

impl WebServerState {
    pub fn new(client: CloudreveClient) -> Self {
        Self {
            client,
            initialized: Arc::new(RwLock::new(false)),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct InitializeRequest {
    pub protocol_version: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InitializeResponse {
    pub protocol_version: String,
    pub capabilities: Value,
    pub server_info: Value,
    pub instructions: String,
}

#[derive(Debug, Deserialize)]
pub struct ToolsListRequest {}

#[derive(Debug, Serialize)]
pub struct ToolsListResponse {
    pub tools: Vec<Value>,
}

#[derive(Debug, Deserialize)]
pub struct ToolsCallRequest {
    pub name: String,
    pub arguments: Option<Value>,
}

#[derive(Debug, Serialize)]
pub struct ToolsCallResponse {
    pub content: Vec<Value>,
    pub is_error: bool,
}

#[derive(Debug, Deserialize)]
pub struct PingRequest {}

#[derive(Debug, Serialize)]
pub struct PingResponse {
    pub message: String,
}

pub async fn health() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({"status": "healthy"})))
}

pub async fn initialize(
    data: web::Data<WebServerState>,
    req: web::Json<InitializeRequest>,
) -> Result<HttpResponse> {
    let requested = req.protocol_version.as_deref().unwrap_or("2024-11-05");
    let supported = ["2025-03-26", "2024-11-05"];
    
    if !supported.contains(&requested) {
        return Ok(HttpResponse::BadRequest().json(json!({
            "error": "Unsupported protocol version",
            "supported": supported,
            "requested": requested
        })));
    }

    {
        let mut guard = data.initialized.write().await;
        *guard = false;
    }

    let response = InitializeResponse {
        protocol_version: requested.to_string(),
        capabilities: json!({ "tools": {} }),
        server_info: json!({
            "name": "cloudreve-mcp",
            "version": env!("CARGO_PKG_VERSION")
        }),
        instructions: "Configure CLOUDREVE_API_BASE (or CLOUDREVE_BASE_URL) and optionally CLOUDREVE_ACCESS_TOKEN. Use tools/list to discover Cloudreve tools.".to_string(),
    };

    Ok(HttpResponse::Ok().json(response))
}

pub async fn tools_list(_data: web::Data<WebServerState>) -> Result<HttpResponse> {
    let tools = tools_definition();
    let response = ToolsListResponse { tools };
    Ok(HttpResponse::Ok().json(response))
}

pub async fn tools_call(
    data: web::Data<WebServerState>,
    req: web::Json<ToolsCallRequest>,
) -> Result<HttpResponse> {
    let params = json!({
        "name": req.name,
        "arguments": req.arguments
    });

    // Convert WebServerState to mcp::ServerState for compatibility
    let mcp_state = crate::mcp::ServerState {
        client: data.client.clone(),
        initialized: data.initialized.clone(),
    };

    match handle_tools_call(&mcp_state, params).await {
        Ok(result) => {
            // Extract the content and isError from the result
            let content: Vec<Value> = result.get("content")
                .and_then(|v: &Value| v.as_array())
                .cloned()
                .unwrap_or_default();
            let is_error: bool = result.get("isError")
                .and_then(|v: &Value| v.as_bool())
                .unwrap_or(false);

            let response = ToolsCallResponse {
                content,
                is_error,
            };
            
            if is_error {
                Ok(HttpResponse::BadRequest().json(response))
            } else {
                Ok(HttpResponse::Ok().json(response))
            }
        }
        Err(e) => {
            let response = ToolsCallResponse {
                content: vec![json!({"type": "text", "text": e.to_string()})],
                is_error: true,
            };
            Ok(HttpResponse::BadRequest().json(response))
        }
    }
}

pub async fn ping(_data: web::Data<WebServerState>) -> Result<HttpResponse> {
    let response = PingResponse {
        message: "pong".to_string(),
    };
    Ok(HttpResponse::Ok().json(response))
}

pub fn configure_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1")
            .route("/health", web::get().to(health))
            .route("/initialize", web::post().to(initialize))
            .route("/tools/list", web::get().to(tools_list))
            .route("/tools/call", web::post().to(tools_call))
            .route("/ping", web::get().to(ping))
    );
}