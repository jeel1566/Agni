use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use serde_json::Value;
use base64::Engine;

pub struct GmailClient {
    client: reqwest::blocking::Client,
    access_token: String,
}

impl GmailClient {
    pub fn new(access_token: String) -> Self {
        Self {
            client: reqwest::blocking::Client::new(),
            access_token,
        }
    }

    pub fn list_messages(&self) -> Result<Value, String> {
        let url = "https://gmail.googleapis.com/gmail/v1/users/me/messages";
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.access_token)).unwrap(),
        );

        let res = self.client.get(url)
            .headers(headers)
            .send()
            .map_err(|e| e.to_string())?;

        let val: Value = res.json().map_err(|e| e.to_string())?;
        Ok(val)
    }

    pub fn send_email(&self, to: &str, subject: &str, body: &str) -> Result<Value, String> {
        let url = "https://gmail.googleapis.com/gmail/v1/users/me/messages/send";
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {}", self.access_token)).unwrap(),
        );

        let raw_email = format!("To: {}\r\nSubject: {}\r\n\r\n{}", to, subject, body);
        let encoded = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(raw_email.as_bytes());

        let payload = serde_json::json!({
            "raw": encoded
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
