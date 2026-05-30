use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde_json::Value;

pub struct NotionClient {
    client: reqwest::blocking::Client,
    api_key: String,
}

impl NotionClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: reqwest::blocking::Client::new(),
            api_key,
        }
    }

    pub fn search(&self, query: &str) -> Result<Value, String> {
        let url = "https://api.notion.com/v1/search";
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.api_key)).unwrap(),
        );
        headers.insert("Notion-Version", HeaderValue::from_static("2022-06-28"));

        let payload = serde_json::json!({
            "query": query,
            "sort": {
                "direction": "descending",
                "timestamp": "last_edited_time"
            }
        });

        let res = self.client.post(url)
            .headers(headers)
            .json(&payload)
            .send()
            .map_err(|e| e.to_string())?;

        let val: Value = res.json().map_err(|e| e.to_string())?;
        Ok(val)
    }

    pub fn create_page(&self, parent_id: &str, title: &str) -> Result<Value, String> {
        let url = "https://api.notion.com/v1/pages";
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.api_key)).unwrap(),
        );
        headers.insert("Notion-Version", HeaderValue::from_static("2022-06-28"));

        let payload = serde_json::json!({
            "parent": { "page_id": parent_id },
            "properties": {
                "title": [
                    {
                        "text": {
                            "content": title
                        }
                    }
                ]
            }
        });

        let res = self.client.post(url)
            .headers(headers)
            .json(&payload)
            .send()
            .map_err(|e| e.to_string())?;

        let val: Value = res.json().map_err(|e| e.to_string())?;
        Ok(val)
    }
}
