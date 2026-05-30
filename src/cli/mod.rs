use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "agni", version, about = "A local-first, CLI-native autonomous AI coding agent")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    /// Start interactive chat session with Agni (default)
    Chat {
        /// Optional path to a specific session database
        #[arg(short, long)]
        session: Option<String>,
    },
    /// Initialize Agni in the current project directory (creates .agni/)
    Init,
    /// Manage settings (model, Ollama URL, safety level)
    Config {
        /// Show current configuration
        #[arg(short, long)]
        show: bool,

        /// Get value of a config key (e.g. model.name)
        #[arg(short, long)]
        get: Option<String>,

        /// Set value of a config key (e.g. model.name=gemma:2b)
        #[arg(short, long)]
        set: Option<String>,
    },
    /// Diagnose system state (Ollama status, model availability, Git check)
    Doctor,
    /// Browse past session history
    History,
}
