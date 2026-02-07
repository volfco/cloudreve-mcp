# Cloudreve MCP Server

A Model Context Protocol (MCP) server implementation for Cloudreve, a self-hosted file management and sharing system. This server provides tools to interact with Cloudreve's API through the MCP protocol.

## Features

- **File Management**: List, create, delete, rename, move, and copy files and directories
- **User Information**: Retrieve current user details and site information
- **Authentication**: Support for token-based and username/password authentication
- **Dual Mode**: Can run as both an MCP stdio server and a web server
- **RESTful API**: Full REST API for integration with other services

## Installation

### Prerequisites

- Rust 1.70+ 
- A running Cloudreve instance

### Build from Source

```bash
# Clone the repository
git clone <repository-url>
cd cloudreve-mcp

# Build the project
cargo build --release
```

## Configuration

The server can be configured using environment variables:

- `CLOUDREVE_API_BASE` or `CLOUDREVE_BASE_URL`: Cloudreve API base URL (default: `http://localhost:5212`)
- `CLOUDREVE_ACCESS_TOKEN`: Optional access token for authentication
- `MODE`: Server mode - `mcp` for stdio mode, `web` for web server mode (default: `web`)
- `SERVER_ADDRESS`: Web server address (default: `127.0.0.1:8080`)

## Usage

### Web Server Mode

```bash
# Start the web server
cargo run

# Or with custom configuration
CLOUDREVE_API_BASE=http://your-cloudreve.com CLOUDREVE_ACCESS_TOKEN=your-token cargo run
```

The web server provides the following endpoints:

- `GET /api/v1/health` - Health check
- `POST /api/v1/initialize` - Initialize MCP session
- `GET /api/v1/tools/list` - List available tools
- `POST /api/v1/tools/call` - Execute a tool
- `GET /api/v1/ping` - Ping endpoint

### MCP Server Mode

```bash
# Start in MCP mode
MODE=mcp cargo run
```

This starts the server in stdio mode for use with MCP-compatible clients.

## Available Tools

### File Operations

- **`list_files`** - List files and directories in a given path
  - Parameters: `path` (optional, default: "/")
  
- **`create_directory`** - Create a new directory
  - Parameters: `path` (parent directory), `name` (directory name)
  
- **`delete_file`** - Delete a file or directory
  - Parameters: `path` (file/directory path)
  
- **`rename_file`** - Rename a file or directory
  - Parameters: `old_path`, `new_name`
  
- **`move_file`** - Move a file or directory
  - Parameters: `src_path`, `dst_path`
  
- **`copy_file`** - Copy a file or directory
  - Parameters: `src_path`, `dst_path`

### User Operations

- **`get_user_info`** - Get current user information
  - No parameters
  
- **`authenticate`** - Authenticate with username and password
  - Parameters: `username`, `password`

### Site Information

- **`get_site_info`** - Get Cloudreve site information and configuration
  - No parameters

## Example Usage

### Using the Web API

```bash
# List files in root directory
curl -X POST http://localhost:8080/api/v1/tools/call \
  -H "Content-Type: application/json" \
  -d '{"name": "list_files", "arguments": {"path": "/"}}'

# Create a new directory
curl -X POST http://localhost:8080/api/v1/tools/call \
  -H "Content-Type: application/json" \
  -d '{"name": "create_directory", "arguments": {"path": "/", "name": "new-folder"}}'

# Get user information
curl -X POST http://localhost:8080/api/v1/tools/call \
  -H "Content-Type: application/json" \
  -d '{"name": "get_user_info"}'
```

### Using with MCP Clients

When running in MCP mode, the server communicates via stdio and can be used with any MCP-compatible client. Configure your MCP client to use the server executable with the `MODE=mcp` environment variable.

## API Reference

### Cloudreve API Integration

The server integrates with Cloudreve's REST API v3. Key endpoints used:

- `GET /api/v3/user/me` - User information
- `GET /api/v3/directory/{path}` - List directory contents
- `POST /api/v3/directory` - Create directory
- `DELETE /api/v3/object{path}` - Delete file/directory
- `PUT /api/v3/object` - Rename/move/copy operations
- `POST /api/v3/session/token` - Authentication
- `GET /api/v3/site` - Site information

### Error Handling

The server implements comprehensive error handling:

- **Authentication Errors**: Returned when credentials are invalid or missing
- **API Errors**: Forwarded from Cloudreve API with detailed messages
- **Validation Errors**: For invalid parameters or missing required fields
- **Network Errors**: Connection issues with Cloudreve instance

All errors are returned in a standardized format with descriptive messages.

## Development

### Project Structure

```
src/
├── main.rs          # Entry point and server mode selection
├── config.rs        # Configuration management
├── cloudreve.rs     # Cloudreve API client implementation
├── mcp.rs           # MCP server implementation
└── web_server.rs    # Web server implementation
```

### Adding New Tools

1. Add the API method to `cloudreve.rs`
2. Add the tool definition to `tools_definition()` in `mcp.rs`
3. Implement the tool handler in `handle_tools_call()` in `mcp.rs`
4. Update the web server endpoints if needed

### Testing

```bash
# Run tests
cargo test

# Run with debug logging
RUST_LOG=debug cargo run

# Test specific functionality
cargo test test_user_info
```

## Security Considerations

- Store access tokens securely and never commit them to version control
- Use HTTPS for production Cloudreve instances
- Implement rate limiting for web server mode in production
- Validate all input parameters to prevent injection attacks
- Consider implementing request signing for additional security

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## Support

If you encounter any issues or have questions, please open an issue on the GitHub repository.