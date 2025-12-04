use anyhow::Result;
use crossterm::event::KeyCode;
use tokio::sync::mpsc;

use crate::db::Database;
use crate::ollama::OllamaClient;
use super::screens::Screen;

pub enum AppResult {
    Continue,
    Quit,
}

pub struct App {
    pub current_screen: Screen,
    pub db: Database,
    pub ollama: OllamaClient,
    
    // Home screen state
    pub home_selected: usize,
    
    // Models screen state
    pub models: Vec<String>,
    pub models_selected: usize,
    #[allow(dead_code)]
    pub model_loading: bool,
    #[allow(dead_code)]
    pub pull_progress: Option<(String, f64)>,
    pub pull_mode: bool,           // true when in pull input mode
    pub pull_input: String,        // for typing model name
    pub recommended_models: Vec<RecommendedModel>,
    pub recommended_selected: usize,
    pub show_recommended: bool,    // toggle between installed and recommended
    pub pull_status: Option<String>, // status message for pull operation
    pub ollama_running: bool,      // whether Ollama server is running
    pub ollama_installed: bool,    // whether Ollama is installed on system
    pub download_popup: Option<DownloadProgress>, // download progress popup
    pub download_receiver: Option<mpsc::Receiver<DownloadProgress>>, // for background download updates
    
    // Confirmation dialog state
    pub confirm_dialog: Option<ConfirmDialog>,
    
    // Chat state
    pub current_model: Option<String>,
    pub current_conversation_id: Option<i64>,
    pub messages: Vec<ChatMessage>,
    pub input: String,
    pub is_generating: bool,
    pub chat_scroll: usize,        // manual scroll offset for chat
    pub animation_tick: usize,     // for loading animation
    pub model_selector_open: bool, // model switcher popup
    pub model_selector_index: usize,
    #[allow(dead_code)]
    pub pending_response: bool,    // waiting for AI response
    
    // History state
    pub conversations: Vec<ConversationSummary>,
    pub history_selected: usize,
    
    // Settings state
    pub settings_selected: usize,
    pub clipboard_message: Option<String>, // for showing "copied" message
    
    // Stats
    pub total_chats: usize,
}

#[derive(Clone)]
pub struct DownloadProgress {
    pub model_name: String,
    pub status: String,
    pub completed: u64,
    pub total: u64,
}

#[derive(Clone)]
pub enum ConfirmAction {
    DeleteModel(String),
    DeleteConversation(i64),
    InstallOllama,
    PullModel(String),
}

#[derive(Clone)]
pub struct ConfirmDialog {
    pub message: String,
    pub action: ConfirmAction,
}

#[derive(Clone)]
pub struct RecommendedModel {
    pub name: &'static str,
    pub size: &'static str,
    pub description: &'static str,
    pub ram_required: &'static str,
}

#[derive(Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Clone)]
pub struct ConversationSummary {
    pub id: i64,
    pub title: String,
    pub model: String,
    pub updated_at: String,
    pub message_count: usize,
}

