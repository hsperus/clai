# CLAI - Command Line AI

A beautiful terminal-based AI chat interface powered by Ollama. Chat with local LLMs directly from your terminal with a modern TUI experience.

![CLAI Screenshot](assets/screenshot.png)

## Features

- **Beautiful TUI** - Gradient colors, animations, and a clean interface
- **Local AI** - Uses Ollama for fully private, local AI models
- **Chat History** - All conversations are saved and can be resumed
- **Model Manager** - Download, switch, and delete models easily
- **Fast** - Built with Rust for maximum performance
- **Private** - Everything runs locally, no data leaves your machine

## Screenshots

| Home Screen | Chat | Model Manager |
|-------------|------|---------------|
| ![Home](assets/home.png) | ![Chat](assets/chat.png) | ![Models](assets/models.png) |

## Installation

### Prerequisites

- [Rust](https://rustup.rs/) (1.70 or later)
- [Ollama](https://ollama.com/) (will be installed automatically if not present)

### Build from source

```bash
git clone https://github.com/hesperus/clai.git
cd clai
cargo build --release
```

The binary will be at `target/release/clai`

### Run

```bash
cargo run --release
```

Or after building:

```bash
./target/release/clai
```

## Usage

### Keyboard Shortcuts

#### Home Screen
| Key | Action |
|-----|--------|
| `1` | New Chat |
| `2` | Model Manager |
| `3` | Chat History |
| `4` | Settings |
| `q` | Quit |

#### Chat Screen
| Key | Action |
|-----|--------|
| `Enter` | Send message |
| `Tab` | Switch model |
| `Up/Down` | Scroll chat |
| `Esc` | Back to menu |

#### Model Manager
| Key | Action |
|-----|--------|
| `Tab` | Toggle Installed/Recommended |
| `Enter` | Select model / Download |
| `d` | Delete model |
| `p` | Pull custom model |
| `s` | Start Ollama server |
| `i` | Install Ollama |

## Recommended Models

| Model | Size | Description |
|-------|------|-------------|
| `llama3.2:1b` | ~1GB | Fast, lightweight |
| `llama3.2:3b` | ~2GB | Balanced |
| `qwen2.5:3b` | ~2GB | Great for coding |
| `gemma2:2b` | ~1.5GB | Google's model |
| `phi3:mini` | ~2GB | Microsoft's model |

## Configuration

Data is stored in:
- **Linux**: `~/.local/share/clai/`
- **macOS**: `~/Library/Application Support/clai/`
- **Windows**: `%APPDATA%\clai\`

## Tech Stack

- **Rust** - Systems programming language
- **Ratatui** - Terminal UI framework
- **Tokio** - Async runtime
- **SQLite** - Local database
- **Ollama** - Local LLM backend

## Credits

**Developer**: Omer Tarik Yilmaz  
**Nickname**: hsperus  
**Email**: otarikyilmaz@gmail.com

## License

MIT License - See [LICENSE](LICENSE) for details.
