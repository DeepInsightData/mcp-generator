# MCP Generator

A code generator for Model Context Protocol (MCP) servers from YAML specifications.

## Features

- Generate MCP server code from simple YAML definitions
- Support for Rust (with rmcp and axum) - Python support coming soon
- Automatic schema validation with `schemars`
- CLI tool built with `clap`
- Template-based code generation

## Installation

```bash
cargo install --path .
```

Or run directly:

```bash
cargo build --release
./target/release/mcp-generator --help
```

## Usage

### Generate MCP Server

Generate a Rust MCP server from a YAML specification:

```bash
mcp-generator generate -i examples/weather-mcp.yaml -o ./generated/weather-server
```

Generate for a specific language:

```bash
mcp-generator generate -i examples/simple-mcp.yaml -o ./output -l rust
```

### Validate YAML Specification

Validate your MCP YAML file:

```bash
mcp-generator validate -i examples/weather-mcp.yaml
```

## YAML Specification Format

```yaml
name: my-mcp-server
version: 1.0.0
description: Description of your MCP server

tools:
  - name: tool_name
    description: What this tool does
    input_schema:
      type: object
      properties:
        param1:
          type: string
          description: Parameter description
        param2:
          type: number
          description: Another parameter
      required:
        - param1

resources:
  - uri: resource://path/{param}
    name: resource_name
    description: Resource description
    mime_type: application/json

prompts:
  - name: prompt_name
    description: Prompt description
    arguments:
      - name: arg1
        description: Argument description
        required: true
```

## YAML Schema Fields

### Root Fields

- `name` (required): Name of your MCP server
- `version` (required): Semantic version
- `description` (optional): Server description
- `tools` (optional): Array of tool definitions
- `resources` (optional): Array of resource definitions
- `prompts` (optional): Array of prompt definitions

### Tool Definition

- `name`: Tool identifier
- `description`: What the tool does
- `input_schema`: JSON Schema for tool inputs
  - `type`: Schema type (usually "object")
  - `properties`: Object properties with types and descriptions
  - `required`: Array of required property names

### Resource Definition

- `uri`: Resource URI template
- `name`: Resource identifier
- `description`: Resource description
- `mime_type`: MIME type of the resource

### Prompt Definition

- `name`: Prompt identifier
- `description`: Prompt description
- `arguments`: Array of prompt arguments
  - `name`: Argument name
  - `description`: Argument description
  - `required`: Whether argument is required

## Examples

Check the `examples/` directory for sample YAML specifications:

- [examples/simple-mcp.yaml](examples/simple-mcp.yaml) - Simple calculator server
- [examples/weather-mcp.yaml](examples/weather-mcp.yaml) - Weather information server

## Generated Code Structure

```
output/
├── Cargo.toml          # Rust project manifest
├── README.md           # Generated documentation
└── src/
    └── main.rs         # MCP server implementation
```

The generated code includes:

- Type-safe input structures with `serde` and `schemars`
- Async tool implementations with `tokio`
- Skeleton code ready to implement your business logic

## Development

### Build

```bash
cargo build
```

### Run Tests

```bash
cargo test
```

### Try an Example

```bash
# Generate from example
cargo run -- generate -i examples/simple-mcp.yaml -o ./test-output

# Check the generated code
cd test-output
cargo build
```

## Roadmap

- [x] Rust code generation with schemars support
- [x] YAML parsing and validation
- [x] CLI with clap
- [ ] Integration with rmcp and axum
- [ ] Python code generation
- [ ] Code generation for other languages
- [ ] Enhanced template customization
- [ ] MCP protocol validation

## Contributing

Contributions are welcome! Please feel free to submit issues or pull requests.

## License

MIT

## Multi-Module Architecture

The generator now supports multi-module architecture similar to kms-mcp-plugin, where you can organize your MCP server into separate modules like `documents`, `graph`, `search`, etc.

### Multi-Module YAML Format

```yaml
name: knowledge-system
version: 1.0.0
description: A multi-module knowledge management system

modules:
  - name: documents
    description: Document management module
    tools:
      - name: search_documents
        description: Search documents by query
        input_schema:
          type: object
          properties:
            query:
              type: string
              description: Search query
          required:
            - query
    prompts:
      - name: document_template
        description: Get a document template
    resources:
      - uri: docs://list
        name: document_list
        description: List of all documents
        mime_type: application/json

  - name: graph
    description: Knowledge graph module
    tools:
      - name: get_relationships
        description: Get relationships between entities
        input_schema:
          type: object
          properties:
            entity_id:
              type: string
          required:
            - entity_id
    prompts:
      - name: graph_query
        description: Generate a graph query
    resources:
      - uri: graph://schema
        name: graph_schema
        description: Knowledge graph schema
        mime_type: application/json
```

### Generated Multi-Module Structure

```
output/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs
    ├── server.rs           # Combines all module routers
    ├── documents/
    │   ├── mod.rs
    │   ├── tools.rs        # tool_router_documents
    │   ├── prompts.rs      # prompt_router_documents
    │   └── resources.rs    # Resource handlers
    ├── graph/
    │   ├── mod.rs
    │   ├── tools.rs        # tool_router_graph
    │   ├── prompts.rs      # prompt_router_graph
    │   └── resources.rs
    └── search/
        ├── mod.rs
        ├── tools.rs        # tool_router_search
        ├── prompts.rs      # prompt_router_search
        └── resources.rs
```

### Router Composition

The generated `server.rs` automatically combines all module routers:

```rust
impl Server {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router_documents() 
                + Self::tool_router_graph() 
                + Self::tool_router_search(),
            prompt_router: Self::prompt_router_documents() 
                + Self::prompt_router_graph() 
                + Self::prompt_router_search(),
        }
    }
}
```

This allows you to organize large MCP servers into manageable modules, each with their own tools, prompts, and resources.

### Example

See [examples/multi-module.yaml](examples/multi-module.yaml) for a complete multi-module example.


## Server vs Client Generation

The generator supports generating both MCP servers and clients using the `--mode` flag.

### Server Mode (Default)

Generates a complete MCP server implementation:

```bash
cargo run -- generate --input examples/simple-mcp.yaml --output output/my-server --lang rust --mode server
```

Or simply (server is the default):

```bash
cargo run -- generate --input examples/simple-mcp.yaml --output output/my-server --lang rust
```

### Client Mode

Generates an MCP client that can connect to MCP servers:

```bash
cargo run -- generate --input examples/simple-mcp.yaml --output output/my-client --lang rust --mode client
```

The generated client includes:
- Connection setup with `ClientInfo`
- Example code for calling tools, prompts, and resources
- Ready-to-use structure for implementing client logic

### Client Usage Example

The generated client provides commented examples for all capabilities defined in the YAML:

```rust
// Create client info
let client_info = ClientInfo {
    protocol_version: ProtocolVersion::default(),
    client_info: Implementation {
        name: "my-client".into(),
        version: "1.0.0".into(),
        // ...
    },
    capabilities: ClientCapabilities::default(),
};

// Connect to server (configure your transport)
// let service = client_info.serve(transport).await?;

// List and call tools
// let tools = service.list_tools(Default::default()).await?;
// let result = service.call_tool(CallToolRequestParam { ... }).await?;
```

