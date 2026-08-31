use crate::models::{
    DevelopLog, GenerateRequirementRequest, GenerateRequirementResponse, GenerateTaskRequest,
    GenerateTaskResponse, Project, Requirement, Settings, Task, TestRectificationItem,
};
use serde::{Deserialize, Serialize};
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;
use tracing::{info, warn};

pub async fn call_llm(
    settings: &Settings,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let provider = &settings.default_provider;

    let (api_key, base_url, model) = match provider.as_str() {
        "gemini" => (
            settings.gemini_api_key.clone(),
            settings
                .gemini_base_url
                .clone()
                .unwrap_or_else(|| "https://generativelanguage.googleapis.com".to_string()),
            settings
                .gemini_model
                .clone()
                .unwrap_or_else(|| "gemini-2.5-flash".to_string()),
        ),
        "openai" => (
            settings.openai_api_key.clone(),
            settings
                .openai_base_url
                .clone()
                .unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
            settings
                .openai_model
                .clone()
                .unwrap_or_else(|| "gpt-4o".to_string()),
        ),
        "custom" => (
            settings.custom_api_key.clone(),
            settings
                .custom_base_url
                .clone()
                .unwrap_or_else(|| "https://api.deepseek.com/v1".to_string()),
            settings
                .custom_model
                .clone()
                .unwrap_or_else(|| "deepseek-chat".to_string()),
        ),
        _ => (
            settings.openai_api_key.clone(),
            settings
                .openai_base_url
                .clone()
                .unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
            settings
                .openai_model
                .clone()
                .unwrap_or_else(|| "gpt-4o".to_string()),
        ),
    };

    let api_key = match api_key {
        Some(k) if !k.trim().is_empty() => k.trim().to_string(),
        _ => {
            return Err("未配置有效的 API 密钥，请先在【设置 (Settings)】中配置并保存对应的 API Key。".to_string());
        }
    };

    let client = Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .map_err(|e| format!("创建 HTTP Client 失败: {}", e))?;

    if provider == "gemini" && !base_url.contains("/v1") && !base_url.contains("/chat/completions") {
        // Native Google Gemini API endpoint
        let endpoint = format!(
            "{}/v1beta/models/{}:generateContent?key={}",
            base_url.trim_end_matches('/'),
            model,
            api_key
        );

        let body = serde_json::json!({
            "contents": [
                {
                    "role": "user",
                    "parts": [
                        { "text": format!("{}\n\n{}", system_prompt, user_prompt) }
                    ]
                }
            ],
            "generationConfig": {
                "temperature": 0.2,
                "responseMimeType": "application/json"
            }
        });

        info!("Calling Gemini API: {}", endpoint);
        let resp = client
            .post(&endpoint)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("请求 Gemini API 失败: {}", e))?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(format!("Gemini API 响应异常 (HTTP {}): {}", status.as_u16(), text));
        }

        let parsed: Value = serde_json::from_str(&text)
            .map_err(|e| format!("解析 Gemini 响应 JSON 失败: {}", e))?;

        let content = parsed["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .ok_or_else(|| format!("Gemini 响应中缺少 text 字段: {}", text))?;

        Ok(content.to_string())
    } else {
        // OpenAI-compatible Chat Completions API endpoint
        let endpoint = if base_url.ends_with("/chat/completions") {
            base_url
        } else {
            format!("{}/chat/completions", base_url.trim_end_matches('/'))
        };

        let body = serde_json::json!({
            "model": model,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ],
            "temperature": 0.2,
            "response_format": { "type": "json_object" }
        });

        info!("Calling OpenAI-compatible API: {}", endpoint);
        let resp = client
            .post(&endpoint)
            .header("Authorization", format!("Bearer {}", api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("请求 API 失败: {}", e))?;

        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(format!("API 响应异常 (HTTP {}): {}", status.as_u16(), text));
        }

        let parsed: Value = serde_json::from_str(&text)
            .map_err(|e| format!("解析 API 响应 JSON 失败: {}", e))?;

        let content = parsed["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| format!("API 响应中缺少 content 字段: {}", text))?;

        Ok(content.to_string())
    }
}

