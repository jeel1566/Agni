use std::sync::Arc;
use crate::ollama::OllamaClient;

pub struct SubAgent {
    client: Arc<OllamaClient>,
    _model: String,
}

impl SubAgent {
    pub fn new(client: Arc<OllamaClient>, model: String) -> Self {
        Self { client, _model: model }
    }

    pub async fn run_task(&self, task_description: &str) -> Result<String, String> {
        let system_prompt = "You are a focused sub-agent helping Agni (the parent agent). \
                             Complete the specified subtask directly and return the final output.";

        let messages = vec![
            crate::ollama::ChatMessage {
                role: "system".to_string(),
                content: system_prompt.to_string(),
                tool_calls: None,
            },
            crate::ollama::ChatMessage {
                role: "user".to_string(),
                content: task_description.to_string(),
                tool_calls: None,
            }
        ];

        let mut output = String::new();
        match self.client.chat_stream(messages).await {
            Ok(mut stream) => {
                use futures_util::StreamExt;
                while let Some(chunk_res) = stream.next().await {
                    if let Ok(chunk) = chunk_res {
                        if let Some(msg) = chunk.message {
                            output.push_str(&msg.content);
                        }
                    }
                }
                Ok(output)
            }
            Err(e) => Err(format!("Sub-agent Ollama failure: {}", e)),
        }
    }
}
