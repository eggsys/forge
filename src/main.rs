use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    stream: bool,
}

#[derive(Deserialize, Debug)]
struct ChatResponse {
    message: ChatMessage,
}

pub struct AgentHarness {
    model_name: String,
    client: reqwest::Client,
    history: Vec<ChatMessage>,
    max_turns: usize,
}

impl AgentHarness {
    pub fn new(model_name: &str, system_prompt: &str) -> Self {
        let mut history = Vec::new();
        history.push(ChatMessage {
            role: "system".to_string(),
            content: system_prompt.to_string(),
        });
        Self {
            model_name: model_name.to_string(),
            client: reqwest::Client::new(),
            history,
            max_turns: 10,
        }
    }

    pub fn add_message(&mut self, role: &str, content: &str) {
        self.history.push(ChatMessage {
            role: role.to_string(),
            content: content.to_string(),
        });
    }

    pub async fn prompt_model(&self) -> Result<String, Box<dyn std::error::Error>> {
        let request_payload = ChatRequest {
            model: self.model_name.clone(),
            messages: self.history.clone(),
            stream: false,
        };

        let response = self
            .client
            .post("http://localhost:11434/api/chat")
            .json(&request_payload)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("{}: {}", status, body).into());
        }

        let chat_res: ChatResponse = response.json().await?;
        Ok(chat_res.message.content)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut harness = AgentHarness::new(
        "gemma3:4b",
        "You are a helpful assistant.",
    );

    harness.add_message("user", "Respond with exactly: Rust Engine Connected.");

    let reply = harness.prompt_model().await?;
    println!("Model: {}", reply);

    Ok(())
}
