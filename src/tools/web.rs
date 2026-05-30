use serde_json::{json, Value};
use crate::tools::{Tool, ToolDefinition};

pub struct WebSearchTool;

impl Tool for WebSearchTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "web_search".to_string(),
            description: "Search the web for a given query and return summarized results.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "The search query."
                    }
                },
                "required": ["query"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let query = args["query"].as_str().ok_or("Missing 'query' argument")?;
        
        let client = reqwest::blocking::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36")
            .build()
            .map_err(|e| e.to_string())?;

        let url = format!("https://html.duckduckgo.com/html/?q={}", urlencoding::encode(query));
        let res = client.get(&url).send().map_err(|e| format!("Failed to send search request: {}", e))?;
        let body = res.text().map_err(|e| format!("Failed to read search body: {}", e))?;

        let mut results = Vec::new();
        let mut cursor = 0;
        while let Some(start_a) = body[cursor..].find("class=\"result__a\"") {
            let actual_start = cursor + start_a;
            if let Some(href_start) = body[actual_start..].find("href=\"") {
                let actual_href = actual_start + href_start + 6;
                if let Some(href_end) = body[actual_href..].find("\"") {
                    let href = &body[actual_href..actual_href + href_end];
                    
                    if let Some(title_start) = body[actual_href + href_end..].find(">") {
                        let actual_title = actual_href + href_end + title_start + 1;
                        if let Some(title_end) = body[actual_title..].find("</a>") {
                            let title = &body[actual_title..actual_title + title_end];
                            let clean_title = title.replace("<b>", "").replace("</b>", "");

                            let mut snippet = String::new();
                            if let Some(snippet_start) = body[actual_title + title_end..].find("class=\"result__snippet\"") {
                                let actual_snippet_start = actual_title + title_end + snippet_start;
                                if let Some(snippet_content_start) = body[actual_snippet_start..].find(">") {
                                    let content_start = actual_snippet_start + snippet_content_start + 1;
                                    if let Some(snippet_content_end) = body[content_start..].find("</") {
                                        snippet = body[content_start..content_start + snippet_content_end].to_string();
                                        snippet = snippet.replace("<b>", "").replace("</b>", "").replace("&amp;", "&");
                                    }
                                }
                            }
                            
                            results.push(format!("Title: {}\nURL: {}\nSnippet: {}\n", clean_title.trim(), href, snippet.trim()));
                            if results.len() >= 5 {
                                break;
                            }
                        }
                    }
                }
            }
            cursor = actual_start + 17;
        }

        if results.is_empty() {
            Ok("No results found.".to_string())
        } else {
            Ok(results.join("\n---\n"))
        }
    }
}

pub struct FetchUrlTool;

impl Tool for FetchUrlTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: "fetch_url".to_string(),
            description: "Download and extract text from a webpage.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "url": {
                        "type": "string",
                        "description": "The URL of the webpage to fetch."
                    }
                },
                "required": ["url"]
            }),
        }
    }

    fn execute(&self, args: Value) -> Result<String, String> {
        let url = args["url"].as_str().ok_or("Missing 'url' argument")?;
        
        let client = reqwest::blocking::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/91.0.4472.124 Safari/537.36")
            .build()
            .map_err(|e| e.to_string())?;

        let res = client.get(url).send().map_err(|e| format!("Failed to fetch URL: {}", e))?;
        let body = res.text().map_err(|e| format!("Failed to read webpage content: {}", e))?;

        let mut clean_text = String::new();
        let mut in_tag = false;
        let mut in_script_or_style = false;
        let mut script_style_tag_name = String::new();

        let mut chars = body.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '<' {
                in_tag = true;
                let mut tag_buf = String::new();
                while let Some(&next_c) = chars.peek() {
                    if next_c == ' ' || next_c == '>' {
                        break;
                    }
                    tag_buf.push(chars.next().unwrap());
                }
                
                let lower_tag = tag_buf.to_lowercase();
                if lower_tag == "script" || lower_tag == "style" {
                    in_script_or_style = true;
                    script_style_tag_name = lower_tag;
                } else if lower_tag == "/script" && script_style_tag_name == "script" {
                    in_script_or_style = false;
                } else if lower_tag == "/style" && script_style_tag_name == "style" {
                    in_script_or_style = false;
                }
            } else if c == '>' {
                in_tag = false;
            } else if !in_tag && !in_script_or_style {
                clean_text.push(c);
            }
        }

        let lines: Vec<&str> = clean_text
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .collect();

        Ok(lines.join("\n"))
    }
}
