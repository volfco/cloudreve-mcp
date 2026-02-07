mod cloudreve;
mod config;
mod mcp;
mod web_server;

use crate::cloudreve::CloudreveClient;
use crate::config::Config;
use crate::mcp::CloudreveMcpServer;
use crate::web_server::{WebServerState, configure_routes};
use actix_cors::Cors;
use actix_web::{web, App, HttpServer};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .with_writer(std::io::stderr)
        .init();

    let config = Config::from_env()?;
    let client = CloudreveClient::new(config.api_base, config.access_token)?;

    // Check if we should run in MCP mode or web server mode
    let mode = std::env::var("MODE").unwrap_or_else(|_| "web".to_string());

    match mode.as_str() {
        "mcp" => {
            tracing::info!("Starting Cloudreve MCP server in stdio mode");
            let mcp_server = CloudreveMcpServer::new(client);
            mcp_server.run().await?;
        }
        "web" | _ => {
            let state = WebServerState::new(client);
            let server_address = std::env::var("SERVER_ADDRESS")
                .unwrap_or_else(|_| "127.0.0.1:8080".to_string());

            tracing::info!("Starting cloudreve-mcp web server on {}", server_address);

            HttpServer::new(move || {
                App::new()
                    .app_data(web::Data::new(state.clone()))
                    .wrap(
                        Cors::default()
                            .allow_any_origin()
                            .allow_any_method()
                            .allow_any_header()
                    )
                    .configure(configure_routes)
            })
            .bind(&server_address)?
            .run()
            .await?;
        }
    }

    Ok(())
}