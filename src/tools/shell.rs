use serde_json::{json, Value};
use std::process::Command;
use crate::tools::{Tool, ToolDefinition};

pub struct RunCommandTool;

impl Tool for RunCommandTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "run_command".to_string(),
            description: "Execute a command in the system shell and return the combined output of stdout and stderr.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "The command string to execute in the shell."
                    },
                    "cwd": {
                        "type": "string",
                        "description": "Optional working directory in which to execute the command."
                    }
                },
                "required": ["command"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let command_str = args["command"].as_str().ok_or("Missing 'command' argument")?;
        let cwd = args["cwd"].as_str();

        let mut cmd = if cfg!(target_os = "windows") {
            let mut c = Command::new("powershell");
            c.args(&["-Command", command_str]);
            c
        } else {
            let mut c = Command::new("sh");
            c.args(&["-c", command_str]);
            c
        };

        if let Some(dir) = cwd {
            cmd.current_dir(dir);
        }

        let output = cmd.output()
            .map_err(|e| format!("Failed to start command execution: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();

        let code = output.status.code().unwrap_or(-1);
        if output.status.success() {
            Ok(format!("Exit code: {}\nStdout:\n{}\nStderr:\n{}", code, stdout, stderr))
        } else {
            Err(format!("Command failed with exit code {}\nStdout:\n{}\nStderr:\n{}", code, stdout, stderr))
        }
    }
}