fn extract_json_content(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(stripped) = trimmed.strip_prefix("```json") {
        if let Some(end) = stripped.rfind("```") {
            return stripped[..end].trim().to_string();
        }
    }
    if let Some(stripped) = trimmed.strip_prefix("```") {
        if let Some(end) = stripped.rfind("```") {
            return stripped[..end].trim().to_string();
        }
    }
    trimmed.to_string()
}

pub async fn generate_requirement_ai(
    settings: &Settings,
    req: &GenerateRequirementRequest,
    project_name: &str,
    project_desc: &str,
) -> Result<GenerateRequirementResponse, String> {
    let system_prompt = r#"你是一个资深敏捷软件架构师与需求分析师。
你的任务是将用户的需求想法或业务初稿，转化为结构化的敏捷需求规格说明，并生成专属的需求级提示词列表。
请严格输出符合以下 JSON 格式的内容，严禁包含任何多余文字或 Markdown 外部格式：
{
  "title": "需求标题（简明精炼，20字以内）",
  "content": "需求规格与详细验收标准（包括功能点、业务逻辑、非功能要求、验收条目）",
  "priority": "high", // 可选: high, medium, low
  "sample_prompts": [
    "【规范要求】需求专属技术提示词1...",
    "【验收准则】需求专属技术提示词2..."
  ]
}"#;

    let user_prompt = format!(
        "所属项目：{}\n项目描述：{}\n\n用户需求想法：\n{}",
        project_name, project_desc, req.prompt
    );

    let raw_resp = call_llm(settings, system_prompt, &user_prompt).await?;
    let json_text = extract_json_content(&raw_resp);

    let val: Value = serde_json::from_str(&json_text)
        .map_err(|e| format!("AI 返回的 JSON 格式解析失败: {}, 原文: {}", e, raw_resp))?;

    let title = val["title"]
        .as_str()
        .unwrap_or("新建敏捷需求")
        .trim()
        .to_string();

    let content = val["content"]
        .as_str()
        .unwrap_or(&req.prompt)
        .trim()
        .to_string();

    let priority = match val["priority"].as_str().unwrap_or("high").to_lowercase().as_str() {
        "low" => "low".to_string(),
        "medium" => "medium".to_string(),
        _ => "high".to_string(),
    };

    let sample_prompts = val["sample_prompts"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect::<Vec<String>>()
        })
        .unwrap_or_default();

    Ok(GenerateRequirementResponse {
        title,
        content,
        priority,
        sample_prompts,
    })
}

