use crate::generators::Generator;
use crate::schema::McpSpec;
use crate::templates::Templates;
use anyhow::{Context, Result};
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use tera::{Context as TeraContext, Tera};

pub struct RustGenerator {
    spec: McpSpec,
    mode: String,
}

impl RustGenerator {
    pub fn new(spec: McpSpec, mode: String) -> Self {
        Self { spec, mode }
    }

    fn sanitize_struct_name(&self, name: &str) -> String {
        name.split('-')
            .map(|part| {
                let mut c = part.chars();
                match c.next() {
                    None => String::new(),
                    Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                }
            })
            .collect::<String>()
    }

    fn json_type_to_rust(&self, json_type: &str) -> String {
        match json_type {
            "string" => "String".to_string(),
            "number" => "f64".to_string(),
            "integer" => "i64".to_string(),
            "boolean" => "bool".to_string(),
            "array" => "Vec<serde_json::Value>".to_string(),
            "object" => "serde_json::Value".to_string(),
            _ => "serde_json::Value".to_string(),
        }
    }

    fn prepare_context(&self) -> TeraContext {
        let mut context = TeraContext::new();

        context.insert("name", &self.spec.name);
        context.insert("struct_name", &self.sanitize_struct_name(&self.spec.name));
        context.insert("version", &self.spec.version);
        context.insert("description", &self.spec.description);
        context.insert("modules", &self.spec.modules);
        context.insert("mode", &self.mode);
        context.insert("is_server", &(self.mode == "server"));
        context.insert("is_client", &(self.mode == "client"));

        // Prepare tools data
        if let Some(tools) = &self.spec.tools {
            let tools_data: Vec<HashMap<String, serde_json::Value>> = tools
                .iter()
                .map(|tool| {
                    let mut tool_map = HashMap::new();
                    tool_map.insert("name".to_string(), json!(tool.name));
                    tool_map.insert("description".to_string(), json!(tool.description));

                    // Convert properties to Rust types
                    let mut props = HashMap::new();
                    if let Some(properties) = &tool.input_schema.properties {
                        for (prop_name, prop) in properties {
                            let mut prop_data = HashMap::new();
                            prop_data.insert(
                                "rust_type".to_string(),
                                json!(self.json_type_to_rust(&prop.prop_type)),
                            );
                            prop_data.insert(
                                "description".to_string(),
                                json!(prop.description.clone().unwrap_or_default()),
                            );
                            props.insert(prop_name.clone(), serde_json::to_value(prop_data).unwrap());
                        }
                    }
                    tool_map.insert("properties".to_string(), json!(props));

                    tool_map
                })
                .collect();

            context.insert("tools", &tools_data);
        }

        context.insert("prompts", &self.spec.prompts);
        context.insert("resources", &self.spec.resources);

        context
    }

    fn render_template(&self, template_name: &str, context: &TeraContext) -> Result<String> {
        let template_path = format!("rust/{}", template_name);
        let template_content = Templates::get_template(&template_path)
            .ok_or_else(|| anyhow::anyhow!("Template not found: {}", template_path))?;

        let mut tera = Tera::default();
        tera.add_raw_template(template_name, &template_content)?;

        tera.render(template_name, context)
            .context(format!("Failed to render template: {}", template_name))
    }

    fn generate_file(&self, template_name: &str, output_path: &Path) -> Result<()> {
        let context = self.prepare_context();
        let content = self.render_template(template_name, &context)?;
        fs::write(output_path, content)
            .context(format!("Failed to write file: {}", output_path.display()))
    }
}

impl Generator for RustGenerator {
    fn generate(&self, output_dir: &Path) -> Result<()> {
        fs::create_dir_all(output_dir)
            .context("Failed to create output directory")?;

        let src_dir = output_dir.join("src");
        fs::create_dir_all(&src_dir)?;

        println!("Generating Rust MCP {} in: {}", self.mode, output_dir.display());

        // Generate Cargo.toml based on mode
        let cargo_template = if self.mode == "client" {
            "Cargo_client.toml.tera"
        } else {
            "Cargo.toml.tera"
        };
        self.generate_file(cargo_template, &output_dir.join("Cargo.toml"))?;
        println!("✓ Generated Cargo.toml");

        // If client mode, generate client code and return early
        if self.mode == "client" {
            self.generate_file("client_main.rs.tera", &src_dir.join("main.rs"))?;
            println!("✓ Generated src/main.rs (client)");

            // Generate README (if template exists)
            if let Ok(content) = self.render_template("README.md.tera", &self.prepare_context()) {
                fs::write(output_dir.join("README.md"), content)?;
                println!("✓ Generated README.md");
            }

            return Ok(());
        }

        // Server mode generation continues below...

        // Check if we should use multi-module structure
        if let Some(modules) = &self.spec.modules {
            // Multi-module structure
            self.generate_file("main_multi_module.rs.tera", &src_dir.join("main.rs"))?;
            println!("✓ Generated src/main.rs (multi-module)");

            self.generate_file("server_multi_module.rs.tera", &src_dir.join("server.rs"))?;
            println!("✓ Generated src/server.rs (multi-module)");

            // Generate each module
            for module in modules {
                let module_dir = src_dir.join(&module.name);
                fs::create_dir_all(&module_dir)?;

                // Prepare module context
                let mut module_context = self.prepare_context();
                module_context.insert("module_name", &module.name);
                module_context.insert("description", &module.description);
                module_context.insert("tools", &module.tools);
                module_context.insert("prompts", &module.prompts);
                module_context.insert("resources", &module.resources);

                // Generate module files
                let mod_content = self.render_template("module_mod.rs.tera", &module_context)?;
                fs::write(module_dir.join("mod.rs"), mod_content)?;
                println!("✓ Generated src/{}/mod.rs", module.name);

                let tools_content = self.render_template("module_tools.rs.tera", &module_context)?;
                fs::write(module_dir.join("tools.rs"), tools_content)?;
                println!("✓ Generated src/{}/tools.rs", module.name);

                let prompts_content = self.render_template("module_prompts.rs.tera", &module_context)?;
                fs::write(module_dir.join("prompts.rs"), prompts_content)?;
                println!("✓ Generated src/{}/prompts.rs", module.name);

                let resources_content = self.render_template("module_resources.rs.tera", &module_context)?;
                fs::write(module_dir.join("resources.rs"), resources_content)?;
                println!("✓ Generated src/{}/resources.rs", module.name);
            }
        } else {
            // Single module structure (original behavior)
            self.generate_file("main.rs.tera", &src_dir.join("main.rs"))?;
            println!("✓ Generated src/main.rs");

            self.generate_file("server.rs.tera", &src_dir.join("server.rs"))?;
            println!("✓ Generated src/server.rs");

            // Generate schemas in root src directory
            self.generate_file("schemas.rs.tera", &src_dir.join("schemas.rs"))?;
            println!("✓ Generated src/schemas.rs");

            // Generate in root src directory
            self.generate_file("tools.rs.tera", &src_dir.join("tools.rs"))?;
            println!("✓ Generated src/tools.rs");

            self.generate_file("prompts.rs.tera", &src_dir.join("prompts.rs"))?;
            println!("✓ Generated src/prompts.rs");

            self.generate_file("resources.rs.tera", &src_dir.join("resources.rs"))?;
            println!("✓ Generated src/resources.rs");
        }

        // Generate README (if template exists)
        if let Ok(content) = self.render_template("README.md.tera", &self.prepare_context()) {
            fs::write(output_dir.join("README.md"), content)?;
            println!("✓ Generated README.md");
        }

        Ok(())
    }
}
