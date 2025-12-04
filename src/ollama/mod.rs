use anyhow::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};

const DEFAULT_OLLAMA_URL: &str = "http://localhost:11434";

pub struct OllamaClient {
    client: Client,
    base_url: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
struct ListModelsResponse {
    models: Vec<ModelInfo>,
}

#[derive(Debug, Deserialize)]
struct ModelInfo {
    name: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ChatResponse {
    message: Option<Message>,
    done: bool,
}

#[allow(dead_code)]
#[derive(Debug, Serialize)]
struct PullRequest {
    name: String,
    stream: bool,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct PullResponse {
    status: String,
    #[serde(default)]
    completed: u64,
    #[serde(default)]
    total: u64,
}

#[derive(Debug, Serialize)]
struct DeleteRequest {
    name: String,
}

impl OllamaClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            base_url: DEFAULT_OLLAMA_URL.to_string(),
        }
    }

    #[allow(dead_code)]
    pub fn with_url(url: &str) -> Self {
        Self {
            client: Client::new(),
            base_url: url.to_string(),
        }
    }

    pub async fn is_running(&self) -> bool {
        let url = format!("{}/api/tags", self.base_url);
        match self.client
            .get(&url)
            .timeout(std::time::Duration::from_secs(2))
            .send()
            .await
        {
            Ok(response) => response.status().is_success(),
            Err(_) => false,
        }
    }

    pub fn is_installed() -> bool {
        use std::process::Command;
        
        #[cfg(unix)]
        {
            Command::new("which")
                .arg("ollama")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        }
        
        #[cfg(windows)]
        {
            Command::new("where")
                .arg("ollama")
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        }
    }

    pub async fn install_ollama() -> Result<String> {
        use std::process::Command;
        
        #[cfg(unix)]
        {
            let output = Command::new("sh")
                .args(["-c", "curl -fsSL https://ollama.com/install.sh | sh 2>&1"])
                .output()?;
            
            let result = String::from_utf8_lossy(&output.stdout).to_string()
                + &String::from_utf8_lossy(&output.stderr).to_string();
            
            if output.status.success() {
                Ok(result)
            } else {
                anyhow::bail!("installation failed: {}", result)
            }
        }
        
        #[cfg(windows)]
        {
            anyhow::bail!("please install ollama manually from https://ollama.com")
        }
    }

    pub fn start_server() -> Result<()> {
        use std::process::Command;
        
        #[cfg(unix)]
        {
            Command::new("sh")
                .args(["-c", "nohup ollama serve > /dev/null 2>&1 &"])
                .spawn()?;
        }
        
        #[cfg(windows)]
        {
            Command::new("cmd")
                .args(["/C", "start /B ollama serve"])
                .spawn()?;
        }
        
        Ok(())
    }

    pub async fn list_models(&self) -> Result<Vec<String>> {
        let url = format!("{}/api/tags", self.base_url);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;
        
        if !response.status().is_success() {
            return Ok(Vec::new());
        }
        
        let data: ListModelsResponse = response.json().await?;
        Ok(data.models.into_iter().map(|m| m.name).collect())
    }

    pub async fn chat(&self, model: &str, messages: &[Message]) -> Result<String> {
        let url = format!("{}/api/chat", self.base_url);
        
        let request = ChatRequest {
            model: model.to_string(),
            messages: messages.to_vec(),
            stream: false,
        };
        
        let response = match self.client
            .post(&url)
            .timeout(std::time::Duration::from_secs(120))
            .json(&request)
            .send()
            .await 
        {
            Ok(r) => r,
            Err(e) => {
                if e.is_connect() {
                    anyhow::bail!("ollama not running! start with 's' in model manager");
                }
                if e.is_timeout() {
                    anyhow::bail!("response timed out. try a shorter message.");
                }
                anyhow::bail!("connection error: {}", e);
            }
        };
        
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("ollama error: {} - {}", status, text);
        }
        
        let data: ChatResponse = response.json().await?;
        
        match data.message {
            Some(msg) => Ok(msg.content),
            None => Ok(String::new()),
        }
    }

    #[allow(dead_code)]
    pub async fn pull_model(&self, name: &str) -> Result<()> {
        let url = format!("{}/api/pull", self.base_url);
        
        let request = PullRequest {
            name: name.to_string(),
            stream: false,
        };
        
        let response = match self.client
            .post(&url)
            .timeout(std::time::Duration::from_secs(600))
            .json(&request)
            .send()
            .await 
        {
            Ok(r) => r,
            Err(e) => {
                if e.is_connect() {
                    anyhow::bail!("ollama not running!");
                }
                if e.is_timeout() {
                    anyhow::bail!("download timed out.");
                }
                anyhow::bail!("connection error: {}", e);
            }
        };
        
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("pull failed: {} - {}", status, text);
        }
        
        Ok(())
    }

    pub async fn delete_model(&self, name: &str) -> Result<()> {
        let url = format!("{}/api/delete", self.base_url);
        
        let request = DeleteRequest {
            name: name.to_string(),
        };
        
        let response = self.client
            .delete(&url)
            .json(&request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("failed to delete model: {} - {}", status, text);
        }
        
        Ok(())
    }
}

impl Default for OllamaClient {
    fn default() -> Self {
        Self::new()
    }
}
