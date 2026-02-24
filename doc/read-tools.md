# Read 工具规范

## 1. 核心观点

### 概念层
`Read` 工具是 Claude Code 的内置文件读取工具，用于读取文件内容。

### 应用层
在 `tools` 数组中声明 `Read` 工具，使 LLM 能够读取用户文件系统中的代码。

### 实现层
通过 JSON Schema 定义工具的参数规范。

### 原理层
LLM 根据工具规范中的 description 理解何时调用该工具，并按照 parameters 生成调用参数。

## 2. 背景/出处

- 来源：Build Your Own Claude Code 项目
- API 规范：<https://openrouter.ai/docs/api/api-reference/chat/send-chat-completion-request?explorer=true>

## 3. 展开说明

### Read 工具的定义
`Read` 工具是 Claude Code 提供的内置工具之一，用于读取文件内容并返回。

### 工具规范的结构

```json
{
  "type": "function",
  "function": {
    "name": "Read",
    "description": "Read and return the contents of a file",
    "parameters": { ... }
  }
}
```

### 字段详解

- `type`：工具的类型（工具始终为 `"function"`）
- `function`：包含函数定义
  - `name`：函数的名称（例如，"Read"）
  - `description`：解释该函数的用途，并帮助 LLM 确定何时使用该工具
  - `parameters`：描述函数参数的 JSON Schema
    - `properties`：定义每个参数（在本例中，仅定义 `file_path`）
    - `required`：列出哪些参数是必需的

### 完整示例

```json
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
}
```

### LLM 如何使用工具规范

1. 系统向模型提供工具规范
2. 模型阅读 `description` 理解工具用途
3. 当用户请求涉及读取文件时，模型决定调用 `Read` 工具
4. 模型根据 `parameters` 中的 schema 生成合法的 `file_path` 参数

## 4. 与其他卡片的关联

- 前置卡片：工具概念
- 后续卡片：待定
- 相似主题：Write 工具规范、Bash 工具规范

## 5. 应用/启发

- 工具描述（description）的撰写需要清晰、具体，帮助 LLM 准确判断调用时机
- 参数设计应尽量简单，必要参数用 `required` 明确标记

## 6. 待办/进一步探索

- 学习 Write 工具规范的定义
- 探索更多 Claude Code 内置工具
