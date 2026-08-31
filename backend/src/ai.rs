use crate::models::{
    GenerateRequirementRequest, GenerateRequirementResponse, GenerateTaskRequest,
    GenerateTaskResponse, Project, Requirement, Settings,
};
use reqwest::Client;
use serde_json::Value;
use std::time::Duration;
use tracing::info;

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

pub async fn generate_task_from_requirement_ai(
    settings: &Settings,
    req: &GenerateTaskRequest,
    requirement: Option<&Requirement>,
    project: &Project,
) -> Result<GenerateTaskResponse, String> {
    let system_prompt = r#"你是一个资深研发技术专家与测试架构师。
你的任务是根据项目上下文与需求规格说明（以及用户的任务拆解要求），将需求精准解读并拆解为一个具体的开发或测试任务。
请严格输出符合以下 JSON 格式的内容，严禁包含任何多余文字或 Markdown 外部格式：
{
  "title": "任务标题（清晰具体，动宾短语）",
  "task_type": "develop", // "develop" 或 "test"
  "description": "详细的任务目标与实现路径/测试方案说明",
  "user_input": "建议的附加输入或执行约束（可选，可留空）",
  "sample_prompts": [
    "【任务专属提示词 1】具体的执行指令或技术细节约束...",
    "【任务专属提示词 2】工具链或断言要求..."
  ]
}"#;

    let req_info = if let Some(r) = requirement {
        format!(
            "关联需求ID: {}\n需求标题: {}\n需求优先级: {}\n需求内容与验收标准:\n{}",
            r.id, r.title, r.priority, r.content
        )
    } else {
        "未关联特定需求，作为独立任务拆解".to_string()
    };

    let user_prompt = format!(
        "项目名称: {}\n项目描述: {}\nGit仓库: {}\n分支: {}\n\n---\n{}\n---\n\n用户拆解偏好/附加提示:\n{}\n任务类型指定: {}",
        project.name,
        project.description,
        project.git_url,
        project.branch,
        req_info,
        req.prompt.as_deref().unwrap_or("请全面解读需求并拆解出高优先级的技术落地任务。"),
        req.task_type.as_deref().unwrap_or("develop (如未指定则根据内容判断)")
    );

    let raw_resp = call_llm(settings, system_prompt, &user_prompt).await?;
    let json_text = extract_json_content(&raw_resp);

    let val: Value = serde_json::from_str(&json_text)
        .map_err(|e| format!("AI 返回的任务 JSON 格式解析失败: {}, 原文: {}", e, raw_resp))?;

    let title = val["title"]
        .as_str()
        .unwrap_or("实现需求功能模块")
        .trim()
        .to_string();

    let task_type = match val["task_type"].as_str().unwrap_or("develop").to_lowercase().as_str() {
        "test" => "test".to_string(),
        _ => req.task_type.clone().unwrap_or_else(|| "develop".to_string()),
    };

    let description = val["description"]
        .as_str()
        .unwrap_or("根据需求规范执行开发或测试任务")
        .trim()
        .to_string();

    let user_input = val["user_input"]
        .as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let sample_prompts = val["sample_prompts"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.trim().to_string()))
                .filter(|s| !s.is_empty())
                .collect::<Vec<String>>()
        })
        .unwrap_or_default();

    Ok(GenerateTaskResponse {
        title,
        task_type,
        description,
        user_input,
        sample_prompts,
    })
}
