use serde_json::{json, Value};
use std::process::Command;
use crate::tools::{Tool, ToolDefinition};

pub struct GitStatusTool;

impl Tool for GitStatusTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "git_status".to_string(),
            description: "Show the working tree status of the git repository.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {}
            }),
        }
    }

    fn execute(&self, _args: Value) -> Result<String, String> {
        let output = Command::new("git")
            .arg("status")
            .output()
            .map_err(|e| format!("Failed to execute git status: {}", e))?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

pub struct GitDiffTool;

impl Tool for GitDiffTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "git_diff".to_string(),
            description: "Show changes between commits, commit and working tree, etc.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "file": {
                        "type": "string",
                        "description": "Optional specific file to diff."
                    }
                }
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let mut cmd = Command::new("git");
        cmd.arg("diff");
        if let Some(file) = args["file"].as_str() {
            cmd.arg(file);
        }
        let output = cmd.output()
            .map_err(|e| format!("Failed to execute git diff: {}", e))?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

pub struct GitCommitTool;

impl Tool for GitCommitTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "git_commit".to_string(),
            description: "Commit staged changes with a message.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "message": {
                        "type": "string",
                        "description": "The commit message."
                    }
                },
                "required": ["message"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let message = args["message"].as_str().ok_or("Missing 'message' argument")?;

        Command::new("git")
            .args(&["add", "-A"])
            .output()
            .map_err(|e| format!("Failed to stage changes: {}", e))?;

        let output = Command::new("git")
            .args(&["commit", "-m", message])
            .output()
            .map_err(|e| format!("Failed to execute git commit: {}", e))?;

        let out_str = String::from_utf8_lossy(&output.stdout).into_owned();
        let err_str = String::from_utf8_lossy(&output.stderr).into_owned();

        if output.status.success() {
            Ok(format!("Successfully committed.\nStdout:\n{}", out_str))
        } else {
            Err(format!("Git commit failed.\nStdout:\n{}\nStderr:\n{}", out_str, err_str))
        }
    }
}

pub struct GitLogTool;

impl Tool for GitLogTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "git_log".to_string(),
            description: "Show commit logs.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "count": {
                        "type": "integer",
                        "description": "Number of commits to show (default 5)."
                    }
                }
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let count = args["count"].as_u64().unwrap_or(5).to_string();
        let output = Command::new("git")
            .args(&["log", "--oneline", "-n", &count])
            .output()
            .map_err(|e| format!("Failed to execute git log: {}", e))?;
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}
