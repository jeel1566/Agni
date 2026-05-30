use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use crate::tools::{Tool, ToolDefinition};

pub struct ReadMemoryTool;

impl Tool for ReadMemoryTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "read_memory".to_string(),
            description: "Read a compiled knowledge file from Agni's semantic memory store.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "key": {
                        "type": "string",
                        "description": "The name of the memory file (e.g. 'project_rules' or 'build_commands')."
                    }
                },
                "required": ["key"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let key = args["key"].as_str().ok_or("Missing 'key' argument")?;
        
        let path = format!(".agni/knowledge/{}.md", key);
        if !Path::new(&path).exists() {
            return Err(format!("Memory with key '{}' not found.", key));
        }

        fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read memory file: {}", e))
    }
}

pub struct WriteMemoryTool;

impl Tool for WriteMemoryTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "write_memory".to_string(),
            description: "Save or update a compiled knowledge file in Agni's semantic memory store.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "key": {
                        "type": "string",
                        "description": "The name of the memory file (e.g. 'project_rules' or 'build_commands')."
                    },
                    "content": {
                        "type": "string",
                        "description": "The content to compile into memory."
                    }
                },
                "required": ["key", "content"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let key = args["key"].as_str().ok_or("Missing 'key' argument")?;
        let content = args["content"].as_str().ok_or("Missing 'content' argument")?;

        let dir = Path::new(".agni/knowledge");
        if !dir.exists() {
            fs::create_dir_all(dir)
                .map_err(|e| format!("Failed to create memory directory: {}", e))?;
        }

        let path = format!(".agni/knowledge/{}.md", key);
        fs::write(&path, content)
            .map_err(|e| format!("Failed to write memory file: {}", e))?;

        Ok(format!("Memory '{}' successfully saved.", key))
    }
}
