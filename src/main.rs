mod schema;
mod parser;
mod generators;
mod templates;

use anyhow::Result;
use clap::{Parser, Subcommand};
use generators::rust::RustGenerator;
use generators::Generator;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "mcp-generator")]
#[command(about = "Generate MCP servers from YAML specifications", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate code from MCP YAML specification
    Generate {
        /// Path to the MCP YAML specification file
        #[arg(short, long)]
        input: PathBuf,

        /// Output directory for generated code
        #[arg(short, long)]
        output: PathBuf,

        /// Target language (rust, python)
        #[arg(short, long, default_value = "rust")]
        lang: String,

        /// Generation mode (server, client)
        #[arg(short, long, default_value = "server")]
        mode: String,
    },
    /// Validate MCP YAML specification
    Validate {
        /// Path to the MCP YAML specification file
        #[arg(short, long)]
        input: PathBuf,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Generate { input, output, lang, mode } => {
            println!("Parsing MCP specification from: {}", input.display());
            let spec = parser::parse_mcp_yaml(&input)?;

            // Validate mode
            let generation_mode = match mode.as_str() {
                "server" | "client" => mode.as_str(),
                _ => {
                    eprintln!("Unknown mode: {}", mode);
                    eprintln!("Supported modes: server, client");
                    std::process::exit(1);
                }
            };

            match lang.as_str() {
                "rust" => {
                    let generator = RustGenerator::new(spec, generation_mode.to_string());
                    generator.generate(&output)?;
                    println!("\n✓ Successfully generated Rust MCP {}!", generation_mode);
                    println!("\nNext steps:");
                    println!("  cd {}", output.display());
                    println!("  cargo build");
                    println!("  cargo run");
                }
                "python" => {
                    println!("Python generator is not yet implemented");
                    std::process::exit(1);
                }
                _ => {
                    eprintln!("Unknown language: {}", lang);
                    eprintln!("Supported languages: rust, python");
                    std::process::exit(1);
                }
            }
        }
        Commands::Validate { input } => {
            println!("Validating MCP specification: {}", input.display());
            let spec = parser::parse_mcp_yaml(&input)?;
            println!("✓ Valid MCP specification");
            println!("  Name: {}", spec.name);
            println!("  Version: {}", spec.version);
            if let Some(tools) = &spec.tools {
                println!("  Tools: {}", tools.len());
            }
            if let Some(resources) = &spec.resources {
                println!("  Resources: {}", resources.len());
            }
            if let Some(prompts) = &spec.prompts {
                println!("  Prompts: {}", prompts.len());
            }
        }
    }

    Ok(())
}
