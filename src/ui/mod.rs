use std::sync::Arc;
use std::io::{self, Write};
use colored::{Colorize, Color};
use rustyline::error::ReadlineError;

use crate::ollama::OllamaClient;
use crate::agent::AgentEvent;

pub mod input;
pub mod output;
pub mod theme;

// Custom TrueColor definitions matching the fire theme color palette
const COLOR_MAROON: Color = Color::TrueColor { r: 123, g: 24, b: 24 };
const COLOR_GOLD: Color = Color::TrueColor { r: 245, g: 158, b: 11 };
const COLOR_ORANGE: Color = Color::TrueColor { r: 234, g: 88, b: 12 };
const COLOR_CREAM: Color = Color::TrueColor { r: 245, g: 230, b: 211 };
const COLOR_ROSE: Color = Color::TrueColor { r: 168, g: 136, b: 122 };

pub async fn run_tui(ollama_client: Arc<OllamaClient>, model_name: String) -> Result<(), Box<dyn std::error::Error>> {
    // Print startup fire-themed banner
    print_banner(&model_name);

    // Initialize rustyline editor
    let mut rl = rustyline::DefaultEditor::new()?;
    let history_path = ".agni/history.txt";
    if let Err(_) = std::fs::create_dir_all(".agni") {}
    let _ = rl.load_history(history_path);

    // Initialize core Agent
    let mut registry = crate::tools::ToolRegistry::new();
    crate::tools::register_default_tools(&mut registry);
    let memory = crate::memory::MemoryManager::new(
        Some(".agni/sessions.db"),
        ".agni/knowledge/",
        8000,
    );
    let agent = Arc::new(tokio::sync::Mutex::new(crate::agent::Agent::new(
        ollama_client,
        registry,
        memory,
        20,
    )));

    loop {
        let prompt_color = "🔥 agni > ".color(COLOR_GOLD).bold().to_string();
        let readline = rl.readline(&prompt_color);

        match readline {
            Ok(line) => {
                let input = line.trim();
                if input.is_empty() {
                    continue;
                }
                let _ = rl.add_history_entry(input);
                let _ = rl.save_history(history_path);

                if input.starts_with('/') {
                    // Handle slash commands
                    if handle_slash_command(input, &agent).await {
                        break;
                    }
                    continue;
                }

                // Process standard message
                println!();
                println!("{}", "──────────────────────────── Thought Stream ────────────────────────────".color(COLOR_MAROON).dimmed());

                let mut last_tool_name = String::new();
                let agent_clone = agent.clone();
                let (event_tx, mut event_rx) = tokio::sync::mpsc::channel(100);

                let user_msg = input.to_string();
                let agent_handle = tokio::spawn(async move {
                    agent_clone.lock().await.run_turn(&user_msg, event_tx).await
                });

                while let Some(event) = event_rx.recv().await {
                    match event {
                        AgentEvent::Thought(chunk) => {
                            print!("{}", chunk.color(COLOR_CREAM));
                            let _ = io::stdout().flush();
                        }
                        AgentEvent::ToolCall { name, arguments } => {
                            last_tool_name = name.clone();
                            println!();
                            println!(
                                "🔧 {} {} with args: {}",
                                "Calling Tool:".color(COLOR_MAROON).bold(),
                                name.color(COLOR_GOLD).bold(),
                                arguments.color(COLOR_ROSE).dimmed()
                            );
                        }
                        AgentEvent::ToolSuccess(result) => {
                            println!(
                                "✅ {} completed successfully. Output length: {} chars",
                                last_tool_name.color(COLOR_GOLD).bold(),
                                result.len()
                            );
                            let preview = if result.len() > 120 {
                                format!("{}...", &result[..120].replace('\n', " "))
                            } else {
                                result.replace('\n', " ")
                            };
                            println!("   {}", preview.color(COLOR_ROSE).dimmed());
                        }
                        AgentEvent::ToolFailure(err) => {
                            println!(
                                "❌ {} failed: {}",
                                last_tool_name.color(Color::Red).bold(),
                                err.color(Color::Red)
                            );
                        }
                        AgentEvent::SubAgentSpawn(task) => {
                            println!(
                                "🤖 {} helper for task: {}",
                                "Spawning Sub-Agent".color(COLOR_ORANGE).bold(),
                                task.color(COLOR_CREAM)
                            );
                        }
                    }
                }

                println!();
                println!("{}", "────────────────────────────────────────────────────────────────────────".color(COLOR_MAROON).dimmed());
                println!();

                match agent_handle.await {
                    Ok(Ok(response)) => {
                        if !response.is_empty() {
                            println!("{}", "🔥 Response:".color(COLOR_GOLD).bold());
                            println!("{}", response.color(COLOR_CREAM));
                            println!();
                        }
                    }
                    Ok(Err(e)) => {
                        println!("❌ {} {}", "Agent Error:".color(Color::Red).bold(), e.color(Color::Red));
                        println!();
                    }
                    Err(e) => {
                        println!("❌ {} {}", "Task Join Error:".color(Color::Red).bold(), e);
                        println!();
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("\nSession interrupted. Goodbye! 🔥");
                break;
            }
            Err(ReadlineError::Eof) => {
                println!("\nSession ended. Goodbye! 🔥");
                break;
            }
            Err(err) => {
                println!("Error reading input: {:?}", err);
                break;
            }
        }
    }

    Ok(())
}

fn print_banner(model_name: &str) {
    let banner_lines = [
        "      (  (",
        "      )\\))(      (     (",
        "     ((_)()\\    ))\\   ))\\   (",
        "     (_()((_)  /((_) /((_)  )\\",
        "     |  |_| | (_))   (_))   ((_)",
        "     | .  | | / -_)  / -_)  (_-<",
        "     |_|\\_\\_| \\___|  \\___|  /__/",
    ];

    let colors = [
        Color::TrueColor { r: 123, g: 24, b: 24 },   // Maroon
        Color::TrueColor { r: 153, g: 27, b: 27 },   // Crimson
        Color::TrueColor { r: 234, g: 88, b: 12 },   // Ember Orange
        Color::TrueColor { r: 249, g: 115, b: 22 },  // Flame Orange
        Color::TrueColor { r: 245, g: 158, b: 11 },  // Saffron Gold
        Color::TrueColor { r: 251, g: 191, b: 36 },  // Bright Gold
        Color::TrueColor { r: 245, g: 158, b: 11 },  // Saffron Gold
    ];

    println!();
    for (i, line) in banner_lines.iter().enumerate() {
        println!("{}", line.color(colors[i]));
    }

    println!();
    println!(
        "🔥 {} v0.1.0 — Your local autonomous coding agent.",
        "Agni".color(COLOR_GOLD).bold()
    );
    println!(
        "🤖 Running local model: {}",
        model_name.color(COLOR_CREAM).italic()
    );
    println!(
        "💾 Memory systems loaded: {} and {}",
        "Working Memory".color(COLOR_ORANGE),
        "JSON Episodic Database".color(COLOR_ORANGE)
    );
    println!(
        "💡 Type {} to see available commands or {} to exit.",
        "/help".color(COLOR_GOLD).bold(),
        "/quit".color(COLOR_GOLD).bold()
    );
    println!();
}

async fn handle_slash_command(cmd_line: &str, agent: &Arc<tokio::sync::Mutex<crate::agent::Agent>>) -> bool {
    let parts: Vec<&str> = cmd_line.split_whitespace().collect();
    if parts.is_empty() {
        return false;
    }

    match parts[0] {
        "/help" => {
            println!();
            println!("🔥 {}", "Agni Command Center".color(COLOR_GOLD).bold());
            println!("{}", "=========================================================".color(COLOR_MAROON));
            println!("  {:14} - Show this help menu", "/help".color(COLOR_GOLD));
            println!("  {:14} - Clear active chat history & working memory", "/clear".color(COLOR_GOLD));
            println!("  {:14} - Inspect memory status (Working, Semantic, Episodic)", "/memory".color(COLOR_GOLD));
            println!("  {:14} - Show current active configuration settings", "/config".color(COLOR_GOLD));
            println!("  {:14} - List available skills loaded in `.agni/skills/`", "/skills".color(COLOR_GOLD));
            println!("  {:14} - List available workflows in `.agni/workflows/`", "/workflows".color(COLOR_GOLD));
            println!("  {:14} - List connected Model Context Protocol (MCP) servers", "/mcp".color(COLOR_GOLD));
            println!("  {:14} - List active sub-agents and orchestration state", "/agents".color(COLOR_GOLD));
            println!("  {:14} - Show scheduled cron jobs and timers", "/cron".color(COLOR_GOLD));
            println!("  {:14} - Exit this session", "/quit or /exit".color(COLOR_GOLD));
            println!("{}", "=========================================================".color(COLOR_MAROON));
            println!();
        }
        "/clear" => {
            agent.lock().await.memory.working.clear();
            println!();
            println!("🧹 {}", "Active session and working memory cleared.".color(COLOR_ORANGE));
            println!();
        }
        "/memory" => {
            let agent_lock = agent.lock().await;
            let wm_msgs = agent_lock.memory.working.messages.len();
            let wm_chars = agent_lock.memory.working.total_chars();
            let wm_max = agent_lock.memory.working.max_chars;

            println!();
            println!("🧠 {}", "Memory System Status".color(COLOR_GOLD).bold());
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!("1. {} Memory:", "Working".bold());
            println!("   - Current messages in context: {}", wm_msgs.to_string().color(COLOR_CREAM));
            println!("   - Total active characters: {} / {} max", wm_chars.to_string().color(COLOR_CREAM), wm_max.to_string().color(COLOR_CREAM));

            println!("2. {} Memory:", "Semantic (Knowledge Base)".bold());
            let knowledge_dir = std::path::Path::new(".agni/knowledge");
            let file_count = if knowledge_dir.exists() {
                std::fs::read_dir(knowledge_dir)
                    .map(|d| d.filter_map(|e| e.ok()).count())
                    .unwrap_or(0)
            } else {
                0
            };
            println!("   - Knowledge storage path: {}", ".agni/knowledge/".color(COLOR_CREAM));
            println!("   - Custom rules / memory files: {}", file_count.to_string().color(COLOR_CREAM));

            println!("3. {} Memory:", "Episodic (Sessions)".bold());
            let session_path = std::path::Path::new(".agni/sessions.db");
            println!("   - Session DB status: {}", if session_path.exists() { "Active (sessions.db)".color(COLOR_GOLD) } else { "JSON Sessions".color(COLOR_GOLD) });
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!();
        }
        "/config" => {
            println!();
            println!("⚙️ {}", "System Configuration".color(COLOR_GOLD).bold());
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            let config_path = std::path::Path::new(".agni/config.toml");
            if config_path.exists() {
                if let Ok(content) = std::fs::read_to_string(config_path) {
                    println!("{}", content.color(COLOR_CREAM));
                } else {
                    println!("Failed to read .agni/config.toml");
                }
            } else {
                println!("No .agni/config.toml found. Running on default parameters:");
                println!("   Model: {}", "gemma:2b".color(COLOR_CREAM));
                println!("   Ollama Endpoint: {}", "http://localhost:11434".color(COLOR_CREAM));
                println!("   Safety approvals: {}", "Human-in-the-loop (ask)".color(COLOR_ORANGE));
            }
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!();
        }
        "/skills" => {
            println!();
            println!("🔥 {}", "Available Skills".color(COLOR_GOLD).bold());
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            let skills_dir = std::path::Path::new(".agni/skills");
            let mut found = false;
            if let Ok(entries) = std::fs::read_dir(skills_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    if entry.path().extension().map_or(false, |ext| ext == "md") {
                        if let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) {
                            println!("   • {}", stem.color(COLOR_CREAM));
                            found = true;
                        }
                    }
                }
            }
            if !found {
                println!("   No skills loaded in `.agni/skills/`.");
            }
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!();
        }
        "/workflows" => {
            println!();
            println!("📋 {}", "Available Workflows".color(COLOR_GOLD).bold());
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            let workflows_dir = std::path::Path::new(".agni/workflows");
            let mut found = false;
            if let Ok(entries) = std::fs::read_dir(workflows_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    if entry.path().extension().map_or(false, |ext| ext == "yaml" || ext == "yml") {
                        if let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) {
                            println!("   • {}", stem.color(COLOR_CREAM));
                            found = true;
                        }
                    }
                }
            }
            if !found {
                println!("   No workflows loaded in `.agni/workflows/`.");
            }
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!();
        }
        "/mcp" => {
            println!();
            println!("🔌 {}", "Model Context Protocol (MCP) Servers".color(COLOR_GOLD).bold());
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!("   Active Servers: {}", "0".color(COLOR_CREAM));
            println!("   Tools Registered: {}", "0".color(COLOR_CREAM));
            println!("   MCP connections can be configured in your .agni/config.toml.");
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!();
        }
        "/agents" => {
            println!();
            println!("🤖 {}", "Sub-Agent Statuses".color(COLOR_GOLD).bold());
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!("   Active Sub-Agents: {}", "0".color(COLOR_CREAM));
            println!("   Status: {}", "Ready".color(COLOR_GOLD));
            println!("   Sub-agents will be dynamically spawned when executing workflows or multi-agent tasks.");
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!();
        }
        "/cron" | "/schedule" => {
            println!();
            println!("⏰ {}", "Scheduled Cron Tasks & Timers".color(COLOR_GOLD).bold());
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!("   Active Schedules: {}", "0".color(COLOR_CREAM));
            println!("   Cron Daemon status: {}", "Sleeping".color(COLOR_ROSE));
            println!("{}", "---------------------------------------------------------".color(COLOR_MAROON));
            println!();
        }
        "/quit" | "/exit" => {
            println!("\nSession terminated. Goodbye! 🔥");
            return true;
        }
        _ => {
            println!();
            println!("⚠️ {} Unknown command. Type {} for available commands.", "Warning:".color(Color::Yellow), "/help".bold());
            println!();
        }
    }

    false
}
