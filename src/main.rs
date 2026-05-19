use serde::{Deserialize, Serialize};
use std::io::{self, Write};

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
    total_duration: Option<u64>,
    load_duration: Option<u64>,
    prompt_eval_count: Option<u64>,
    eval_count: Option<u64>,
    eval_duration: Option<u64>,
}

impl ChatResponse {
    fn print_usage(&self) {
        let total_ms = self.total_duration.unwrap_or(0) / 1_000_000;
        let load_ms = self.load_duration.unwrap_or(0) / 1_000_000;
        let prompt_tokens = self.prompt_eval_count.unwrap_or(0);
        let gen_tokens = self.eval_count.unwrap_or(0);
        let gen_ms = self.eval_duration.unwrap_or(1) / 1_000_000;
        let tokens_per_sec = if gen_ms > 0 { gen_tokens * 1000 / gen_ms } else { 0 };

        println!(
            "   📊 Usage — tokens: {}p + {}g = {} | speed: {} t/s | load: {}ms | total: {}ms",
            prompt_tokens,
            gen_tokens,
            prompt_tokens + gen_tokens,
            tokens_per_sec,
            load_ms,
            total_ms,
        );
    }
}

pub struct AgentHarness {
    model_name: String,
    client: reqwest::Client,
    history: Vec<ChatMessage>,
    pub max_turns: usize,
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
        chat_res.print_usage();
        Ok(chat_res.message.content)
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let system_instructions = "\
    You are an autonomous engineering agent executing tasks locally.
    If you need to view system architecture details or check local environment context, \
    output a block formatted EXACTLY like this:
    [TOOL: RUN_DIAGNOSTICS]

    Do not add text after the tool call block until you receive the output.";

    let mut harness = AgentHarness::new("gemma3:4b", system_instructions);

    println!("=== Forge Booted ===");
    println!("Type your objective below (or type 'exit' to quit):\n");

    loop {
        print!("User ❯ ");
        io::stdout().flush()?;

        let mut user_input = String::new();
        io::stdin().read_line(&mut user_input)?;
        let trimmed_input = user_input.trim();

        if trimmed_input == "exit" {
            break;
        }
        if trimmed_input.is_empty() {
            continue;
        }

        harness.add_message("user", trimmed_input);

        let mut turn = 0;
        while turn < harness.max_turns {
            println!("   ⚙️  [Turn {}/10] Processing context...", turn + 1);

            let model_output = harness.prompt_model().await?;
            println!("\nAgent Response:\n{}\n", model_output.trim());

            harness.add_message("assistant", &model_output);

            if model_output.contains("[TOOL: RUN_DIAGNOSTICS]") {
                println!("   🔧 [Harness Intercepted]: Tool execution request detected.");
                println!("   ⚡ Executing host machine diagnostics...");

                let os_info = if cfg!(target_os = "macos") {
                    match std::process::Command::new("sw_vers").output() {
                        Ok(out) => String::from_utf8_lossy(&out.stdout).to_string(),
                        Err(_) => "Failed to gather macOS version details.".to_string(),
                    }
                } else {
                    "Non-macOS environment detected.".to_string()
                };

                let tool_result = format!(
                    "[TOOL OUTPUT: RUN_DIAGNOSTICS]\nHost Environment Data:\n{}",
                    os_info.trim()
                );

                println!("   📥 Feeding execution results back to context...");
                harness.add_message("user", &tool_result);

                turn += 1;
                continue;
            }

            break;
        }
    }

    Ok(())
}
