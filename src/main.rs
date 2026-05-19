use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct ChatMessage {
    role: String,
    content: String,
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Checking connection to local Ollama server from Rust...");

    let client = reqwest::Client::new();

    // Structure the payload for the Ollama API
    let request_payload = ChatRequest {
        model: "gemma3:4b".to_string(),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: "Respond with exactly: Rust Engine Connected.".to_string(),
        }],
        stream: false,
    };

    // Hit Ollama's local endpoint
    let response = client
        .post("http://localhost:11434/api/chat")
        .json(&request_payload)
        .send()
        .await?;

    if response.status().is_success() {
        let chat_res: ChatResponse = response.json().await?;
        println!("\nOllama Response: {}", chat_res.message.content);
    } else {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        println!("Failed to communicate with Ollama: {:?}\n{}", status, body);
    }

    Ok(())
}
