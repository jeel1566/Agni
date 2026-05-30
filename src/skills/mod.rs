use std::fs;
use std::path::{Path, PathBuf};
use chrono::Local;

pub struct SkillSystem {
    skills_dir: PathBuf,
    handoffs_dir: PathBuf,
}

impl SkillSystem {
    pub fn new(project_root: &str) -> Self {
        let root = Path::new(project_root);
        Self {
            skills_dir: root.join(".agni/skills"),
            handoffs_dir: root.join(".agni/handoffs"),
        }
    }

    pub fn load_skill(&self, skill_name: &str) -> Result<String, std::io::Error> {
        let mut path = self.skills_dir.clone();
        path.push(skill_name);
        if path.extension().map_or(true, |ext| ext != "md") {
            path.set_extension("md");
        }
        fs::read_to_string(path)
    }

    pub fn generate_handoff(
        &self,
        skill_name: &str,
        what_was_done: &str,
        key_decisions: &str,
        open_items: &str,
    ) -> Result<PathBuf, std::io::Error> {
        if !self.handoffs_dir.exists() {
            fs::create_dir_all(&self.handoffs_dir)?;
        }

        let date_str = Local::now().format("%Y-%m-%d").to_string();
        let filename = format!("{}_{}_handoff.md", date_str, skill_name);
        let path = self.handoffs_dir.join(filename);

        let handoff_content = format!(
            "# Handoff: {}\n\n\
             ## What Was Done\n{}\n\n\
             ## Key Decisions\n{}\n\n\
             ## Open Items\n{}\n",
            skill_name, what_was_done, key_decisions, open_items
        );

        fs::write(&path, handoff_content)?;
        Ok(path)
    }
}
