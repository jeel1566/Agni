pub mod episodic;
pub mod semantic;
pub mod working;

use episodic::EpisodicMemory;
use semantic::SemanticMemory;
use working::WorkingMemory;

pub struct MemoryManager {
    pub working: WorkingMemory,
    pub episodic: Option<EpisodicMemory>,
    pub semantic: SemanticMemory,
}

impl MemoryManager {
    pub fn new(db_path: Option<&str>, knowledge_path: &str, max_chars: usize) -> Self {
        let episodic = db_path.and_then(|path| EpisodicMemory::new(path).ok());

        Self {
            working: WorkingMemory::new(max_chars),
            episodic,
            semantic: SemanticMemory::new(knowledge_path),
        }
    }

    pub fn assemble_system_prompt(&self, base_prompt: &str) -> String {
        let mut prompt = base_prompt.to_string();

        if let Ok(agents_rules) = self.semantic.get_memory_file("AGENTS") {
            prompt.push_str("\n\n=== PROJECT SPECIFIC RULES ===\n");
            prompt.push_str(&agents_rules);
            prompt.push_str("\n==============================\n");
        }

        prompt
    }
}
