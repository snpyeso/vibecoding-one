use crate::db::{self, DbPool};
use crate::models::{Settings, Task, TaskExecution};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::sync::{broadcast, Mutex};
use tracing::{error, warn};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallRecord {
    pub id: String,
    pub name: String, // "read", "write", "edit", "bash"
    pub args: serde_json::Value,
    pub result: Option<serde_json::Value>,
    pub is_error: bool,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentLogEvent {
    pub execution_id: String,
    pub task_id: String,
    pub event_type: String, // "info", "agent_start", "tool_start", "tool_update", "tool_end", "text_delta", "agent_end", "error", "done"
    pub message: String,
    pub tool_name: Option<String>,
    pub tool_args: Option<serde_json::Value>,
    pub tool_result: Option<serde_json::Value>,
    pub timestamp: String,
}

#[allow(dead_code)]
pub struct ActiveExecution {
    pub execution_id: String,
    pub task_id: String,
    pub cancel_sender: tokio::sync::oneshot::Sender<()>,
}

#[derive(Clone)]
pub struct AgentRunner {
    pool: DbPool,
    active_executions: Arc<Mutex<HashMap<String, tokio::sync::oneshot::Sender<()>>>>,
    event_broadcaster: broadcast::Sender<AgentLogEvent>,
}

impl AgentRunner {
    pub fn new(pool: DbPool) -> Self {
        let (tx, _rx) = broadcast::channel(1024);
        Self {
            pool,
            active_executions: Arc::new(Mutex::new(HashMap::new())),
            event_broadcaster: tx,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AgentLogEvent> {
        self.event_broadcaster.subscribe()
    }

    pub async fn abort_task(&self, task_id: &str) -> bool {
        let mut active = self.active_executions.lock().await;
        if let Some(cancel_tx) = active.remove(task_id) {
            let _ = cancel_tx.send(());
            let _ = db::update_task_status(&self.pool, task_id, "cancelled");
            true
        } else {
            false
        }
    }

    pub async fn run_task(
        &self,
        task: Task,
        working_dir: String,
        prompt: String,
        settings: Settings,
        override_provider: Option<String>,
        override_model: Option<String>,
    ) -> Result<String, String> {
        let execution_id = format!("exec-{}", uuid::Uuid::new_v4());
        let (cancel_tx, mut cancel_rx) = tokio::sync::oneshot::channel::<()>();

        {
            let mut active = self.active_executions.lock().await;
            active.insert(task.id.clone(), cancel_tx);
        }

        // Determine provider and model
        let provider = override_provider
            .unwrap_or_else(|| settings.default_provider.clone());
        let model = override_model.unwrap_or_else(|| match provider.as_str() {
            "gemini" => settings.gemini_model.clone().unwrap_or_else(|| "gemini-2.5-flash".to_string()),
            "openai" => settings.openai_model.clone().unwrap_or_else(|| "gpt-4o".to_string()),
            "custom" => settings.custom_model.clone().unwrap_or_else(|| "deepseek-chat".to_string()),
            _ => "gpt-4o".to_string(),
        });

        let now = Utc::now().to_rfc3339();
        let execution = TaskExecution {
            id: execution_id.clone(),
            task_id: task.id.clone(),
            status: "running".to_string(),
            prompt: prompt.clone(),
            agent_mode: "pi_rpc".to_string(),
            provider: provider.clone(),
            model: model.clone(),
            logs: String::new(),
            tool_calls: "[]".to_string(),
            started_at: now,
            completed_at: None,
            error_message: None,
        };

        db::insert_task_execution(&self.pool, &execution)
            .map_err(|e| format!("DB error inserting execution: {}", e))?;
        db::update_task_status(&self.pool, &task.id, "running")
            .map_err(|e| format!("DB error updating task status: {}", e))?;

        let runner_clone = self.clone();
        let task_id = task.id.clone();
        let exec_id = execution_id.clone();

        tokio::spawn(async move {
            let result = runner_clone
                .execute_pi_rpc(
                    &exec_id,
                    &task_id,
                    &working_dir,
                    &prompt,
                    &settings,
                    &provider,
                    &model,
                    &mut cancel_rx,
                )
                .await;

            let mut active = runner_clone.active_executions.lock().await;
            active.remove(&task_id);

            let completed_at = Utc::now().to_rfc3339();
            match result {
                Ok((final_logs, tool_calls_json)) => {
                    let _ = db::update_task_execution(
                        &runner_clone.pool,
                        &exec_id,
                        "success",
                        &final_logs,
                        &tool_calls_json,
                        Some(&completed_at),
                        None,
                    );
                    let _ = db::update_task_status(&runner_clone.pool, &task_id, "success");

                    let _ = runner_clone.event_broadcaster.send(AgentLogEvent {
                        execution_id: exec_id.clone(),
                        task_id: task_id.clone(),
                        event_type: "done".to_string(),
                        message: "任务执行完成 (Task completed successfully)".to_string(),
                        tool_name: None,
                        tool_args: None,
                        tool_result: None,
                        timestamp: completed_at,
                    });
                }
                Err(err_msg) => {
                    let is_cancelled = err_msg.contains("cancelled") || err_msg.contains("已取消");
                    let status = if is_cancelled { "cancelled" } else { "failed" };

                    let _ = db::update_task_execution(
                        &runner_clone.pool,
                        &exec_id,
                        status,
                        &err_msg,
                        "[]",
                        Some(&completed_at),
                        Some(&err_msg),
                    );
                    let _ = db::update_task_status(&runner_clone.pool, &task_id, status);

                    let _ = runner_clone.event_broadcaster.send(AgentLogEvent {
                        execution_id: exec_id.clone(),
                        task_id: task_id.clone(),
                        event_type: if is_cancelled { "cancelled".to_string() } else { "error".to_string() },
                        message: err_msg,
                        tool_name: None,
                        tool_args: None,
                        tool_result: None,
                        timestamp: completed_at,
                    });
                }
            }
        });

        Ok(execution_id)
    }

    #[allow(clippy::too_many_arguments)]
    async fn execute_pi_rpc(
        &self,
        execution_id: &str,
        task_id: &str,
        working_dir: &str,
        prompt: &str,
        settings: &Settings,
        provider: &str,
        model: &str,
        cancel_rx: &mut tokio::sync::oneshot::Receiver<()>,
    ) -> Result<(String, String), String> {
        self.emit_log(
            execution_id,
            task_id,
            "info",
            &format!("启动 Pi Coding Agent (pi --mode rpc)... 工作目录: {}, 提供商: {}, 模型: {}", working_dir, provider, model),
            None,
            None,
            None,
        );

        // Prepare working directory
        let work_path = Path::new(working_dir);
        if !work_path.exists() {
            let _ = tokio::fs::create_dir_all(work_path).await;
        }

        // Build command to launch pi --mode rpc
        let mut cmd = Command::new("pi");
        cmd.arg("--mode").arg("rpc");
        cmd.arg("--no-session");
        cmd.current_dir(work_path);

        // Configure provider and model
        match provider {
            "gemini" => {
                cmd.arg("--provider").arg("google");
                cmd.arg("--model").arg(model);
                if let Some(key) = &settings.gemini_api_key {
                    cmd.env("GEMINI_API_KEY", key);
                }
            }
            "openai" => {
                cmd.arg("--provider").arg("openai");
                cmd.arg("--model").arg(model);
                if let Some(key) = &settings.openai_api_key {
                    cmd.env("OPENAI_API_KEY", key);
                }
                if let Some(base_url) = &settings.openai_base_url {
                    cmd.env("OPENAI_BASE_URL", base_url);
                }
            }
            "custom" => {
                if let Some(custom_name) = &settings.custom_provider_name {
                    let lower = custom_name.to_lowercase();
                    if lower.contains("deepseek") {
                        cmd.arg("--provider").arg("deepseek");
                        if let Some(key) = &settings.custom_api_key {
                            cmd.env("DEEPSEEK_API_KEY", key);
                        }
                    } else {
                        cmd.arg("--provider").arg("openai");
                        if let Some(key) = &settings.custom_api_key {
                            cmd.env("OPENAI_API_KEY", key);
                        }
                    }
                } else {
                    cmd.arg("--provider").arg("openai");
                    if let Some(key) = &settings.custom_api_key {
                        cmd.env("OPENAI_API_KEY", key);
                    }
                }
                if let Some(base_url) = &settings.custom_base_url {
                    cmd.env("OPENAI_BASE_URL", base_url);
                }
                cmd.arg("--model").arg(model);
            }
            _ => {
                cmd.arg("--provider").arg("openai");
                cmd.arg("--model").arg(model);
            }
        }

        cmd.stdin(Stdio::piped());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(e) => {
                let err = format!("无法启动 Pi CLI 进程 (pi --mode rpc): {}. 请确认已安装 @earendil-works/pi-coding-agent。", e);
                error!("{}", err);
                self.emit_log(execution_id, task_id, "error", &err, None, None, None);
                return Err(err);
            }
        };

        let mut stdin = child.stdin.take().ok_or("Failed to open stdin for Pi process")?;
        let stdout = child.stdout.take().ok_or("Failed to open stdout for Pi process")?;
        let stderr = child.stderr.take().ok_or("Failed to open stderr for Pi process")?;

        let mut stdout_reader = BufReader::new(stdout).lines();
        let mut stderr_reader = BufReader::new(stderr).lines();

        // Send prompt command to Pi RPC stdin
        let prompt_cmd = serde_json::json!({
            "id": format!("req-{}", execution_id),
            "type": "prompt",
            "message": prompt
        });

        let cmd_line = format!("{}\n", serde_json::to_string(&prompt_cmd).map_err(|e| e.to_string())?);
        if let Err(e) = stdin.write_all(cmd_line.as_bytes()).await {
            let err = format!("向 Pi Agent 发送指令失败: {}", e);
            self.emit_log(execution_id, task_id, "error", &err, None, None, None);
            let _ = child.kill().await;
            return Err(err);
        }
        let _ = stdin.flush().await;

        let mut accumulated_logs = String::new();
        let mut tool_calls: Vec<ToolCallRecord> = Vec::new();
        let mut active_tools: HashMap<String, ToolCallRecord> = HashMap::new();

        self.emit_log(execution_id, task_id, "agent_start", "Pi Agent 已就绪，开始处理任务流水线...", None, None, None);

        loop {
            tokio::select! {
                _ = &mut *cancel_rx => {
                    let abort_cmd = serde_json::json!({ "type": "abort" });
                    let _ = stdin.write_all(format!("{}\n", abort_cmd).as_bytes()).await;
                    let _ = stdin.flush().await;
                    let _ = child.kill().await;
                    self.emit_log(execution_id, task_id, "info", "收到取消指令，Pi Agent 任务已终止。", None, None, None);
                    return Err("任务已被用户取消 (Task was cancelled by user)".to_string());
                }

                line_res = stdout_reader.next_line() => {
                    match line_res {
                        Ok(Some(line)) => {
                            let trimmed = line.trim();
                            if trimmed.is_empty() {
                                continue;
                            }

                            // Try parsing JSON line from Pi RPC
                            if let Ok(val) = serde_json::from_str::<serde_json::Value>(trimmed) {
                                let event_type = val.get("type").and_then(|v| v.as_str()).unwrap_or("");

                                match event_type {
                                    "response" => {
                                        let success = val.get("success").and_then(|v| v.as_bool()).unwrap_or(true);
                                        if !success {
                                            let error_msg = val.get("error").and_then(|v| v.as_str()).unwrap_or("未知错误");
                                            accumulated_logs.push_str(&format!("[Pi RPC Error] {}\n", error_msg));
                                            self.emit_log(execution_id, task_id, "error", &format!("Pi 报错: {}", error_msg), None, None, None);
                                        }
                                    }
                                    "agent_start" => {
                                        self.emit_log(execution_id, task_id, "agent_start", "Pi Agent 开始执行...", None, None, None);
                                    }
                                    "turn_start" => {
                                        self.emit_log(execution_id, task_id, "info", "--- 开始新一轮思考与工具执行 (Turn Start) ---", None, None, None);
                                    }
                                    "message_update" => {
                                        if let Some(delta_obj) = val.get("assistantMessageEvent") {
                                            let delta_type = delta_obj.get("type").and_then(|v| v.as_str()).unwrap_or("");
                                            if delta_type == "text_delta" {
                                                if let Some(delta_text) = delta_obj.get("delta").and_then(|v| v.as_str()) {
                                                    accumulated_logs.push_str(delta_text);
                                                    self.emit_log(execution_id, task_id, "text_delta", delta_text, None, None, None);
                                                }
                                            } else if delta_type == "thinking_delta" {
                                                if let Some(delta_text) = delta_obj.get("delta").and_then(|v| v.as_str()) {
                                                    self.emit_log(execution_id, task_id, "text_delta", &format!("[思考] {}", delta_text), None, None, None);
                                                }
                                            }
                                        }
                                    }
                                    "tool_execution_start" => {
                                        let tool_call_id = val.get("toolCallId").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                                        let tool_name = val.get("toolName").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                                        let args = val.get("args").cloned().unwrap_or(serde_json::Value::Null);

                                        let record = ToolCallRecord {
                                            id: tool_call_id.clone(),
                                            name: tool_name.clone(),
                                            args: args.clone(),
                                            result: None,
                                            is_error: false,
                                            timestamp: Utc::now().to_rfc3339(),
                                        };
                                        active_tools.insert(tool_call_id, record);

                                        let msg = format!("调用 Pi 工具: [{}] 参数: {}", tool_name, args);
                                        accumulated_logs.push_str(&format!("\n>>> {}\n", msg));
                                        self.emit_log(execution_id, task_id, "tool_start", &msg, Some(tool_name), Some(args), None);
                                    }
                                    "tool_execution_update" => {
                                        let tool_name = val.get("toolName").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                                        let partial = val.get("partialResult").cloned().unwrap_or(serde_json::Value::Null);
                                        self.emit_log(execution_id, task_id, "tool_update", "工具执行进度更新...", Some(tool_name), None, Some(partial));
                                    }
                                    "tool_execution_end" => {
                                        let tool_call_id = val.get("toolCallId").and_then(|v| v.as_str()).unwrap_or("unknown");
                                        let tool_name = val.get("toolName").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                                        let result = val.get("result").cloned().unwrap_or(serde_json::Value::Null);
                                        let is_error = val.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);

                                        if let Some(mut record) = active_tools.remove(tool_call_id) {
                                            record.result = Some(result.clone());
                                            record.is_error = is_error;
                                            tool_calls.push(record);
                                        }

                                        let msg = format!("Pi 工具 [{}] 执行结束, 状态: {}", tool_name, if is_error { "失败 (Error)" } else { "成功 (Success)" });
                                        accumulated_logs.push_str(&format!("<<< {}\n", msg));
                                        self.emit_log(execution_id, task_id, "tool_end", &msg, Some(tool_name), None, Some(result));
                                    }
                                    "agent_end" => {
                                        self.emit_log(execution_id, task_id, "agent_end", "Pi Agent 已完成任务轮次。", None, None, None);
                                        break;
                                    }
                                    _ => {
                                        // Other events
                                    }
                                }
                            } else {
                                accumulated_logs.push_str(trimmed);
                                accumulated_logs.push('\n');
                                self.emit_log(execution_id, task_id, "info", trimmed, None, None, None);
                            }
                        }
                        Ok(None) => {
                            // EOF
                            break;
                        }
                        Err(e) => {
                            warn!("Error reading stdout from Pi RPC: {}", e);
                            break;
                        }
                    }
                }

                err_line_res = stderr_reader.next_line() => {
                    match err_line_res {
                        Ok(Some(line)) => {
                            let trimmed = line.trim();
                            if !trimmed.is_empty() {
                                accumulated_logs.push_str(&format!("[Pi Stderr] {}\n", trimmed));
                                self.emit_log(execution_id, task_id, "info", &format!("[Stderr] {}", trimmed), None, None, None);
                            }
                        }
                        Ok(None) => {}
                        Err(_) => {}
                    }
                }
            }
        }

        let _ = child.wait().await;
        let tool_calls_json = serde_json::to_string(&tool_calls).unwrap_or_else(|_| "[]".to_string());

        Ok((accumulated_logs, tool_calls_json))
    }

    fn emit_log(
        &self,
        execution_id: &str,
        task_id: &str,
        event_type: &str,
        message: &str,
        tool_name: Option<String>,
        tool_args: Option<serde_json::Value>,
        tool_result: Option<serde_json::Value>,
    ) {
        let event = AgentLogEvent {
            execution_id: execution_id.to_string(),
            task_id: task_id.to_string(),
            event_type: event_type.to_string(),
            message: message.to_string(),
            tool_name,
            tool_args,
            tool_result,
            timestamp: Utc::now().to_rfc3339(),
        };

        let _ = self.event_broadcaster.send(event);
    }
}
