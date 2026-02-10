# src/main.rs 代码详解

本文档提供了对现有 `src/main.rs` 文件的逐行解释。

```rust
1 | use async_openai::{Client, config::OpenAIConfig};
2 | use clap::Parser;
3 | use serde_json::{Value, json};
4 | use std::{env, process};
```

- **第 1-4 行**：导入必要的 crate 和模块。
  - `async_openai`：用于与兼容 OpenAI 的 API 进行交互。
  - `clap`：用于解析命令行参数。
  - `serde_json`：用于处理 JSON 数据。
  - `std`：用于环境变量和进程控制的标准库模块。

```rust
6 | #[derive(Parser)]
7 | #[command(author, version, about)]
8 | struct Args {
9 |     #[arg(short = 'p', long)]
10|     prompt: String,
11| }
```

- **第 6-11 行**：定义命令行参数结构体。
  - `#[derive(Parser)]`：自动实现参数解析逻辑。
  - `#[command(...)]`：从 `Cargo.toml` 设置作者和版本等元数据。
  - `prompt`：捕获用户输入字符串的必需参数（例如，`-p "Hello"`）。

```rust
13| #[tokio::main]
14| async fn main() -> Result<(), Box<dyn std::error::Error>> {
```

- **第 13 行**：`#[tokio::main]` 初始化 Tokio 运行时以进行异步执行。
- **第 14 行**：将 `main` 函数定义为 `async`，允许使用 `.await`。它返回一个 `Result` 来处理潜在的错误。

```rust
15|     let args = Args::parse();
```

- **第 15 行**：将用户提供的命令行参数解析为 `args` 变量。

```rust
17|     let base_url = env::var("OPENROUTER_BASE_URL")
18|         .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());
```

- **第 17-18 行**：获取 `OPENROUTER_BASE_URL` 环境变量。如果未设置，默认为 "https://openrouter.ai/api/v1"。

```rust
20|     let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
21|         eprintln!("OPENROUTER_API_KEY is not set");
22|         process::exit(1);
23|     });
```

- **第 20-23 行**：获取 `OPENROUTER_API_KEY` 环境变量。如果未设置，它会将错误打印到标准错误输出并以状态码 1 退出程序。

```rust
25|     let config = OpenAIConfig::new()
26|         .with_api_base(base_url)
27|         .with_api_key(api_key);
```

- **第 25-27 行**：创建一个新的 `OpenAIConfig` 对象，设置之前获取的 API 基础 URL 和 API 密钥。

```rust
29|     let client = Client::with_config(config);
```

- **第 29 行**：使用自定义配置初始化 `Client`。

```rust
31|     #[allow(unused_variables)]
32|     let response: Value = client
33|         .chat()
34|         .create_byot(json!({
35|             "messages": [
36|                 {
37|                     "role": "user",
38|                     "content": args.prompt
39|                 }
40|             ],
41|             "model": "anthropic/claude-haiku-4.5",
42|         }))
43|         .await?;
```

- **第 31 行**：抑制关于 `response` 未使用的警告（因为打印逻辑目前已被注释掉）。
- **第 32-43 行**：向 API 发送异步聊天完成请求。
  - 在 `messages` 数组中构造包含用户提示的 JSON 主体。
  - 指定模型 "anthropic/claude-haiku-4.5"。
  - `.await?` 等待响应并传播任何错误。

```rust
45|     // You can use print statements as follows for debugging, they'll be visible when running tests.
46|     eprintln!("Logs from your program will appear here!");
```

- **第 46 行**：向标准错误输出打印调试消息。

```rust
48|     // TODO: Uncomment the lines below to pass the first stage
49|     // if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
50|     //     println!("{}", content);
51|     // }
```

- **第 48-51 行**：被注释掉的代码，用于从 API 响应中提取内容并将其打印到标准输出。这是需要启用的主要功能。

```rust
53|     Ok(())
54| }
```

- **第 53 行**：返回 `Ok(())` 以指示执行成功。
