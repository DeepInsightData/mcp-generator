use crate::schema::McpSpec;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn parse_mcp_yaml<P: AsRef<Path>>(path: P) -> Result<McpSpec> {
    let content = fs::read_to_string(path.as_ref())
        .context("Failed to read YAML file")?;

    let spec: McpSpec = serde_yaml::from_str(&content)
        .context("Failed to parse YAML content")?;

    Ok(spec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_yaml() {
        let yaml = r#"
name: example-mcp
version: 1.0.0
description: Example MCP server
tools:
  - name: get_weather
    description: Get weather information
    input_schema:
      type: object
      properties:
        city:
          type: string
          description: City name
      required:
        - city
"#;
        let spec: McpSpec = serde_yaml::from_str(yaml).unwrap();
        assert_eq!(spec.name, "example-mcp");
        assert_eq!(spec.version, "1.0.0");
    }
}