pub async fn split_requirement_ai(
    settings: &Settings,
    requirement: &Requirement,
    project: &Project,
    custom_prompt: Option<&str>,
) -> Result<Vec<GenerateRequirementResponse>, String> {
    let system_prompt = r#"你是一个资深敏捷架构师与需求拆解专家。
你的任务是将用户提供的一个较庞大或综合的敏捷需求，深度拆解为 2 到 4 个高内聚、低耦合、条理清晰的子需求。
请严格输出符合以下 JSON 格式的数组或对象，严禁包含任何多余文字或 Markdown 外部格式：
{
  "requirements": [
    {
      "title": "子需求标题1（动宾短语，精炼）",
      "content": "详细的子需求规格与验收标准（功能边界、交互流程、技术约束）",
      "priority": "high", // 可选: high, medium, low
      "sample_prompts": [
        "【子需求规范 1】...",
        "【验收标准 1】..."
      ]
    },
    {
      "title": "子需求标题2",
      "content": "详细的子需求规格与验收标准...",
      "priority": "medium",
      "sample_prompts": []
    }
  ]
}"#;

    let user_prompt = format!(
        "所属项目: {}\n项目描述: {}\n\n待拆解原始需求:\n需求ID: {}\n需求标题: {}\n优先级: {}\n需求内容:\n{}\n\n拆解偏好说明:\n{}",
        project.name,
        project.description,
        requirement.id,
        requirement.title,
        requirement.priority,
        requirement.content,
        custom_prompt.unwrap_or("请根据业务模块职责与研发落地顺序，将该需求拆解为2-3个清晰可落地的子需求。")
    );

    let raw_resp = call_llm(settings, system_prompt, &user_prompt).await?;
    let json_text = extract_json_content(&raw_resp);

    let val: Value = serde_json::from_str(&json_text)
        .map_err(|e| format!("AI 返回的子需求 JSON 格式解析失败: {}, 原文: {}", e, raw_resp))?;

    let reqs_array = if let Some(arr) = val.as_array() {
        arr.clone()
    } else if let Some(arr) = val.get("requirements").and_then(|v| v.as_array()) {
        arr.clone()
    } else if let Some(arr) = val.get("sub_requirements").and_then(|v| v.as_array()) {
        arr.clone()
    } else {
        vec![val]
    };

    let mut result = Vec::new();
    for item in reqs_array {
        let title = item["title"].as_str().unwrap_or("子需求模块").trim().to_string();
        let content = item["content"].as_str().unwrap_or(&requirement.content).trim().to_string();
        let priority = match item["priority"].as_str().unwrap_or("medium").to_lowercase().as_str() {
            "high" => "high".to_string(),
            "low" => "low".to_string(),
            _ => "medium".to_string(),
        };
        let sample_prompts = item["sample_prompts"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();

        result.push(GenerateRequirementResponse {
            title,
            content,
            priority,
            sample_prompts,
        });
    }

    if result.is_empty() {
        return Err("AI 未能成功生成子需求".to_string());
    }

    Ok(result)
}

pub async fn generate_tasks_from_requirement_ai(
    settings: &Settings,
    requirement: Option<&Requirement>,
    project: &Project,
    custom_prompt: Option<&str>,
) -> Result<Vec<GenerateTaskResponse>, String> {
    let system_prompt = r#"你是一个资深研发技术专家与全栈架构师。
你的任务是根据敏捷需求规格与项目多代码库信息，为该需求一键生成 1 到 3 个具体的研发与测试任务（例如：1个核心开发任务 + 1个集成测试任务）。
请严格输出符合以下 JSON 格式的内容，严禁包含任何多余文字或 Markdown 外部格式：
{
  "tasks": [
    {
      "title": "任务标题1（动宾短语，如：实现 Pi RPC 桥接与事件流推送）",
      "task_type": "develop", // "develop" 或 "test"
      "description": "详细的任务目标与实现方案说明...",
      "user_input": "建议的附加输入或执行约束（可选）",
      "repo_ids": [], // 适用的目标代码库ID列表，留空表示全代码库
      "sample_prompts": [
        "【任务专属提示词】具体的开发或测试约束..."
      ]
    },
    {
      "title": "任务标题2（如：多代码库协同与自动化测试验证）",
      "task_type": "test",
      "description": "详细的测试用例目标与断言...",
      "user_input": "运行自动化测试套件并校验",
      "repo_ids": [],
      "sample_prompts": []
    }
  ]
}"#;

    let req_info = if let Some(r) = requirement {
        format!(
            "关联需求ID: {}\n需求标题: {}\n需求优先级: {}\n需求内容与验收标准:\n{}",
            r.id, r.title, r.priority, r.content
        )
    } else {
        "独立任务生成".to_string()
    };

    let repos_info = if !project.repos.is_empty() {
        let mut s = "项目多代码库列表:\n".to_string();
        for r in &project.repos {
            s.push_str(&format!("- ID: {}, 标签: {}, 分支: {}, 本地目录: {}\n", r.id, r.label, r.branch, r.local_dir));
        }
        s
    } else {
        format!("单一代码库目录: {}", project.working_dir)
    };

    let user_prompt = format!(
        "项目名称: {}\n项目描述: {}\n{}\n\n---\n{}\n---\n\n用户生成任务偏好:\n{}",
        project.name,
        project.description,
        repos_info,
        req_info,
        custom_prompt.unwrap_or("请根据需求验收标准，一键拆解生成开发任务与测试任务。")
    );

    let raw_resp = call_llm(settings, system_prompt, &user_prompt).await?;
    let json_text = extract_json_content(&raw_resp);

    let val: Value = serde_json::from_str(&json_text)
        .map_err(|e| format!("AI 返回的任务列表 JSON 格式解析失败: {}, 原文: {}", e, raw_resp))?;

    let tasks_array = if let Some(arr) = val.as_array() {
        arr.clone()
    } else if let Some(arr) = val.get("tasks").and_then(|v| v.as_array()) {
        arr.clone()
    } else {
        vec![val]
    };

    let default_repo_ids: Vec<String> = project.repos.iter().map(|r| r.id.clone()).collect();

    let mut result = Vec::new();
    for item in tasks_array {
        let title = item["title"].as_str().unwrap_or("实现需求模块").trim().to_string();
        let task_type = match item["task_type"].as_str().unwrap_or("develop").to_lowercase().as_str() {
            "test" => "test".to_string(),
            _ => "develop".to_string(),
        };
        let description = item["description"]
            .as_str()
            .unwrap_or("执行相关开发或测试工作")
            .trim()
            .to_string();
        let user_input = item["user_input"]
            .as_str()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let repo_ids = item["repo_ids"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<String>>()
            })
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| default_repo_ids.clone());

        let sample_prompts = item["sample_prompts"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<String>>()
            })
            .unwrap_or_default();

        result.push(GenerateTaskResponse {
            title,
            task_type,
            description,
            user_input,
            repo_ids: Some(repo_ids),
            sample_prompts,
        });
    }

    if result.is_empty() {
        return Err("AI 未能成功生成任务".to_string());
    }

    Ok(result)
}

