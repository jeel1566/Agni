use crate::ollama::ChatMessage;

pub struct WorkingMemory {
    pub messages: Vec<ChatMessage>,
    pub max_chars: usize,
}

impl WorkingMemory {
    pub fn new(max_chars: usize) -> Self {
        Self {
            messages: Vec::new(),
            max_chars,
        }
    }

    pub fn add_message(&mut self, msg: ChatMessage) {
        self.messages.push(msg);
        self.prune_if_needed();
    }

    pub fn get_messages(&self) -> &[ChatMessage] {
        &self.messages
    }

    pub fn clear(&mut self) {
        self.messages.clear();
    }

    pub fn total_chars(&self) -> usize {
        self.messages.iter().map(|m| m.content.len()).sum()
    }

    pub fn prune_if_needed(&mut self) {
        if self.total_chars() <= self.max_chars || self.messages.len() <= 2 {
            return;
        }

        let has_system = !self.messages.is_empty() && self.messages[0].role == "system";
        let system_msg = if has_system { Some(self.messages[0].clone()) } else { None };

        while self.total_chars() > self.max_chars && self.messages.len() > 2 {
            if has_system {
                self.messages.remove(1);
            } else {
                self.messages.remove(0);
            }
        }

        if has_system && (self.messages.is_empty() || self.messages[0].role != "system") {
            if let Some(sys) = system_msg {
                self.messages.insert(0, sys);
            }
        }
    }
}
