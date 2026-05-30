use std::fs;
use std::path::{PathBuf};

pub struct ObsidianVault {
    pub vault_path: PathBuf,
}

impl ObsidianVault {
    pub fn new(path: &str) -> Self {
        Self {
            vault_path: PathBuf::from(path),
        }
    }

    pub fn read_note(&self, note_title: &str) -> Result<String, std::io::Error> {
        let mut path = self.vault_path.clone();
        path.push(note_title);
        if path.extension().map_or(true, |ext| ext != "md") {
            path.set_extension("md");
        }
        fs::read_to_string(path)
    }

    pub fn write_note(&self, note_title: &str, content: &str) -> Result<(), std::io::Error> {
        if !self.vault_path.exists() {
            fs::create_dir_all(&self.vault_path)?;
        }
        let mut path = self.vault_path.clone();
        path.push(note_title);
        if path.extension().map_or(true, |ext| ext != "md") {
            path.set_extension("md");
        }
        fs::write(path, content)
    }
}