pub async fn generate_task_from_requirement_ai(
    settings: &Settings,
    req: &GenerateTaskRequest,
    requirement: Option<&Requirement>,
    project: &Project,
) -> Result<GenerateTaskResponse, String> {
    let tasks = generate_tasks_from_requirement_ai(settings, requirement, project, req.prompt.as_deref()).await?;
    tasks.into_iter().next().ok_or_else(|| "生成任务失败".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevelopSummaryResult {
    pub summary: String,
    pub checklist: Vec<String>,
}

pub async fn summarize_develop_execution_ai(
    settings: &Settings,
    task: &Task,
    status: &str,
    logs: &str,
    tool_calls_json: &str,
    error_message: Option<&str>,
) -> DevelopSummaryResult {
    let system_prompt = r#"你是一个资深敏捷软件工程专家。
你的任务是在开发任务（develop）执行完成后，分析代码工具调用记录 (tool_calls) 与执行输出日志 (logs)，提炼出一份精炼准确的「开发记录」概要。
请严格输出符合以下 JSON 格式的内容，严禁包含任何多余文字或 Markdown 外部格式：
{
  "summary": "【关键改动信息概要】简明列出修改了哪些文件、使用了哪些工具、完成了哪些核心功能或修复（3-6句话或条目）。",
  "checklist": [
    "需要测试人员或自动化测试重点验证的条目 1",
    "需要重点验证的条目 2",
    "需要重点验证的条目 3"
  ]
}"#;

    // Truncate logs if too large to fit in context
    let truncated_logs = if logs.len() > 6000 {
        format!("{}\n...[日志截断]...\n{}", &logs[..3000], &logs[logs.len() - 3000..])
    } else {
        logs.to_string()
    };

    let user_prompt = format!(
        "任务标题: {}\n任务描述: {}\n附加输入: {}\n执行结果状态: {}\n错误信息: {}\n\n工具调用记录 (tool_calls):\n{}\n\n执行输出日志 (logs):\n{}",
        task.title,
        task.description,
        task.user_input.as_deref().unwrap_or("无"),
        status,
        error_message.unwrap_or("无"),
        tool_calls_json,
        truncated_logs
    );

    match call_llm(settings, system_prompt, &user_prompt).await {
        Ok(raw_resp) => {
            let json_text = extract_json_content(&raw_resp);
            if let Ok(val) = serde_json::from_str::<Value>(&json_text) {
                let summary = val["summary"].as_str().unwrap_or("").trim().to_string();
                let checklist = val["checklist"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<String>>()
                    })
                    .unwrap_or_default();

                if !summary.is_empty() {
                    return DevelopSummaryResult {
                        summary,
                        checklist: if checklist.is_empty() {
                            vec!["验证修改后的核心功能是否正常".to_string(), "运行自动化测试套件验证无回归".to_string()]
                        } else {
                            checklist
                        },
                    };
                }
            }
        }
        Err(e) => {
            warn!("AI 开发记录汇总调用失败，使用内置启发式汇总: {}", e);
        }
    }

    // Heuristic Fallback Summary if LLM call is unavailable
    fallback_develop_summary(task, status, tool_calls_json, error_message)
}

fn fallback_develop_summary(
    task: &Task,
    status: &str,
    tool_calls_json: &str,
    error_message: Option<&str>,
) -> DevelopSummaryResult {
    let mut modified_files = Vec::new();
    let mut used_tools = Vec::new();

    if let Ok(tool_calls) = serde_json::from_str::<Vec<Value>>(tool_calls_json) {
        for tc in tool_calls {
            if let Some(name) = tc.get("name").and_then(|v| v.as_str()) {
                if !used_tools.contains(&name.to_string()) {
                    used_tools.push(name.to_string());
                }
            }
            if let Some(args) = tc.get("args") {
                if let Some(path) = args.get("path").or_else(|| args.get("file_path")).or_else(|| args.get("filePath")).and_then(|v| v.as_str()) {
                    if !modified_files.contains(&path.to_string()) {
                        modified_files.push(path.to_string());
                    }
                }
            }
        }
    }

    let summary = if status == "success" {
        if modified_files.is_empty() {
            format!("完成任务「{}」的开发与代码实现。执行了相关工具调度：{}。", task.title, if used_tools.is_empty() { "Pi RPC 标准流程".to_string() } else { used_tools.join(", ") })
        } else {
            format!(
                "完成任务「{}」的开发改动。共操作/修改了 {} 个文件：{}。调用工具：{}。",
                task.title,
                modified_files.len(),
                modified_files.iter().take(4).cloned().collect::<Vec<_>>().join(", "),
                used_tools.join(", ")
            )
        }
    } else {
        format!(
            "任务「{}」执行未能完全成功（状态: {}）。错误信息: {}。",
            task.title,
            status,
            error_message.unwrap_or("未预期的执行中断")
        )
    };

    let checklist = vec![
        format!("验证「{}」相关功能逻辑是否符合预期", task.title),
        "执行自动化测试套件检查是否有回归问题".to_string(),
        "检查相关接口与多代码库联动是否正常".to_string(),
    ];

    DevelopSummaryResult { summary, checklist }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestReportResult {
    pub summary: String,
    pub passed_items: Vec<String>,
    pub failed_items: Vec<String>,
    pub rectification_items: Vec<TestRectificationItem>,
}

pub async fn generate_test_report_ai(
    settings: &Settings,
    task: &Task,
    develop_log: Option<&DevelopLog>,
    status: &str,
    logs: &str,
    tool_calls_json: &str,
    error_message: Option<&str>,
) -> TestReportResult {
    let system_prompt = r#"你是一个资深自动化测试与质量保障专家。
你的任务是在测试任务（test）执行完成后，根据测试执行日志、工具调用记录以及所测试的开发记录概要与验收清单，生成结构化的「测试报告」。
请严格输出符合以下 JSON 格式的内容，严禁包含任何多余文字或 Markdown 外部格式：
{
  "summary": "测试执行总体结论与覆盖情况简述",
  "passed_items": [
    "通过的测试验证项 1",
    "通过的测试验证项 2"
  ],
  "failed_items": [
    "未通过或存在隐患的项 1"
  ],
  "rectification_items": [
    {
      "title": "整改点标题（精炼，适合作为标签名，例如：修复 GitLab SSH 握手超时）",
      "detail": "具体的整改建议与排查定位说明"
    }
  ]
}"#;

    let dev_context = if let Some(dl) = develop_log {
        format!(
            "被测试的开发记录 ID: {}\n开发记录关键改动概要:\n{}\n开发记录验收清单:\n{}",
            dl.id,
            dl.summary,
            dl.checklist.join("\n- ")
        )
    } else {
        "未关联特定前序开发记录（全量基线测试）".to_string()
    };

    // Truncate logs if needed
    let truncated_logs = if logs.len() > 6000 {
        format!("{}\n...[日志截断]...\n{}", &logs[..3000], &logs[logs.len() - 3000..])
    } else {
        logs.to_string()
    };

    let user_prompt = format!(
        "测试任务标题: {}\n测试任务描述: {}\n测试执行状态: {}\n错误信息: {}\n\n---\n{}\n---\n\n测试工具调用记录 (tool_calls):\n{}\n\n测试执行输出日志 (logs):\n{}",
        task.title,
        task.description,
        status,
        error_message.unwrap_or("无"),
        dev_context,
        tool_calls_json,
        truncated_logs
    );

    match call_llm(settings, system_prompt, &user_prompt).await {
        Ok(raw_resp) => {
            let json_text = extract_json_content(&raw_resp);
            if let Ok(val) = serde_json::from_str::<Value>(&json_text) {
                let summary = val["summary"].as_str().unwrap_or("").trim().to_string();
                let passed_items = val["passed_items"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<String>>()
                    })
                    .unwrap_or_default();

                let failed_items = val["failed_items"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                            .filter(|s| !s.is_empty())
                            .collect::<Vec<String>>()
                    })
                    .unwrap_or_default();

                let rectification_items = val["rectification_items"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|item| {
                                let title = item.get("title").and_then(|v| v.as_str())?.trim().to_string();
                                let detail = item.get("detail").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
                                if title.is_empty() {
                                    None
                                } else {
                                    Some(TestRectificationItem {
                                        title,
                                        detail,
                                        tag_created: Some(false),
                                        tag_id: None,
                                    })
                                }
                            })
                            .collect::<Vec<TestRectificationItem>>()
                    })
                    .unwrap_or_default();

                if !summary.is_empty() {
                    return TestReportResult {
                        summary,
                        passed_items,
                        failed_items,
                        rectification_items,
                    };
                }
            }
        }
        Err(e) => {
            warn!("AI 测试报告生成调用失败，使用内置启发式报告: {}", e);
        }
    }

    fallback_test_report(task, develop_log, status, error_message)
}

