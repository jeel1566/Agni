use std::collections::HashMap;
use crate::mcp::McpClient;

pub struct McpServerManager {
    pub clients: HashMap<String, McpClient>,
}

impl McpServerManager {
    pub fn new() -> Self {
        Self {
            clients: HashMap::new(),
        }
    }

    pub fn start_server(&mut self, name: &str, command: &str, args: &[String]) -> Result<(), String> {
        let client = McpClient::spawn(command, args)?;
        self.clients.insert(name.to_string(), client);
        Ok(())
    }
}