impl App {
    pub async fn new() -> Result<Self> {
        let db = Database::new()?;
        let ollama = OllamaClient::new();
        
        // Load initial data
        let models = ollama.list_models().await.unwrap_or_default();
        let conversations = db.list_conversations()?;
        let total_chats = conversations.len();
        let current_model = db.get_setting("default_model")?.or_else(|| models.first().cloned());
        
        // Recommended models for low-spec PCs
        let recommended_models = vec![
            RecommendedModel {
                name: "tinyllama",
                size: "637MB",
                description: "Tiny but capable, great for low-end PCs",
                ram_required: "2GB",
            },
            RecommendedModel {
                name: "phi3:mini",
                size: "2.3GB",
                description: "Microsoft's efficient small model",
                ram_required: "4GB",
            },
            RecommendedModel {
                name: "gemma2:2b",
                size: "1.6GB",
                description: "Google's lightweight model",
                ram_required: "4GB",
            },
            RecommendedModel {
                name: "qwen2.5:1.5b",
                size: "986MB",
                description: "Alibaba's compact model",
                ram_required: "3GB",
            },
            RecommendedModel {
                name: "llama3.2:1b",
                size: "1.3GB",
                description: "Meta's smallest Llama",
                ram_required: "3GB",
            },
            RecommendedModel {
                name: "llama3.2:3b",
                size: "2.0GB",
                description: "Good balance of size/quality",
                ram_required: "4GB",
            },
            RecommendedModel {
                name: "deepseek-r1:1.5b",
                size: "1.1GB",
                description: "DeepSeek's reasoning model",
                ram_required: "3GB",
            },
            RecommendedModel {
                name: "smollm2:135m",
                size: "92MB",
                description: "Ultra-tiny, runs anywhere",
                ram_required: "1GB",
            },
        ];
        
        // Check if Ollama is installed and running
        let ollama_installed = crate::ollama::OllamaClient::is_installed();
        let ollama_running = ollama.is_running().await;
        
        Ok(Self {
            current_screen: Screen::Home,
            db,
            ollama,
            home_selected: 0,
            models,
            models_selected: 0,
            model_loading: false,
            pull_progress: None,
            pull_mode: false,
            pull_input: String::new(),
            recommended_models,
            recommended_selected: 0,
            show_recommended: false,
            pull_status: None,
            ollama_running,
            ollama_installed,
            confirm_dialog: None,
            download_popup: None,
            download_receiver: None,
            current_model,
            current_conversation_id: None,
            messages: Vec::new(),
            input: String::new(),
            is_generating: false,
            chat_scroll: 0,
            animation_tick: 0,
            model_selector_open: false,
            model_selector_index: 0,
            pending_response: false,
            conversations,
            history_selected: 0,
            settings_selected: 0,
            clipboard_message: None,
            total_chats,
        })
    }

    pub async fn handle_key(&mut self, key: KeyCode) -> Result<AppResult> {
        // Handle confirmation dialog first if active
        // Handle download popup if active (can close with Enter/Esc when done)
        if let Some(popup) = &self.download_popup {
            if popup.status.contains("complete") || popup.status.contains("Error") {
                if matches!(key, KeyCode::Enter | KeyCode::Esc) {
                    self.download_popup = None;
                    return Ok(AppResult::Continue);
                }
            }
            // Don't allow other actions while downloading
            return Ok(AppResult::Continue);
        }
        
        if let Some(dialog) = self.confirm_dialog.clone() {
            match key {
                KeyCode::Char('y') | KeyCode::Char('Y') => {
                    self.confirm_dialog = None;
                    self.execute_confirmed_action(dialog.action).await?;
                }
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                    self.confirm_dialog = None;
                    self.pull_status = Some("Cancelled".to_string());
                }
                _ => {}
            }
            return Ok(AppResult::Continue);
        }
        
