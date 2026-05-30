use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use crate::tools::{Tool, ToolDefinition};

pub struct ReadFileTool;

impl Tool for ReadFileTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "read_file".to_string(),
            description: "Read the contents of a file. Supports optional line range constraints (1-indexed).".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The absolute or relative path to the file to read."
                    },
                    "start_line": {
                        "type": "integer",
                        "description": "Optional start line number (inclusive, 1-indexed)."
                    },
                    "end_line": {
                        "type": "integer",
                        "description": "Optional end line number (inclusive, 1-indexed)."
                    }
                },
                "required": ["path"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let path_str = args["path"].as_str().ok_or("Missing 'path' argument")?;
        let start_line = args["start_line"].as_u64().map(|n| n as usize);
        let end_line = args["end_line"].as_u64().map(|n| n as usize);

        let content = fs::read_to_string(path_str)
            .map_err(|e| format!("Failed to read file '{}': {}", path_str, e))?;

        if start_line.is_some() || end_line.is_some() {
            let start = start_line.unwrap_or(1).max(1) - 1;
            let lines: Vec<&str> = content.lines().collect();
            let end = end_line.unwrap_or(lines.len()).min(lines.len());
            
            if start >= lines.len() || start > end {
                return Err(format!("Line range {}-{} is invalid for file with {} lines", start + 1, end, lines.len()));
            }

            Ok(lines[start..end].join("\n"))
        } else {
            Ok(content)
        }
    }
}

pub struct WriteFileTool;

impl Tool for WriteFileTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "write_file".to_string(),
            description: "Create or overwrite a file with the specified content. Automatically creates parent directories if needed.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The absolute or relative path to the file to write."
                    },
                    "content": {
                        "type": "string",
                        "description": "The content to write to the file."
                    }
                },
                "required": ["path", "content"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let path_str = args["path"].as_str().ok_or("Missing 'path' argument")?;
        let content = args["content"].as_str().ok_or("Missing 'content' argument")?;

        let path = Path::new(path_str);
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create parent directories: {}", e))?;
            }
        }

        fs::write(path, content)
            .map_err(|e| format!("Failed to write to file '{}': {}", path_str, e))?;

        Ok(format!("File '{}' successfully written.", path_str))
    }
}

pub struct EditFileTool;

impl Tool for EditFileTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "edit_file".to_string(),
            description: "Edit an existing file by replacing a unique target block of text with a replacement block.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The absolute or relative path to the file to edit."
                    },
                    "target": {
                        "type": "string",
                        "description": "The exact block of code to search for and replace."
                    },
                    "replacement": {
                        "type": "string",
                        "description": "The replacement block of code."
                    }
                },
                "required": ["path", "target", "replacement"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let path_str = args["path"].as_str().ok_or("Missing 'path' argument")?;
        let target = args["target"].as_str().ok_or("Missing 'target' argument")?;
        let replacement = args["replacement"].as_str().ok_or("Missing 'replacement' argument")?;

        let content = fs::read_to_string(path_str)
            .map_err(|e| format!("Failed to read file '{}': {}", path_str, e))?;

        // Verify uniqueness
        let matches: Vec<_> = content.matches(target).collect();
        if matches.is_empty() {
            return Err("Target content not found in the file.".to_string());
        }
        if matches.len() > 1 {
            return Err("Target content is not unique. Multiple occurrences found.".to_string());
        }

        let new_content = content.replace(target, replacement);
        fs::write(path_str, new_content)
            .map_err(|e| format!("Failed to write modified content to '{}': {}", path_str, e))?;

        Ok(format!("Successfully edited '{}'.", path_str))
    }
}

pub struct ListDirTool;

impl Tool for ListDirTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "list_dir".to_string(),
            description: "List the files and directories inside a directory path.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The path to list."
                    }
                },
                "required": ["path"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let path_str = args["path"].as_str().ok_or("Missing 'path' argument")?;
        let path = Path::new(path_str);
        
        let mut results = Vec::new();
        let entries = fs::read_dir(path)
            .map_err(|e| format!("Failed to read directory '{}': {}", path_str, e))?;

        for entry in entries {
            if let Ok(entry) = entry {
                let file_name = entry.file_name().to_string_lossy().into_owned();
                let file_type = entry.file_type().map(|ft| {
                    if ft.is_dir() {
                        "dir"
                    } else if ft.is_symlink() {
                        "symlink"
                    } else {
                        "file"
                    }
                }).unwrap_or("unknown");
                
                results.push(format!("{} [{}]", file_name, file_type));
            }
        }

        Ok(results.join("\n"))
    }
}
