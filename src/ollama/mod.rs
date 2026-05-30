use futures_util::StreamExt;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::io;
use tokio::io::AsyncBufReadExt;
use tokio_util::io::StreamReader;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub r#type: String,
    pub function: FunctionCall,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String, // Typically a JSON string representing arguments
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub options: Option<serde_json::Value>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ChatResponseChunk {
    pub message: Option<ChatMessage>,
    pub done: bool,
}

pub struct OllamaClient {
    client: Client,
    base_url: String,
    model: String,
}

impl OllamaClient {
    pub fn new(base_url: String, model: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            model,
        }
    }

    pub async fn check_health(&self) -> Result<(), String> {
        let url = format!("{}/api/tags", self.base_url);
        let res = self.client.get(&url).send().await.map_err(|e| e.to_string())?;
        if !res.status().is_success() {
            return Err(format!("Ollama health check failed with status: {}", res.status()));
        }
        Ok(())
    }

    pub async fn list_models(&self) -> Result<Vec<String>, String> {
        #[derive(Deserialize)]
        struct TagResponse {
            models: Vec<ModelInfo>,
        }
        #[derive(Deserialize)]
        struct ModelInfo {
            name: String,
        }

        let url = format!("{}/api/tags", self.base_url);
        let res = self.client.get(&url).send().await.map_err(|e| e.to_string())?;
        let tags: TagResponse = res.json().await.map_err(|e| e.to_string())?;
        Ok(tags.models.into_iter().map(|m| m.name).collect())
    }

    pub async fn chat_stream(
        &self,
        messages: Vec<ChatMessage>,
    ) -> Result<impl tokio_stream::Stream<Item = Result<ChatResponseChunk, String>>, String> {
        let url = format!("{}/api/chat", self.base_url);
        let req = ChatRequest {
            model: self.model.clone(),
            messages,
            stream: true,
            options: None,
        };

        let response = self
            .client
            .post(&url)
            .json(&req)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            let status = response.status();
            let err_text = response.text().await.unwrap_or_default();
            return Err(format!("Ollama returned error status {}: {}", status, err_text));
        }

        let byte_stream = response
            .bytes_stream()
            .map(|item| item.map_err(|e| io::Error::new(io::ErrorKind::Other, e)));

        let async_read = StreamReader::new(byte_stream);
        let buf_reader = tokio::io::BufReader::new(async_read);
        let lines_stream = tokio_stream::wrappers::LinesStream::new(buf_reader.lines());

        let mapped_stream = lines_stream.map(|line_result| match line_result {
            Ok(line) => {
                if line.trim().is_empty() {
                    return Err("Empty line".to_string());
                }
                serde_json::from_str::<ChatResponseChunk>(&line)
                    .map_err(|e| format!("Failed to parse response chunk: {} (line: {})", e, line))
            }
            Err(e) => Err(e.to_string()),
        });

        let filtered_stream = mapped_stream.filter(|res| {
            let keep = match res {
                Err(s) if s == "Empty line" => false,
                _ => true,
            };
            std::future::ready(keep)
        });

        Ok(filtered_stream)
    }
}
