use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub parameters: Value, // JSON Schema representation of parameters
}

pub trait Tool: Send + Sync {
    fn definition(&self) -> ToolDefinition;
    fn execute(&self, args: Value) -> Result<String, String>;
}

pub struct ToolRegistry {
    tools: HashMap<String, Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    pub fn register(&mut self, tool: Box<dyn Tool>) {
        let name = tool.definition().name.clone();
        self.tools.insert(name, tool);
    }

    pub fn get_definitions(&self) -> Vec<ToolDefinition> {
        self.tools.values().map(|t| t.definition()).collect()
    }

    pub fn execute(&self, name: &str, args: Value) -> Result<String, String> {
        match self.tools.get(name) {
            Some(tool) => tool.execute(args),
            None => Err(format!("Tool '{}' not found in registry", name)),
        }
    }
}

pub mod filesystem;
pub mod git;
pub mod memory_tools;
pub mod shell;
pub mod web;

pub fn register_default_tools(registry: &mut ToolRegistry) {
    registry.register(Box::new(filesystem::ReadFileTool));
    registry.register(Box::new(filesystem::WriteFileTool));
    registry.register(Box::new(filesystem::EditFileTool));
    registry.register(Box::new(filesystem::ListDirTool));
    registry.register(Box::new(shell::RunCommandTool));
    // Git, web, and memory tools are disabled by default for faster CPU performance
    // registry.register(Box::new(git::GitStatusTool));
    // registry.register(Box::new(git::GitDiffTool));
    // registry.register(Box::new(git::GitCommitTool));
    // registry.register(Box::new(git::GitLogTool));
    // registry.register(Box::new(web::WebSearchTool));
    // registry.register(Box::new(web::FetchUrlTool));
    // registry.register(Box::new(memory_tools::ReadMemoryTool));
    // registry.register(Box::new(memory_tools::WriteMemoryTool));
}

