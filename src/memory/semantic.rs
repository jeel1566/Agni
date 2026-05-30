use std::fs;
use std::path::{PathBuf};
use glob::glob;

pub struct SemanticMemory {
    pub knowledge_dir: PathBuf,
}

impl SemanticMemory {
    pub fn new(dir_path: &str) -> Self {
        Self {
            knowledge_dir: PathBuf::from(dir_path),
        }
    }

    pub fn get_memory_file(&self, filename: &str) -> Result<String, std::io::Error> {
        let mut path = self.knowledge_dir.clone();
        path.push(filename);
        if path.extension().map_or(true, |ext| ext != "md") {
            path.set_extension("md");
        }
        fs::read_to_string(&path)
    }

    pub fn save_memory_file(&self, filename: &str, content: &str) -> Result<(), std::io::Error> {
        if !self.knowledge_dir.exists() {
            fs::create_dir_all(&self.knowledge_dir)?;
        }
        let mut path = self.knowledge_dir.clone();
        path.push(filename);
        if path.extension().map_or(true, |ext| ext != "md") {
            path.set_extension("md");
        }
        fs::write(&path, content)
    }

    pub fn search_knowledge(&self, query: &str) -> Result<Vec<(String, String)>, String> {
        let pattern = format!("{}/**/*.md", self.knowledge_dir.to_string_lossy());
        let mut matches = Vec::new();

        let paths = glob(&pattern).map_err(|e| e.to_string())?;
        for entry in paths {
            if let Ok(path) = entry {
                if let Ok(content) = fs::read_to_string(&path) {
                    if content.to_lowercase().contains(&query.to_lowercase()) {
                        let filename = path
                            .file_name()
                            .map(|f| f.to_string_lossy().into_owned())
                            .unwrap_or_default();

                        let snippet = if content.len() > 200 {
                            format!("{}...", &content[..200])
                        } else {
                            content.clone()
                        };
                        matches.push((filename, snippet));
                    }
                }
            }
        }
        Ok(matches)
    }
}
