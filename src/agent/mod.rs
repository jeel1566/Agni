pub mod context;
pub mod metacognition;
pub mod subagent;

#[derive(Debug, Clone)]
pub enum AgentEvent {
    Thought(String),
    ToolCall { name: String, arguments: String },
    ToolSuccess(String),
    ToolFailure(String),
    SubAgentSpawn(String),
}

use std::sync::Arc;
use crate::ollama::{ChatMessage, OllamaClient};
use crate::memory::MemoryManager;
use crate::tools::ToolRegistry;
use context::ContextAssembler;
use metacognition::MetaMonitor;
use serde_json::Value;

pub struct Agent {
    client: Arc<OllamaClient>,
    registry: ToolRegistry,
    pub memory: MemoryManager,
    monitor: MetaMonitor,
    assembler: ContextAssembler,
}

impl Agent {
    pub fn new(
        client: Arc<OllamaClient>,
        registry: ToolRegistry,
        memory: MemoryManager,
        max_turns: usize,
    ) -> Self {
        let base_prompt = "You are Agni, an autonomous local AI coding assistant. \
                           Analyze requests, choose tools carefully, and execute them to achieve the goal.".to_string();
        Self {
            client,
            registry,
            memory,
            monitor: MetaMonitor::new(max_turns, 5),
            assembler: ContextAssembler::new(base_prompt),
        }
    }

    pub async fn run_turn(
        &mut self,
        user_message: &str,
        event_tx: tokio::sync::mpsc::Sender<AgentEvent>,
    ) -> Result<String, String> {
        self.memory.working.add_message(ChatMessage {
            role: "user".to_string(),
            content: user_message.to_string(),
            tool_calls: None,
        });

        self.monitor.reset();

        let mut final_response = String::new();

        loop {
            if self.monitor.is_limit_exceeded() {
                return Err("Metacognitive Limit: Maximum turn budget exceeded.".to_string());
            }

            let prompt_messages = self.assembler.assemble(&self.memory, &self.registry.get_definitions());

            let mut response_content = String::new();
            match self.client.chat_stream(prompt_messages).await {
                Ok(mut stream) => {
                    use futures_util::StreamExt;
                    while let Some(chunk_res) = stream.next().await {
                        if let Ok(chunk) = chunk_res {
                            if let Some(msg) = chunk.message {
                                response_content.push_str(&msg.content);
                                let _ = event_tx.send(AgentEvent::Thought(msg.content)).await;
                            }
                        }
                    }
                }
                Err(e) => {
                    return Err(format!("Ollama API Error: {}", e));
                }
            }

            self.memory.working.add_message(ChatMessage {
                role: "assistant".to_string(),
                content: response_content.clone(),
                tool_calls: None,
            });

            if let Some(tool_call_val) = self.parse_tool_call(&response_content) {
                let tool_name = tool_call_val["name"].as_str().unwrap_or("");
                let args = tool_call_val["arguments"].clone();

                let _ = event_tx.send(AgentEvent::ToolCall {
                    name: tool_name.to_string(),
                    arguments: args.to_string(),
                }).await;

                let is_stuck = self.monitor.record_action(tool_name, &args.to_string());
                if is_stuck {
                    let loop_breaker_msg = "System Intervention: You appear to be repeating the exact same action. \
                                            Please try a different tool or change the arguments.";
                    self.memory.working.add_message(ChatMessage {
                        role: "system".to_string(),
                        content: loop_breaker_msg.to_string(),
                        tool_calls: None,
                    });
                    let _ = event_tx.send(AgentEvent::ToolFailure("Loop breaker triggered".to_string())).await;
                    continue;
                }

                match self.registry.execute(tool_name, args) {
                    Ok(result) => {
                        self.monitor.record_success();
                        self.memory.working.add_message(ChatMessage {
                            role: "system".to_string(),
                            content: format!("Tool '{}' executed successfully. Output:\n{}", tool_name, result),
                            tool_calls: None,
                        });
                        let _ = event_tx.send(AgentEvent::ToolSuccess(result)).await;
                    }
                    Err(e) => {
                        let is_circuit_broken = self.monitor.record_error();
                        let _ = event_tx.send(AgentEvent::ToolFailure(e.clone())).await;
                        if is_circuit_broken {
                            return Err(format!("Circuit Breaker Triggered: Too many consecutive tool failures. Last error: {}", e));
                        }
                        self.memory.working.add_message(ChatMessage {
                            role: "system".to_string(),
                            content: format!("Tool '{}' failed with error: {}", tool_name, e),
                            tool_calls: None,
                        });
                    }
                }
            } else {
                final_response = response_content;
                break;
            }
        }

        Ok(final_response)
    }

    fn parse_tool_call(&self, content: &str) -> Option<Value> {
        if let Some(start) = content.find("```json") {
            let offset = start + 7;
            if let Some(end) = content[offset..].find("```") {
                let json_str = content[offset..offset + end].trim();
                if let Ok(v) = serde_json::from_str::<Value>(json_str) {
                    if let Some(tc) = v.get("tool_call") {
                        return Some(tc.clone());
                    }
                }
            }
        }

        if let Some(start) = content.find("{") {
            if let Some(end) = content.rfind("}") {
                let json_str = &content[start..=end];
                if let Ok(v) = serde_json::from_str::<Value>(json_str) {
                    if let Some(tc) = v.get("tool_call") {
                        return Some(tc.clone());
                    }
                }
            }
        }

        None
    }
}
