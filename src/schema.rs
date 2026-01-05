use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct McpSpec {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub modules: Option<Vec<Module>>,
    pub tools: Option<Vec<Tool>>,
    pub resources: Option<Vec<Resource>>,
    pub prompts: Option<Vec<Prompt>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Module {
    pub name: String,
    pub description: Option<String>,
    pub tools: Option<Vec<Tool>>,
    pub prompts: Option<Vec<Prompt>>,
    pub resources: Option<Vec<Resource>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Tool {
    pub name: String,
    pub description: String,
    pub input_schema: Schema,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Resource {
    pub uri: String,
    pub name: String,
    pub description: Option<String>,
    pub mime_type: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Prompt {
    pub name: String,
    pub description: Option<String>,
    pub arguments: Option<Vec<PromptArgument>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PromptArgument {
    pub name: String,
    pub description: Option<String>,
    pub required: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Schema {
    #[serde(rename = "type")]
    pub schema_type: String,
    pub properties: Option<HashMap<String, Property>>,
    pub required: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Property {
    #[serde(rename = "type")]
    pub prop_type: String,
    pub description: Option<String>,
    pub items: Option<Box<Property>>,
    pub enum_values: Option<Vec<String>>,
}
