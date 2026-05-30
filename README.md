# 🔥 Agni

[![Rust Version](https://img.shields.io/badge/rust-2024-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Local-First](https://img.shields.io/badge/Local--First-Ollama-blue.svg)](https://ollama.com/)

**Agni** is a local-first, CLI-native autonomous AI coding agent written in Rust, powered by local LLMs (like `gemma:2b` or `codegemma:2b`) running via Ollama. It combines a highly responsive Terminal User Interface (TUI) with a tiered memory subsystem and a metacognitive L2 loop monitor to execute multi-turn reasoning and tool use securely on your local environment.

> [!NOTE]
> *Agni* translates to "fire" in Sanskrit, symbolizing the transformative energy of code generation and execution.

---

## 🚀 Key Features

*   **💻 CLI-Native Terminal Interface**: Beautiful interactive chat UI built with [ratatui](https://github.com/ratatui/ratatui) and [crossterm](https://github.com/crossterm-rs/crossterm). Provides real-time updates for thoughts, tool calls, and execution results.
*   **🔒 Local-First Security**: By default, it operates against a local Ollama instance (`http://localhost:11434`), keeping all code, files, and intellectual property entirely on your machine.
*   **🧠 Metacognitive L2 Layer (Self-Awareness)**:
    *   **Stuck/Loop Detection**: Computes SHA-256 hashes of tool arguments to detect repetitive loops and inject self-correction prompts.
    *   **Failure Circuit Breakers**: Automatically halts execution if too many consecutive tool failures occur, preventing runaway resources or infinite loops.
    *   **Turn Budgets**: Restricts maximum turns per prompt execution to control token expenditure and time.
*   **💾 Tiered Memory OS**:
    *   **Working Memory**: Token-budgeted sliding message window.
    *   **Episodic Memory**: SQL database (SQLite) for past sessions and history.
    *   **Semantic Memory**: Markdown-based knowledge base and compile-time rules (e.g., custom instructions in `.agni/knowledge/` and `AGENTS.md`).
*   **🔌 Extensive Tool Registry (The Hands)**: Safe sandboxed filesystem operations (read, write, edit, list directory), git integration (status, diff, commit, log), shell executor with interactive approval gates, and web search/fetch support.

---

## 🏗️ System Architecture

Agni is structured as an **Agent-Harness Loop** where the model's core cognitive reasoning is reinforced by robust runtime safety rails. The architecture is split into five layers:

### 1. High-Level Architecture Block Diagram

This diagram displays the hierarchical structure of Agni, from the user-facing Terminal interface down to the local inference layer.

```mermaid
graph TD
    subgraph UI [CLI / User Interface Layer]
        A[Agni TUI - Ratatui / Crossterm] -->|User Input / Commands| B[Agent Loop Runner]
        B -->|Event Stream: Thoughts, Tool Calls, Success/Failure| A
    end

    subgraph L2 [L2: Metacognitive Monitor]
        B <-->|Monitor Turns / Failures| C[MetaMonitor]
        C -->|Action Fingerprint Hash| D[Stuck / Loop Detector]
        C -->|Consecutive Failures| E[Circuit Breaker]
    end

    subgraph L1 [L1: Cognitive Engine]
        B <-->|Run Turn / Generate Thoughts| F[ReAct Loop Controller]
        F <-->|Assemble Context| G[Context Assembler]
        F <-->|State & Prompts| H[(Tiered Memory OS)]
        subgraph Memory [Memory Subsystem]
            H1[(Working Memory: RAM Buffer)]
            H2[(Episodic Memory: SQLite Db)]
            H3[(Semantic Memory: Config/Wiki)]
        end
    end

    subgraph L0 [L0: Environment & Tool Harness]
        F -->|JSON Tool Request| I[Tool Registry]
        I -->|Execute| J[Tool Executable]
        subgraph Tools [Available Tools]
            J1[Filesystem: read, write, edit, ls]
            J2[Shell: command runner]
            J3[Git: status, diff, commit, log]
            J4[Web: search, fetch URL]
            J5[Memory: read/write memory files]
        end
    end

    subgraph INF [Inference Layer]
        F <-->|HTTP Chat Stream| K[Ollama API Client]
        K <-->|Local Model inference| L[Local LLM: gemma:2b / codegemma]
    end
```

---

### 2. Turn Execution & Reasoning Loop Flow

This diagram illustrates how Agni processes a single user command through its internal ReAct loop, integrating context assembly, stuck-detection checks, tool execution, and loop feedback.

```mermaid
sequenceDiagram
    autonumber
    actor User as Developer / User
    participant UI as Ratatui TUI / CLI
    participant Agent as Agent (ReAct Loop)
    participant Monitor as L2 Metacognitive Monitor
    participant Memory as Tiered Memory OS
    participant LLM as Ollama (Local Model)
    participant Tools as Tool Registry

    User->>UI: Submit request or prompt
    UI->>Agent: Initiate turn (run_turn)
    Agent->>Memory: Append user message to Working Memory
    loop ReAct Execution Turn
        Agent->>Monitor: Check turn budget & error limits
        alt Limit Exceeded (Circuit Broken / Max Turns)
            Monitor-->>Agent: Interrupt execution
            Agent-->>UI: Output Error / Failure State
        else Limits OK
            Agent->>Memory: Fetch context (Working, Episodic, Semantic)
            Memory-->>Agent: Compiled System Prompt & Messages
            Agent->>LLM: Stream chat prompt (gemma:2b)
            LLM-->>Agent: Text Response (Thought / Tool JSON)
            Agent->>UI: Send Thought/Thought Stream
            alt Has Tool Call?
                Agent->>Monitor: Record & Fingerprint Action (sha256 hash)
                alt Action repeated (Stuck Loop Detected)
                    Monitor-->>Agent: Loop detected warning
                    Agent->>Memory: Inject System Loop-Breaker Instruction
                    Agent->>UI: Notify Loop Intervention
                    note over Agent: Continue ReAct Loop (Backtrack)
                else No loop detected
                    Agent->>Tools: Execute requested Tool (with parameters)
                    alt Tool Execution Success
                        Tools-->>Agent: Ok(Output Data)
                        Agent->>Monitor: Record Success (reset consecutive errors)
                        Agent->>Memory: Add system event: Tool Success
                    else Tool Execution Error
                        Tools-->>Agent: Err(Error Details)
                        Agent->>Monitor: Record Error (increment consecutive errors)
                        Agent->>Memory: Add system event: Tool Error
                    end
                end
            else No Tool Call / Final Response
                Agent->>Memory: Add final assistant response
                Agent-->>UI: Return final text response
                note over Agent: Exit Loop
            end
        end
    end
    UI->>User: Display final response
```

---

## 🛠️ Prerequisites

1.  **Rust Toolchain**: Install Rustup (stable channel, 2024 edition).
    ```bash
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
    ```
2.  **Ollama**: Install [Ollama](https://ollama.com/) locally and download the default model:
    ```bash
    ollama run gemma:2b
    ```
3.  **Git**: Ensure Git is installed and available in your environment path.

---

## ⚡ Getting Started

### Installation & Compilation

Clone the repository and build in release mode:

```bash
git clone git@github.com:jeel1566/Agni.git
cd Agni
cargo build --release
```

### CLI Command List

The compiled executable can be run via:

*   **Initialize Agni** in your active directory:
    ```bash
    cargo run -- init
    ```
    This generates a local configuration directory `.agni/` containing config and knowledge base configurations.

*   **Interactive TUI Session**:
    ```bash
    cargo run -- chat
    ```
    Launches the full Terminal User Interface where you can prompt Agni to write, edit, and review code.

*   **System Diagnostics**:
    ```bash
    cargo run -- doctor
    ```
    Analyzes the local environment, checking Ollama connectivity, model availability, and Git availability.

*   **Show Configuration**:
    ```bash
    cargo run -- config --show
    ```
    Displays the active model configurations, safety gates, and storage settings.

---

## ⚙️ Configuration (.agni/config.toml)

Initialize creates a `.agni/config.toml` that controls safety levels, memory settings, and inference targets:

```toml
[model]
name = "gemma:2b"
ollama_url = "http://localhost:11434"

[safety]
shell_approval = "ask"          # ask | auto | deny
file_write_approval = "ask"     # ask | auto | deny
max_turns = 20                  # Maximum loop steps per turn
max_tokens_per_turn = 4000

[memory]
history_turns = 5
session_db = ".agni/sessions.db"
knowledge_dir = ".agni/knowledge/"

[git]
auto_commit = true
commit_prefix = "agni: "
```

---

## 📝 License

Distributed under the MIT License. See [LICENSE](LICENSE) for more information.
