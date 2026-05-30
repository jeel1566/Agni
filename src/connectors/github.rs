use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, USER_AGENT};
use serde_json::Value;

pub struct GitHubClient {
    client: reqwest::blocking::Client,
    token: String,
}

impl GitHubClient {
    pub fn new(token: String) -> Self {
        Self {
            client: reqwest::blocking::Client::new(),
            token,
        }
    }

    pub fn list_repos(&self) -> Result<Value, String> {
        let url = "https://api.github.com/user/repos";
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("token {}", self.token)).unwrap(),
        );
        headers.insert(USER_AGENT, HeaderValue::from_static("agni-agent"));

        let res = self.client.get(url)
            .headers(headers)
            .send()
            .map_err(|e| e.to_string())?;

        let val: Value = res.json().map_err(|e| e.to_string())?;
        Ok(val)
    }

    pub fn get_issues(&self, owner: &str, repo: &str) -> Result<Value, String> {
        let url = format!("https://api.github.com/repos/{}/{}/issues", owner, repo);
        let mut headers = HeaderMap::new();
        headers.insert(
            AUTHORIZATION,
            HeaderValue::from_str(&format!("token {}", self.token)).unwrap(),
        );
        headers.insert(USER_AGENT, HeaderValue::from_static("agni-agent"));

        let res = self.client.get(&url)
            .headers(headers)
            .send()
            .map_err(|e| e.to_string())?;

        let val: Value = res.json().map_err(|e| e.to_string())?;
        Ok(val)
    }
}