fn fallback_test_report(
    task: &Task,
    develop_log: Option<&DevelopLog>,
    status: &str,
    error_message: Option<&str>,
) -> TestReportResult {
    if status == "success" {
        let passed = if let Some(dl) = develop_log {
            if !dl.checklist.is_empty() {
                dl.checklist.clone()
            } else {
                vec!["自动化测试套件全部执行通过".to_string(), "代码规范与回归断言校验通过".to_string()]
            }
        } else {
            vec!["自动化测试套件全部执行通过".to_string(), "代码规范与回归断言校验通过".to_string()]
        };

        TestReportResult {
            summary: format!("针对「{}」的自动化测试执行完成，所有验证项均已通过。", task.title),
            passed_items: passed,
            failed_items: Vec::new(),
            rectification_items: Vec::new(),
        }
    } else {
        let err = error_message.unwrap_or("测试套件运行失败或断言未满足");
        TestReportResult {
            summary: format!("针对「{}」的测试执行未完全通过（状态: {}）。", task.title, status),
            passed_items: Vec::new(),
            failed_items: vec![format!("测试执行失败: {}", err)],
            rectification_items: vec![
                TestRectificationItem {
                    title: format!("修复 {} 测试用例失败", task.title),
                    detail: err.to_string(),
                    tag_created: Some(false),
                    tag_id: None,
                }
            ],
        }
    }
}
