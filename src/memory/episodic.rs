use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{PathBuf};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Session {
    pub id: String,
    pub created_at: String,
    pub summary: String,
    pub turns: Vec<Turn>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Turn {
    pub role: String,
    pub content: String,
    pub timestamp: String,
}

pub struct EpisodicMemory {
    file_path: PathBuf,
}

impl EpisodicMemory {
    pub fn new(db_path: &str) -> Result<Self, String> {
        let mut path = PathBuf::from(db_path);
        path.set_extension("json");

        if let Some(parent) = path.parent() {
            if !parent.exists() {
                let _ = fs::create_dir_all(parent);
            }
        }

        if !path.exists() {
            let empty: Vec<Session> = Vec::new();
            let content = serde_json::to_string_pretty(&empty).map_err(|e| e.to_string())?;
            fs::write(&path, content).map_err(|e| e.to_string())?;
        }

        Ok(Self { file_path: path })
    }

    fn read_sessions(&self) -> Result<Vec<Session>, String> {
        let content = fs::read_to_string(&self.file_path).map_err(|e| e.to_string())?;
        serde_json::from_str::<Vec<Session>>(&content).map_err(|e| e.to_string())
    }

    fn write_sessions(&self, sessions: &[Session]) -> Result<(), String> {
        let content = serde_json::to_string_pretty(sessions).map_err(|e| e.to_string())?;
        fs::write(&self.file_path, content).map_err(|e| e.to_string())
    }

    pub fn create_session(&self, session_id: &str) -> Result<(), String> {
        let mut sessions = self.read_sessions()?;
        if !sessions.iter().any(|s| s.id == session_id) {
            sessions.push(Session {
                id: session_id.to_string(),
                created_at: chrono::Utc::now().to_rfc3339(),
                summary: String::new(),
                turns: Vec::new(),
            });
            self.write_sessions(&sessions)?;
        }
        Ok(())
    }

    pub fn add_turn(&self, session_id: &str, role: &str, content: &str) -> Result<(), String> {
        let mut sessions = self.read_sessions()?;
        if let Some(s) = sessions.iter_mut().find(|s| s.id == session_id) {
            s.turns.push(Turn {
                role: role.to_string(),
                content: content.to_string(),
                timestamp: chrono::Utc::now().to_rfc3339(),
            });
            self.write_sessions(&sessions)?;
        }
        Ok(())
    }

    pub fn update_summary(&self, session_id: &str, summary: &str) -> Result<(), String> {
        let mut sessions = self.read_sessions()?;
        if let Some(s) = sessions.iter_mut().find(|s| s.id == session_id) {
            s.summary = summary.to_string();
            self.write_sessions(&sessions)?;
        }
        Ok(())
    }

    pub fn get_session_summary(&self, session_id: &str) -> Result<Option<String>, String> {
        let sessions = self.read_sessions()?;
        if let Some(s) = sessions.iter().find(|s| s.id == session_id) {
            if s.summary.is_empty() {
                Ok(None)
            } else {
                Ok(Some(s.summary.clone()))
            }
        } else {
            Ok(None)
        }
    }

    pub fn search_past_summaries(&self, query: &str) -> Result<Vec<(String, String)>, String> {
        let sessions = self.read_sessions()?;
        let mut results = Vec::new();
        for s in sessions {
            if s.summary.to_lowercase().contains(&query.to_lowercase()) {
                results.push((s.id, s.summary));
            }
        }
        Ok(results)
    }
}
