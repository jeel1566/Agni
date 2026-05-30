use serde_json::Value;
use std::process::{Child, Command, Stdio};
use std::io::{BufRead, BufReader, Write};

pub struct McpClient {
    _child: Child,
    writer: std::process::ChildStdin,
    reader: BufReader<std::process::ChildStdout>,
    request_id: u64,
}

impl McpClient {
    pub fn spawn(command: &str, args: &[String]) -> Result<Self, String> {
        let mut child = Command::new(command)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Failed to spawn MCP server: {}", e))?;

        let stdin = child.stdin.take().ok_or("Failed to open stdin of MCP server")?;
        let stdout = child.stdout.take().ok_or("Failed to open stdout of MCP server")?;

        Ok(Self {
            _child: child,
            writer: stdin,
            reader: BufReader::new(stdout),
            request_id: 1,
        })
    }

    pub fn call_tool(&mut self, name: &str, arguments: Value) -> Result<Value, String> {
        let id = self.request_id;
        self.request_id += 1;

        let request = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {
                "name": name,
                "arguments": arguments
            }
        });

        let mut req_str = serde_json::to_string(&request).map_err(|e| e.to_string())?;
        req_str.push('\n');

        self.writer.write_all(req_str.as_bytes()).map_err(|e| e.to_string())?;
        self.writer.flush().map_err(|e| e.to_string())?;

        let mut response_line = String::new();
        self.reader.read_line(&mut response_line).map_err(|e| e.to_string())?;

        let resp_val: Value = serde_json::from_str(&response_line).map_err(|e| e.to_string())?;
        if let Some(err) = resp_val.get("error") {
            return Err(format!("MCP error: {:?}", err));
        }

        Ok(resp_val.get("result").cloned().unwrap_or(Value::Null))
    }
}
