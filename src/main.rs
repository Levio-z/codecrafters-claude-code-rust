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

fn tools() -> Vec<Value> {
    vec![
        json!({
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
        }),
        json!({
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
        }),
        json!({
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
        }),
    ]
}

fn execute_tool(name: &str, args: &Value) -> Result<String, Box<dyn std::error::Error>> {
    match name {
        "Read" => {
            let file_path = args["file_path"].as_str().ok_or("Missing file_path")?;
            Ok(std::fs::read_to_string(file_path)?)
        }
        "Write" => {
            let file_path = args["file_path"].as_str().ok_or("Missing file_path")?;
            let content = args["content"].as_str().ok_or("Missing content")?;
            std::fs::write(file_path, content)?;
            Ok("File written successfully".to_string())
        }
        "Bash" => {
            let command = args["command"].as_str().ok_or("Missing command")?;
            let output = std::process::Command::new("sh")
                .arg("-c")
                .arg(command)
                .output()?;
            Ok(format!(
                "{}\n{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            ))
        }
        _ => Err(format!("Unknown function: {}", name).into()),
    }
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

    let client = Client::with_config(
        OpenAIConfig::new()
            .with_api_base(base_url)
            .with_api_key(api_key),
    );

    let mut messages: Vec<Value> = vec![json!({
        "role": "user",
        "content": args.prompt
    })];

    loop {
        let response: Value = client
            .chat()
            .create_byot(json!({
                "messages": messages,
                "model": "anthropic/claude-haiku-4.5",
                "tools": tools(),
            }))
            .await?;

        eprintln!("Logs from your program will appear here!");

        let message = &response["choices"][0]["message"];

        if let Some(tool_calls) = message["tool_calls"].as_array()
            && !tool_calls.is_empty()
        {
            messages.push(message.clone());

            for tool_call in tool_calls {
                let tool_call_id = tool_call["id"].as_str().unwrap_or("");
                let function = &tool_call["function"];
                let function_name = function["name"].as_str().unwrap_or("");
                let arguments: Value =
                    serde_json::from_str(function["arguments"].as_str().unwrap_or("{}"))?;

                match execute_tool(function_name, &arguments) {
                    Ok(content) => {
                        messages.push(json!({
                            "role": "tool",
                            "tool_call_id": tool_call_id,
                            "content": content,
                        }));
                    }
                    Err(e) => {
                        eprintln!("Error executing {}: {}", function_name, e);
                    }
                }
            }
        } else if let Some(content) = message["content"].as_str() {
            println!("{}", content);
            break;
        }
    }

    Ok(())
}
