use sha2::{Digest, Sha256};
use std::collections::VecDeque;

pub struct MetaMonitor {
    pub max_turns: usize,
    pub turn_count: usize,
    pub consecutive_errors: usize,
    pub max_consecutive_errors: usize,
    action_history: VecDeque<String>,
}

impl MetaMonitor {
    pub fn new(max_turns: usize, max_consecutive_errors: usize) -> Self {
        Self {
            max_turns,
            turn_count: 0,
            consecutive_errors: 0,
            max_consecutive_errors,
            action_history: VecDeque::with_capacity(5),
        }
    }

    pub fn reset(&mut self) {
        self.turn_count = 0;
        self.consecutive_errors = 0;
        self.action_history.clear();
    }

    pub fn record_action(&mut self, tool_name: &str, arguments: &str) -> bool {
        self.turn_count += 1;

        let mut hasher = Sha256::new();
        hasher.update(arguments.as_bytes());
        let hash_val = format!("{:x}", hasher.finalize());

        let fingerprint = format!("{}:{}", tool_name, hash_val);

        if self.action_history.len() >= 5 {
            self.action_history.pop_front();
        }
        self.action_history.push_back(fingerprint.clone());

        if self.action_history.len() >= 3 {
            let last = &self.action_history[self.action_history.len() - 1];
            let prev1 = &self.action_history[self.action_history.len() - 2];
            let prev2 = &self.action_history[self.action_history.len() - 3];
            if last == prev1 && last == prev2 {
                return true; // Loop/stuck detected
            }
        }

        false
    }

    pub fn record_error(&mut self) -> bool {
        self.consecutive_errors += 1;
        self.consecutive_errors >= self.max_consecutive_errors
    }

    pub fn record_success(&mut self) {
        self.consecutive_errors = 0;
    }

    pub fn is_limit_exceeded(&self) -> bool {
        self.turn_count >= self.max_turns
    }
}
