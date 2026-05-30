mod agent;
mod cli;
mod connectors;
mod memory;
mod mcp;
mod ollama;
mod skills;
mod tools;
mod ui;

use std::sync::Arc;
use clap::Parser;
use cli::{Cli, Commands};
use ollama::OllamaClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Cli::parse();
    
    // Default model and URL config
    let default_model = "gemma:2b".to_string();
    let default_url = "http://localhost:11434".to_string();

    match args.command.unwrap_or(Commands::Chat { session: None }) {
        Commands::Chat { session: _ } => {
            let client = Arc::new(OllamaClient::new(default_url, default_model.clone()));
            if let Err(e) = ensure_ollama_running(&client, &default_model).await {
                eprintln!("Ollama Startup Error: {}", e);
                return Ok(());
            }
            if let Err(e) = ui::run_tui(client, default_model).await {
                eprintln!("TUI Error: {}", e);
            }
        }
        Commands::Init => {
            let agni_dir = std::path::Path::new(".agni");
            if agni_dir.exists() {
                println!("Agni is already initialized in this directory.");
            } else {
                std::fs::create_dir_all(agni_dir)?;
                std::fs::create_dir_all(agni_dir.join("knowledge"))?;
                
                let default_config = r#"[model]
name = "gemma:2b"
ollama_url = "http://localhost:11434"

[safety]
shell_approval = "ask"
file_write_approval = "ask"
max_turns = 20
max_tokens_per_turn = 4000

[memory]
history_turns = 5
session_db = ".agni/sessions.db"
knowledge_dir = ".agni/knowledge/"

[git]
auto_commit = true
commit_prefix = "agni: "
"#;
                std::fs::write(agni_dir.join("config.toml"), default_config)?;
                println!("Initialized Agni in this directory. Config created at .agni/config.toml");
            }
        }
        Commands::Config { show, get: _, set: _ } => {
            let config_path = std::path::Path::new(".agni/config.toml");
            if !config_path.exists() {
                println!("No .agni/config.toml found in current directory. Run `agni init` first.");
                return Ok(());
            }
            
            let content = std::fs::read_to_string(config_path)?;
            if show {
                println!("{}", content);
            } else {
                println!("Config management details will be wired up in Phase 3. Config contents:\n{}", content);
            }
        }
        Commands::Doctor => {
            println!("🔍 Diagnosing Agni System Environment...");
            let client = OllamaClient::new(default_url.clone(), default_model.clone());
            
            println!("1. Checking Ollama connection on {}...", default_url);
            match client.check_health().await {
                Ok(_) => {
                    println!("   ✅ Ollama is running!");
                }
                Err(e) => {
                    println!("   ❌ Ollama is NOT running or unreachable: {}", e);
                    println!("      Please start Ollama service on your machine.");
                }
            }

            println!("2. Checking available models in Ollama...");
            match client.list_models().await {
                Ok(models) => {
                    println!("   Available models: {:?}", models);
                    if models.iter().any(|m| m.contains(&default_model)) {
                        println!("   ✅ Model '{}' is installed!", default_model);
                    } else {
                        println!("   ⚠️ Model '{}' not found in local models.", default_model);
                        println!("      Please run `ollama pull {}` to download it.", default_model);
                    }
                }
                Err(e) => {
                    println!("   ❌ Failed to query Ollama models: {}", e);
                }
            }

            println!("3. Checking Git installation...");
            let git_check = std::process::Command::new("git").arg("--version").output();
            match git_check {
                Ok(out) => {
                    let version = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    println!("   ✅ Git is installed! ({})", version);
                }
                Err(_) => {
                    println!("   ⚠️ Git is NOT installed or not in PATH.");
                }
            }
        }
        Commands::History => {
            println!("History features will be implemented in Phase 3.");
        }
    }
    
    Ok(())
}

async fn ensure_ollama_running(client: &OllamaClient, model: &str) -> Result<(), String> {
    println!("🔥 Checking Ollama status...");
    if client.check_health().await.is_err() {
        println!("⚠️ Ollama is not running. Starting Ollama service...");
        
        let mut spawn_cmd = std::process::Command::new("ollama");
        spawn_cmd.arg("serve");
        
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            spawn_cmd.creation_flags(CREATE_NO_WINDOW);
        }
        
        match spawn_cmd.spawn() {
            Ok(_) => {
                println!("⏳ Spawning Ollama process. Waiting for service to start...");
                let mut success = false;
                for _ in 0..10 {
                    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                    if client.check_health().await.is_ok() {
                        success = true;
                        break;
                    }
                }
                if !success {
                    return Err("Failed to connect to Ollama after spawning the process.".to_string());
                }
                println!("✅ Ollama service started successfully!");
            }
            Err(e) => {
                return Err(format!("Could not launch Ollama. Is it installed and in PATH? Error: {}", e));
            }
        }
    } else {
        println!("✅ Ollama is running!");
    }

    println!("🔥 Checking if model '{}' is available...", model);
    match client.list_models().await {
        Ok(models) => {
            if !models.iter().any(|m| m.contains(model)) {
                println!("⚠️ Model '{}' is not installed. Pulling model now (this may take a few minutes)...", model);
                let status = std::process::Command::new("ollama")
                    .args(&["pull", model])
                    .status()
                    .map_err(|e| format!("Failed to run ollama pull: {}", e))?;
                
                if !status.success() {
                    return Err(format!("Ollama failed to pull model '{}'", model));
                }
                println!("✅ Model '{}' successfully pulled!", model);
            } else {
                println!("✅ Model '{}' is ready!", model);
            }
        }
        Err(e) => {
            return Err(format!("Failed to list models: {}", e));
        }
    }

    Ok(())
}
