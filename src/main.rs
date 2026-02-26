use std::{env, process};

use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config: OpenAIConfig = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);
    let mut messages: Vec<Value> = Vec::new();
    messages.push(json!({
            "role": "user",
            "content": args.prompt
        }
    ));
    'label_name: loop {
        #[allow(unused_variables)]
        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": "anthropic/claude-haiku-4.5",
                "tools": [
                    {
                        "type": "function",
                        "function": {
                            "name": "Read",
                            "description": "Read and return the contents of a file",
                            "parameters": {
                                "type": "object",
                                "properties": {
                                    "file_path": {
                                        "type": "string",
                                        "description": "The path to the file to read"
                                    }
                                },
                                "required": ["file_path"]
                            }
                        }
                    },
                    {
                        "type": "function",
                        "function": {
                            "name": "Write",
                            "description": "Write content to a file",
                            "parameters": {
                                "type": "object",
                                "properties": {
                                    "file_path": {
                                        "type": "string",
                                        "description": "The path of the file to write to"
                                    },
                                    "content": {
                                        "type": "string",
                                        "description": "The content to write to the file"
                                    }
                                },
                                "required": ["file_path", "content"]
                            }
                        }
                    },
                    {
                        "type": "function",
                        "function": {
                            "name": "Bash",
                            "description": "Execute a shell command",
                            "parameters": {
                                "type": "object",
                                "properties": {
                                    "command": {
                                        "type": "string",
                                        "description": "The command to execute"
                                    }
                                },
                                "required": ["command"]
                            }
                        }
                    }
                ],
            }))
            .await?;

        eprintln!("Logs from your program will appear here!");

        let message = &response["choices"][0]["message"];

        if let Some(tool_calls) = message["tool_calls"].as_array()
            && !tool_calls.is_empty()
        {
            messages.push(response["choices"][0]["message"].clone());
            if let Some(first_call) = tool_calls.first() {
                let tool_call_id = first_call["id"].as_str().unwrap_or("");

                let function = &first_call["function"];
                let function_name = function["name"].as_str().unwrap_or("");
                let arguments_str = function["arguments"].as_str().unwrap_or("{}");

                let arguments: Value = serde_json::from_str(arguments_str)?;

                match function_name {
                    "Read" => {
                        if let Some(file_path) = arguments["file_path"].as_str() {
                            let content = std::fs::read_to_string(file_path)?;
                            messages.push(json!({
                                "role": "tool",
                                "tool_call_id": tool_call_id,
                                "content": content,
                            }))
                        }
                    }

                    "Write" => {
                        if let Some(file_path) = arguments["file_path"].as_str()
                            && let Some(content) = arguments["content"].as_str() {
                            std::fs::write(file_path, content)?;
                            messages.push(json!({
                                "role": "tool",
                                "tool_call_id": tool_call_id,
                                "content": "File written successfully",
                            }))
                        }
                    }

                    "Bash" => {
                        if let Some(command) = arguments["command"].as_str() {
                            let output = std::process::Command::new("sh")
                                .arg("-c")
                                .arg(command)
                                .output()?;
                            let result = format!(
                                "{}\n{}",
                                String::from_utf8_lossy(&output.stdout),
                                String::from_utf8_lossy(&output.stderr)
                            );
                            messages.push(json!({
                                "role": "tool",
                                "tool_call_id": tool_call_id,
                                "content": result,
                            }))
                        }
                    }

                    _ => {
                        eprintln!("Unknown function: {}", function_name);
                    }
                }
            }
        } else if let Some(content) = message["content"].as_str() {
            println!("{}", content);
            break 'label_name;
        }
    }
    Ok(())
}