        match self.current_screen {
            Screen::Home => self.handle_home_key(key).await,
            Screen::Chat => self.handle_chat_key(key).await,
            Screen::Models => self.handle_models_key(key).await,
            Screen::History => self.handle_history_key(key).await,
            Screen::Settings => self.handle_settings_key(key).await,
        }
    }
    
    async fn execute_confirmed_action(&mut self, action: ConfirmAction) -> Result<()> {
        match action {
            ConfirmAction::DeleteModel(model) => {
                self.pull_status = Some(format!("Deleting {}...", model));
                let _ = self.ollama.delete_model(&model).await;
                self.refresh_models().await?;
                self.pull_status = Some(format!("Deleted {}", model));
            }
            ConfirmAction::DeleteConversation(id) => {
                self.db.delete_conversation(id)?;
                self.load_conversations()?;
                self.pull_status = Some("Conversation deleted".to_string());
            }
            ConfirmAction::InstallOllama => {
                self.pull_status = Some("Installing Ollama... (this may take a minute)".to_string());
                match crate::ollama::OllamaClient::install_ollama().await {
                    Ok(_) => {
                        self.ollama_installed = true;
                        self.pull_status = Some("Ollama installed! Press 's' to start.".to_string());
                    }
                    Err(e) => {
                        self.pull_status = Some(format!("Install failed: {}", e));
                    }
                }
            }
            ConfirmAction::PullModel(model) => {
                // Create channel for progress updates
                let (tx, rx) = mpsc::channel::<DownloadProgress>(10);
                self.download_receiver = Some(rx);
                
                // Show download popup immediately
                self.download_popup = Some(DownloadProgress {
                    model_name: model.clone(),
                    status: "Connecting to Ollama...".to_string(),
                    completed: 0,
                    total: 0,
                });
                
                // Spawn background task for download
                let model_name = model.clone();
                let base_url = "http://localhost:11434".to_string();
                
                tokio::spawn(async move {
                    let client = reqwest::Client::new();
                    let url = format!("{}/api/pull", base_url);
                    
                    // Send starting status
                    let _ = tx.send(DownloadProgress {
                        model_name: model_name.clone(),
                        status: "Downloading...".to_string(),
                        completed: 0,
                        total: 100,
                    }).await;
                    
                    let request_body = serde_json::json!({
                        "name": model_name,
                        "stream": false
                    });
                    
                    let result = client
                        .post(&url)
                        .json(&request_body)
                        .timeout(std::time::Duration::from_secs(600))
                        .send()
                        .await;
                    
                    match result {
                        Ok(response) => {
                            if response.status().is_success() {
                                let _ = tx.send(DownloadProgress {
                                    model_name: model_name.clone(),
                                    status: "Download complete!".to_string(),
                                    completed: 100,
                                    total: 100,
                                }).await;
                            } else {
                                let _ = tx.send(DownloadProgress {
                                    model_name: model_name.clone(),
                                    status: format!("Error: HTTP {}", response.status()),
                                    completed: 0,
                                    total: 0,
                                }).await;
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(DownloadProgress {
                                model_name: model_name.clone(),
                                status: format!("Error: {}", e),
                                completed: 0,
                                total: 0,
                            }).await;
                        }
                    }
                });
            }
        }
        Ok(())
    }

    async fn handle_home_key(&mut self, key: KeyCode) -> Result<AppResult> {
        match key {
            KeyCode::Char('q') | KeyCode::Char('Q') => Ok(AppResult::Quit),
            KeyCode::Char('1') => {
                if self.current_model.is_none() {
                    self.pull_status = Some("Please select a model first!".to_string());
                    self.refresh_models().await?;
                    self.current_screen = Screen::Models;
                } else {
                    self.start_new_chat().await?;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Char('2') => {
                self.load_conversations()?;
                self.current_screen = Screen::History;
                Ok(AppResult::Continue)
            }
            KeyCode::Char('3') => {
                self.refresh_models().await?;
                self.current_screen = Screen::Models;
                Ok(AppResult::Continue)
            }
            KeyCode::Char('4') => {
                self.current_screen = Screen::Settings;
                Ok(AppResult::Continue)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.home_selected > 0 {
                    self.home_selected -= 1;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.home_selected < 4 {
                    self.home_selected += 1;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Enter => {
                match self.home_selected {
                    0 => {
                        if self.current_model.is_none() {
                            self.pull_status = Some("Please select a model first!".to_string());
                            self.refresh_models().await?;
                            self.current_screen = Screen::Models;
                        } else {
                            self.start_new_chat().await?;
                        }
                    }
                    1 => {
                        self.load_conversations()?;
                        self.current_screen = Screen::History;
                    }
                    2 => {
                        self.refresh_models().await?;
                        self.current_screen = Screen::Models;
                    }
                    3 => self.current_screen = Screen::Settings,
                    4 => return Ok(AppResult::Quit),
                    _ => {}
                }
                Ok(AppResult::Continue)
            }
            _ => Ok(AppResult::Continue),
        }
    }

    async fn handle_chat_key(&mut self, key: KeyCode) -> Result<AppResult> {
        if self.is_generating {
            // Only allow escape while generating
            if matches!(key, KeyCode::Esc) {
                self.is_generating = false;
            }
            return Ok(AppResult::Continue);
        }
        
        // Handle model selector popup if open
        if self.model_selector_open {
            match key {
                KeyCode::Esc => {
                    self.model_selector_open = false;
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    if self.model_selector_index > 0 {
                        self.model_selector_index -= 1;
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    if self.model_selector_index < self.models.len().saturating_sub(1) {
                        self.model_selector_index += 1;
                    }
                }
                KeyCode::Enter => {
                    if let Some(model) = self.models.get(self.model_selector_index) {
                        self.current_model = Some(model.clone());
                        let _ = self.db.set_setting("default_model", model);
                    }
                    self.model_selector_open = false;
                }
                _ => {}
            }
            return Ok(AppResult::Continue);
        }

        match key {
            KeyCode::Esc => {
                self.current_screen = Screen::Home;
                Ok(AppResult::Continue)
            }
            KeyCode::Tab => {
                // Open model selector
                if !self.models.is_empty() {
                    self.model_selector_open = true;
                    // Set current model as selected
                    if let Some(current) = &self.current_model {
                        self.model_selector_index = self.models.iter()
                            .position(|m| m == current)
                            .unwrap_or(0);
                    }
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Enter => {
                if !self.input.is_empty() {
                    self.chat_scroll = 0; // Reset scroll to bottom on new message
                    self.send_message().await?;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Up => {
                self.chat_scroll = self.chat_scroll.saturating_add(1);
                Ok(AppResult::Continue)
            }
            KeyCode::Down => {
                self.chat_scroll = self.chat_scroll.saturating_sub(1);
                Ok(AppResult::Continue)
            }
            KeyCode::Char(c) => {
                self.input.push(c);
                Ok(AppResult::Continue)
            }
            KeyCode::Backspace => {
                self.input.pop();
                Ok(AppResult::Continue)
            }
            _ => Ok(AppResult::Continue),
        }
    }

    async fn handle_models_key(&mut self, key: KeyCode) -> Result<AppResult> {
        // Handle pull mode input
        if self.pull_mode {
            match key {
                KeyCode::Esc => {
                    self.pull_mode = false;
                    self.pull_input.clear();
                    self.pull_status = None;
                }
                KeyCode::Enter => {
                    if !self.pull_input.is_empty() {
                        let model_name = self.pull_input.clone();
                        self.pull_input.clear();
                        self.pull_mode = false;
                        
                        if !self.ollama_running {
                            self.pull_status = Some("Start Ollama first (press 's')".to_string());
                        } else {
                            self.confirm_dialog = Some(ConfirmDialog {
                                message: format!("Download '{}'? This may take a while. (y/n)", model_name),
                                action: ConfirmAction::PullModel(model_name),
                            });
                        }
                    }
                }
                KeyCode::Char(c) => {
                    self.pull_input.push(c);
                }
                KeyCode::Backspace => {
                    self.pull_input.pop();
                }
                _ => {}
            }
            return Ok(AppResult::Continue);
        }

        match key {
            KeyCode::Esc => {
                self.pull_status = None;
                self.current_screen = Screen::Home;
                Ok(AppResult::Continue)
            }
            KeyCode::Tab => {
                // Toggle between installed and recommended
                self.show_recommended = !self.show_recommended;
                Ok(AppResult::Continue)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.show_recommended {
                    if self.recommended_selected > 0 {
                        self.recommended_selected -= 1;
                    }
                } else {
                    if self.models_selected > 0 {
                        self.models_selected -= 1;
                    }
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.show_recommended {
                    if self.recommended_selected < self.recommended_models.len().saturating_sub(1) {
                        self.recommended_selected += 1;
                    }
                } else {
                    if self.models_selected < self.models.len().saturating_sub(1) {
                        self.models_selected += 1;
                    }
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Enter => {
                if self.show_recommended {
                    // Pull the selected recommended model - use confirm dialog
                    if let Some(model) = self.recommended_models.get(self.recommended_selected) {
                        // Check if model is already installed
                        let model_name = model.name.to_string();
                        let is_installed = self.models.iter().any(|m| m.starts_with(&model_name.split(':').next().unwrap_or(&model_name)));
                        
                        if is_installed {
                            self.pull_status = Some(format!("Model '{}' is already installed!", model.name));
                        } else if !self.ollama_running {
                            self.pull_status = Some("Start Ollama first (press 's')".to_string());
                        } else {
                            self.confirm_dialog = Some(ConfirmDialog {
                                message: format!("Download '{}'? This may take a while. (y/n)", model.name),
                                action: ConfirmAction::PullModel(model.name.to_string()),
                            });
                        }
                    }
                } else {
                    // Select installed model as active
                    if let Some(model) = self.models.get(self.models_selected) {
                        self.current_model = Some(model.clone());
                        self.db.set_setting("default_model", model)?;
                        self.pull_status = Some(format!("Active model: {}", model));
                    }
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                if !self.show_recommended {
                    if let Some(model) = self.models.get(self.models_selected).cloned() {
                        self.confirm_dialog = Some(ConfirmDialog {
                            message: format!("Delete model '{}'? (y/n)", model),
                            action: ConfirmAction::DeleteModel(model),
                        });
                    }
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Char('p') => {
                // Enter pull mode for custom model name
                self.pull_mode = true;
                self.pull_input.clear();
                self.pull_status = Some("Type model name (e.g., llama3.2:3b)".to_string());
                Ok(AppResult::Continue)
            }
            KeyCode::Char('s') => {
                // Start Ollama server - check if installed first
                if !self.ollama_installed {
                    self.confirm_dialog = Some(ConfirmDialog {
                        message: "Ollama not installed. Install now? (y/n)".to_string(),
                        action: ConfirmAction::InstallOllama,
                    });
                } else if !self.ollama_running {
                    self.pull_status = Some("Starting Ollama server...".to_string());
                    match crate::ollama::OllamaClient::start_server() {
                        Ok(_) => {
                            // Wait a bit for server to start
                            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                            self.ollama_running = self.ollama.is_running().await;
                            if self.ollama_running {
                                self.pull_status = Some("Ollama server started!".to_string());
                                self.refresh_models().await?;
                            } else {
                                self.pull_status = Some("Ollama starting... press 'r' to refresh".to_string());
                            }
                        }
                        Err(e) => {
                            self.pull_status = Some(format!("Failed to start: {}", e));
                        }
                    }
                } else {
                    self.pull_status = Some("Ollama is already running".to_string());
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Char('r') => {
                self.pull_status = Some("Refreshing...".to_string());
                self.ollama_running = self.ollama.is_running().await;
                self.refresh_models().await?;
                let status = if self.ollama_running { "Online" } else { "Offline" };
                self.pull_status = Some(format!("Refreshed. Ollama: {}", status));
                Ok(AppResult::Continue)
            }
            _ => Ok(AppResult::Continue),
        }
    }

    async fn handle_history_key(&mut self, key: KeyCode) -> Result<AppResult> {
        match key {
            KeyCode::Esc => {
                self.current_screen = Screen::Home;
                Ok(AppResult::Continue)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.history_selected > 0 {
                    self.history_selected -= 1;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.history_selected < self.conversations.len().saturating_sub(1) {
                    self.history_selected += 1;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Enter => {
                if let Some(conv) = self.conversations.get(self.history_selected) {
                    self.resume_conversation(conv.id).await?;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                if let Some(conv) = self.conversations.get(self.history_selected).cloned() {
                    self.confirm_dialog = Some(ConfirmDialog {
                        message: format!("Delete conversation '{}'? (y/n)", conv.title),
                        action: ConfirmAction::DeleteConversation(conv.id),
                    });
                }
                Ok(AppResult::Continue)
            }
            _ => Ok(AppResult::Continue),
        }
    }

    async fn handle_settings_key(&mut self, key: KeyCode) -> Result<AppResult> {
        // Clear clipboard message after any key
        self.clipboard_message = None;
        
        match key {
            KeyCode::Esc => {
                self.current_screen = Screen::Home;
                Ok(AppResult::Continue)
            }
            KeyCode::Up | KeyCode::Char('k') => {
                if self.settings_selected > 0 {
                    self.settings_selected -= 1;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.settings_selected < 2 { // 3 items: 0, 1, 2
                    self.settings_selected += 1;
                }
                Ok(AppResult::Continue)
            }
            KeyCode::Enter => {
                // Email copy on item 2 (email)
                if self.settings_selected == 2 {
                    self.copy_to_clipboard("otarikyilmaz@gmail.com");
                    self.clipboard_message = Some("Email copied to clipboard!".to_string());
                }
                Ok(AppResult::Continue)
            }
            _ => Ok(AppResult::Continue),
        }
    }
    
    fn copy_to_clipboard(&self, text: &str) {
        // Use xclip or xsel on Linux
        use std::process::Command;
        let _ = Command::new("sh")
            .args(["-c", &format!("echo -n '{}' | xclip -selection clipboard 2>/dev/null || echo -n '{}' | xsel --clipboard 2>/dev/null", text, text)])
            .spawn();
    }

    async fn start_new_chat(&mut self) -> Result<()> {
        self.messages.clear();
        self.input.clear();
        self.current_conversation_id = None;
        self.current_screen = Screen::Chat;
        Ok(())
    }

    async fn send_message(&mut self) -> Result<()> {
        let user_msg = self.input.clone();
        self.input.clear();
        
        // Add user message
        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content: user_msg.clone(),
        });
        
        // Create conversation if new
        if self.current_conversation_id.is_none() {
            let model = self.current_model.clone().unwrap_or_else(|| "unknown".to_string());
            let title = user_msg.chars().take(50).collect::<String>();
            let id = self.db.create_conversation(&title, &model)?;
            self.current_conversation_id = Some(id);
        }
        
        // Save user message
        if let Some(conv_id) = self.current_conversation_id {
            self.db.add_message(conv_id, "user", &user_msg)?;
        }
        
        // Get response from Ollama
        if let Some(model) = &self.current_model {
            self.is_generating = true;
            
            let ollama_messages: Vec<_> = self.messages.iter()
                .map(|m| crate::ollama::Message {
                    role: m.role.clone(),
                    content: m.content.clone(),
                })
                .collect();
            
            match self.ollama.chat(model, &ollama_messages).await {
                Ok(response) => {
                    self.messages.push(ChatMessage {
                        role: "assistant".to_string(),
                        content: response.clone(),
                    });
                    
                    if let Some(conv_id) = self.current_conversation_id {
                        self.db.add_message(conv_id, "assistant", &response)?;
                    }
                }
                Err(e) => {
                    self.messages.push(ChatMessage {
                        role: "system".to_string(),
                        content: format!("Error: {}", e),
                    });
                }
            }
            
            self.is_generating = false;
        }
        
        Ok(())
    }

    async fn resume_conversation(&mut self, conv_id: i64) -> Result<()> {
        self.current_conversation_id = Some(conv_id);
        self.messages = self.db.get_messages(conv_id)?
            .into_iter()
            .map(|(role, content)| ChatMessage { role, content })
            .collect();
        
        if let Some(model) = self.db.get_conversation_model(conv_id)? {
            self.current_model = Some(model);
        }
        
        self.input.clear();
        self.current_screen = Screen::Chat;
        Ok(())
    }

    async fn refresh_models(&mut self) -> Result<()> {
        self.models = self.ollama.list_models().await.unwrap_or_default();
        if self.models_selected >= self.models.len() {
            self.models_selected = self.models.len().saturating_sub(1);
        }
        Ok(())
    }

    fn load_conversations(&mut self) -> Result<()> {
        self.conversations = self.db.list_conversations()?;
        self.total_chats = self.conversations.len();
        if self.history_selected >= self.conversations.len() {
            self.history_selected = self.conversations.len().saturating_sub(1);
        }
        Ok(())
    }

    pub async fn tick(&mut self) -> Result<()> {
        // Increment animation counter for loading dots
        self.animation_tick = self.animation_tick.wrapping_add(1);
        
        // Poll download receiver for progress updates
        if let Some(ref mut receiver) = self.download_receiver {
            // Try to receive without blocking
            match receiver.try_recv() {
                Ok(progress) => {
                    let is_complete = progress.status.contains("complete");
                    let is_error = progress.status.contains("Error");
                    
                    self.download_popup = Some(progress.clone());
                    
                    // If download finished, refresh models and clear receiver
                    if is_complete {
                        self.pull_status = Some(format!("Successfully pulled {}", progress.model_name));
                        let _ = self.refresh_models().await;
                        self.download_receiver = None;
                    } else if is_error {
                        self.pull_status = Some(progress.status.clone());
                        self.download_receiver = None;
                    }
                }
                Err(mpsc::error::TryRecvError::Empty) => {
                    // No message yet, continue animation
                }
                Err(mpsc::error::TryRecvError::Disconnected) => {
                    // Channel closed, clear receiver
                    self.download_receiver = None;
                }
            }
        }
        
        Ok(())
    }
}
