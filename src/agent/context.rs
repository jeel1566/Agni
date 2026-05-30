use crate::memory::MemoryManager;
use crate::ollama::ChatMessage;
use crate::tools::ToolDefinition;

fn simplify_schema(schema: &serde_json::Value) -> serde_json::Value {
    if let Some(properties) = schema.get("properties").and_then(|p| p.as_object()) {
        let mut simplified = serde_json::Map::new();
        let required = schema.get("required")
            .and_then(|r| r.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect::<Vec<&str>>())
            .unwrap_or_default();
            
        for (name, prop) in properties {
            let prop_type = prop.get("type").and_then(|t| t.as_str()).unwrap_or("any");
            let is_required = required.contains(&name.as_str());
            let key = if is_required { name.clone() } else { format!("{}?", name) };
            simplified.insert(key, serde_json::Value::String(prop_type.to_string()));
        }
        serde_json::Value::Object(simplified)
    } else {
        schema.clone()
    }
}

pub struct ContextAssembler {
    base_system_prompt: String,
}

impl ContextAssembler {
    pub fn new(base_system_prompt: String) -> Self {
        Self { base_system_prompt }
    }

    pub fn assemble(
        &self,
        memory: &MemoryManager,
        tools: &[ToolDefinition],
    ) -> Vec<ChatMessage> {
        let mut messages = Vec::new();

        let mut system_content = memory.assemble_system_prompt(&self.base_system_prompt);

        system_content.push_str("\n\n=== AVAILABLE TOOLS ===\n");
        system_content.push_str("You can invoke tools by outputting a JSON object matching this schema:\n");
        system_content.push_str("```json\n");
        system_content.push_str("{\n  \"tool_call\": {\n    \"name\": \"tool_name\",\n    \"arguments\": { ... }\n  }\n}\n");
        system_content.push_str("```\n\n");

        for tool in tools {
            let compact_schema = simplify_schema(&tool.parameters);
            system_content.push_str(&format!(
                "- Name: {}\n  Description: {}\n  Parameters Schema: {}\n\n",
                tool.name,
                tool.description,
                serde_json::to_string(&compact_schema).unwrap_or_default()
            ));
        }

        system_content.push_str("=======================\n");

        messages.push(ChatMessage {
            role: "system".to_string(),
            content: system_content,
            tool_calls: None,
        });

        for msg in memory.working.get_messages() {
            messages.push(msg.clone());
        }

        messages
    }
}
