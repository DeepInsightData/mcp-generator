# Quick Start Guide

## Installation

```bash
cargo build --release
```

## Generate Your First MCP Server

### 1. Create a YAML specification

Create `my-server.yaml`:

```yaml
name: my-first-mcp
version: 1.0.0
description: My first MCP server

tools:
  - name: hello
    description: Say hello to someone
    input_schema:
      type: object
      properties:
        name:
          type: string
          description: Name of the person
      required:
        - name
```

### 2. Validate the specification

```bash
cargo run -- validate -i my-server.yaml
```

### 3. Generate the server code

```bash
cargo run -- generate -i my-server.yaml -o my-mcp-server
```

### 4. Implement your business logic

Edit `my-mcp-server/src/main.rs` and implement the `hello` function:

```rust
pub async fn hello(input: HelloInput) -> anyhow::Result<serde_json::Value> {
    Ok(json!({
        "message": format!("Hello, {}!", input.name)
    }))
}
```

### 5. Build and run

```bash
cd my-mcp-server
cargo build
cargo run
```

## Examples

Try the included examples:

```bash
# Simple calculator
cargo run -- generate -i examples/simple-mcp.yaml -o calculator-server

# Weather server
cargo run -- generate -i examples/weather-mcp.yaml -o weather-server
```

## Next Steps

- Add more tools to your YAML specification
- Define resources for data access
- Create prompts for common tasks
- Integrate with rmcp and axum for full MCP protocol support
