use crate::agent::AgentRunner;
use crate::ai::{generate_requirement_ai, generate_task_from_requirement_ai};
use crate::db::{self, DbPool};
use crate::git::{get_git_status, GitStatusInfo};
use crate::masking::{mask_secret, resolve_secret};
use crate::models::{
    ComposePromptRequest, ComposePromptResponse, CreateProjectRequest, CreatePromptRequest,
    CreateRequirementRequest, CreateTaskRequest, GenerateRequirementRequest,
    GenerateRequirementResponse, GenerateTaskRequest, GenerateTaskResponse, MaskedSettings,
    Project, Prompt, ReorderPromptsRequest, Requirement, RunTaskRequest, Settings, Task,
    TestConnectionRequest, TestConnectionResponse, UpdateProjectRequest, UpdatePromptRequest,
    UpdateRequirementRequest, UpdateSettingsRequest, UpdateTaskRequest,
};
use crate::prompt::compose_prompt;
use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{
        sse::{Event, KeepAlive, Sse},
        Json,
    },
    routing::{get, post, put},
    Router,
};
use chrono::Utc;
use futures_util::stream::Stream;
use serde::Deserialize;
use std::convert::Infallible;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub runner: AgentRunner,
}

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        // Health
        .route("/api/health", get(health_check))
        // Settings
        .route("/api/settings", get(get_settings).post(update_settings))
        .route("/api/settings/test", post(test_connection))
        // Projects
        .route("/api/projects", get(list_projects).post(create_project))
        .route(
            "/api/projects/:id",
            get(get_project).put(update_project).delete(delete_project),
        )
        .route("/api/projects/:id/git/status", get(get_project_git_status))
        // Requirements
        .route(
            "/api/requirements",
            get(list_requirements).post(create_requirement),
        )
        .route(
            "/api/requirements/:id",
            get(get_requirement)
                .put(update_requirement)
                .delete(delete_requirement),
        )
        // Tasks
        .route("/api/tasks", get(list_tasks).post(create_task))
        .route(
            "/api/tasks/:id",
            get(get_task).put(update_task).delete(delete_task),
        )
        .route("/api/tasks/:id/compose-prompt", post(compose_task_prompt))
        .route("/api/tasks/:id/run", post(run_task))
        .route("/api/tasks/:id/abort", post(abort_task))
        .route("/api/tasks/:id/executions", get(list_task_executions))
        // Prompts (Project / Requirement / Task multi-prompts)
        .route("/api/prompts", get(list_prompts).post(create_prompt))
        .route("/api/prompts/reorder", put(reorder_prompts))
        .route(
            "/api/prompts/:id",
            get(get_prompt).put(update_prompt).delete(delete_prompt),
        )
        // AI Assistance (OpenAI / Gemini / Compatible HTTP API)
        .route("/api/ai/generate-requirement", post(ai_generate_requirement))
        .route("/api/ai/generate-task", post(ai_generate_task))
        // Executions & SSE
        .route("/api/executions/:id", get(get_execution))
        .route("/api/executions/:id/events", get(stream_execution_events))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

// -----------------------------------------------------------------------------
// Health
// -----------------------------------------------------------------------------
async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "app": "DevForge",
        "version": "0.1.0",
        "pi_agent": "@earendil-works/pi-coding-agent"
    }))
}

// -----------------------------------------------------------------------------
// Settings
// -----------------------------------------------------------------------------
fn to_masked_settings(s: &Settings) -> MaskedSettings {
    MaskedSettings {
        gemini_api_key_masked: s.gemini_api_key.as_deref().map(mask_secret),
        gemini_has_key: s.gemini_api_key.as_ref().map(|k| !k.trim().is_empty()).unwrap_or(false),
        gemini_base_url: s.gemini_base_url.clone(),
        gemini_model: s.gemini_model.clone(),

        openai_api_key_masked: s.openai_api_key.as_deref().map(mask_secret),
        openai_has_key: s.openai_api_key.as_ref().map(|k| !k.trim().is_empty()).unwrap_or(false),
        openai_base_url: s.openai_base_url.clone(),
        openai_model: s.openai_model.clone(),

        custom_provider_name: s.custom_provider_name.clone(),
        custom_api_key_masked: s.custom_api_key.as_deref().map(mask_secret),
        custom_has_key: s.custom_api_key.as_ref().map(|k| !k.trim().is_empty()).unwrap_or(false),
        custom_base_url: s.custom_base_url.clone(),
        custom_model: s.custom_model.clone(),

        default_provider: s.default_provider.clone(),
        auto_commit: s.auto_commit,
    }
}

async fn get_settings(State(state): State<AppState>) -> Result<Json<MaskedSettings>, (StatusCode, String)> {
    let s = db::get_settings(&state.pool).map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(to_masked_settings(&s)))
}

async fn update_settings(
    State(state): State<AppState>,
    Json(payload): Json<UpdateSettingsRequest>,
) -> Result<Json<MaskedSettings>, (StatusCode, String)> {
    let current = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let new_settings = Settings {
        gemini_api_key: resolve_secret(payload.gemini_api_key.as_deref(), current.gemini_api_key.as_deref()),
        gemini_base_url: payload.gemini_base_url.or(current.gemini_base_url),
        gemini_model: payload.gemini_model.or(current.gemini_model),

        openai_api_key: resolve_secret(payload.openai_api_key.as_deref(), current.openai_api_key.as_deref()),
        openai_base_url: payload.openai_base_url.or(current.openai_base_url),
        openai_model: payload.openai_model.or(current.openai_model),

        custom_provider_name: payload.custom_provider_name.or(current.custom_provider_name),
        custom_api_key: resolve_secret(payload.custom_api_key.as_deref(), current.custom_api_key.as_deref()),
        custom_base_url: payload.custom_base_url.or(current.custom_base_url),
        custom_model: payload.custom_model.or(current.custom_model),

        default_provider: payload.default_provider.unwrap_or(current.default_provider),
        auto_commit: payload.auto_commit.unwrap_or(current.auto_commit),
    };

    db::update_settings(&state.pool, &new_settings)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(to_masked_settings(&new_settings)))
}

async fn test_connection(
    State(state): State<AppState>,
    Json(payload): Json<TestConnectionRequest>,
) -> Json<TestConnectionResponse> {
    let settings = match db::get_settings(&state.pool) {
        Ok(s) => s,
        Err(e) => {
            return Json(TestConnectionResponse {
                success: false,
                message: format!("无法获取设置: {}", e),
            })
        }
    };

    let (api_key, base_url) = match payload.provider.as_str() {
        "gemini" => (
            resolve_secret(payload.api_key.as_deref(), settings.gemini_api_key.as_deref()),
            payload.base_url.or(settings.gemini_base_url).unwrap_or_else(|| "https://generativelanguage.googleapis.com".to_string()),
        ),
        "openai" => (
            resolve_secret(payload.api_key.as_deref(), settings.openai_api_key.as_deref()),
            payload.base_url.or(settings.openai_base_url).unwrap_or_else(|| "https://api.openai.com/v1".to_string()),
        ),
        "custom" => (
            resolve_secret(payload.api_key.as_deref(), settings.custom_api_key.as_deref()),
            payload.base_url.or(settings.custom_base_url).unwrap_or_else(|| "https://api.deepseek.com/v1".to_string()),
        ),
        _ => (None, "".to_string()),
    };

    if api_key.is_none() || api_key.as_ref().unwrap().trim().is_empty() {
        return Json(TestConnectionResponse {
            success: false,
            message: "未配置 API Key，请先输入有效的密钥。".to_string(),
        });
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build();

    let client = match client {
        Ok(c) => c,
        Err(e) => {
            return Json(TestConnectionResponse {
                success: false,
                message: format!("创建网络请求客户端失败: {}", e),
            })
        }
    };

    // Test request based on provider
    let key = api_key.unwrap();
    let res = if payload.provider == "gemini" {
        let url = format!("{}/v1beta/models?key={}", base_url.trim_end_matches('/'), key);
        client.get(&url).send().await
    } else {
        let url = format!("{}/models", base_url.trim_end_matches('/'));
        client.get(&url).header("Authorization", format!("Bearer {}", key)).send().await
    };

    match res {
        Ok(resp) => {
            let status = resp.status();
            if status.is_success() {
                Json(TestConnectionResponse {
                    success: true,
                    message: format!("连接成功 (HTTP {}) - 服务商接口认证有效", status.as_u16()),
                })
            } else {
                let text = resp.text().await.unwrap_or_default();
                Json(TestConnectionResponse {
                    success: false,
                    message: format!("连接响应异常 (HTTP {}): {}", status.as_u16(), text),
                })
            }
        }
        Err(e) => Json(TestConnectionResponse {
            success: false,
            message: format!("网络连接超时或失败: {}", e),
        }),
    }
}

// -----------------------------------------------------------------------------
// Projects
// -----------------------------------------------------------------------------
async fn list_projects(State(state): State<AppState>) -> Result<Json<Vec<Project>>, (StatusCode, String)> {
    let projects = db::list_projects(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(projects))
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "项目不存在".to_string()))?;
    Ok(Json(project))
}

async fn create_project(
    State(state): State<AppState>,
    Json(payload): Json<CreateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let now = Utc::now().to_rfc3339();
    let working_dir = payload.working_dir.unwrap_or_else(|| "/workspace/vibecoding-one".to_string());
    let project = Project {
        id: format!("proj-{}", uuid::Uuid::new_v4()),
        name: payload.name,
        description: payload.description.unwrap_or_default(),
        git_url: payload.git_url,
        working_dir,
        branch: payload.branch.unwrap_or_else(|| "main".to_string()),
        status: "active".to_string(),
        created_at: now.clone(),
        updated_at: now,
    };

    db::insert_project(&state.pool, &project)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(project))
}

async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateProjectRequest>,
) -> Result<Json<Project>, (StatusCode, String)> {
    let mut project = db::get_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "项目不存在".to_string()))?;

    if let Some(name) = payload.name {
        project.name = name;
    }
    if let Some(desc) = payload.description {
        project.description = desc;
    }
    if let Some(git_url) = payload.git_url {
        project.git_url = git_url;
    }
    if let Some(working_dir) = payload.working_dir {
        project.working_dir = working_dir;
    }
    if let Some(branch) = payload.branch {
        project.branch = branch;
    }
    if let Some(status) = payload.status {
        project.status = status;
    }
    project.updated_at = Utc::now().to_rfc3339();

    db::update_project(&state.pool, &project)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(project))
}

async fn delete_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let deleted = db::delete_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(Json(serde_json::json!({ "success": true })))
    } else {
        Err((StatusCode::NOT_FOUND, "项目不存在".to_string()))
    }
}

async fn get_project_git_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<GitStatusInfo>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "项目不存在".to_string()))?;

    let git_status = get_git_status(&project.working_dir)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(git_status))
}

// -----------------------------------------------------------------------------
// Requirements
// -----------------------------------------------------------------------------
#[derive(Deserialize)]
struct ListReqQuery {
    project_id: Option<String>,
}

async fn list_requirements(
    State(state): State<AppState>,
    Query(query): Query<ListReqQuery>,
) -> Result<Json<Vec<Requirement>>, (StatusCode, String)> {
    let requirements = db::list_requirements(&state.pool, query.project_id.as_deref())
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(requirements))
}

async fn get_requirement(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Requirement>, (StatusCode, String)> {
    let req = db::get_requirement(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "需求不存在".to_string()))?;
    Ok(Json(req))
}

async fn create_requirement(
    State(state): State<AppState>,
    Json(payload): Json<CreateRequirementRequest>,
) -> Result<Json<Requirement>, (StatusCode, String)> {
    let now = Utc::now().to_rfc3339();
    let req = Requirement {
        id: format!("req-{}", uuid::Uuid::new_v4()),
        project_id: payload.project_id,
        title: payload.title,
        content: payload.content,
        priority: payload.priority.unwrap_or_else(|| "medium".to_string()),
        status: payload.status.unwrap_or_else(|| "pending".to_string()),
        created_at: now.clone(),
        updated_at: now,
    };

    db::insert_requirement(&state.pool, &req)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(req))
}

async fn update_requirement(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateRequirementRequest>,
) -> Result<Json<Requirement>, (StatusCode, String)> {
    let mut req = db::get_requirement(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "需求不存在".to_string()))?;

    if let Some(t) = payload.title {
        req.title = t;
    }
    if let Some(c) = payload.content {
        req.content = c;
    }
    if let Some(p) = payload.priority {
        req.priority = p;
    }
    if let Some(s) = payload.status {
        req.status = s;
    }
    req.updated_at = Utc::now().to_rfc3339();

    db::update_requirement(&state.pool, &req)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(req))
}

async fn delete_requirement(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let deleted = db::delete_requirement(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(Json(serde_json::json!({ "success": true })))
    } else {
        Err((StatusCode::NOT_FOUND, "需求不存在".to_string()))
    }
}

// -----------------------------------------------------------------------------
// Tasks
// -----------------------------------------------------------------------------
#[derive(Deserialize)]
struct ListTasksQuery {
    project_id: Option<String>,
    requirement_id: Option<String>,
}

async fn list_tasks(
    State(state): State<AppState>,
    Query(query): Query<ListTasksQuery>,
) -> Result<Json<Vec<Task>>, (StatusCode, String)> {
    let tasks = db::list_tasks(
        &state.pool,
        query.project_id.as_deref(),
        query.requirement_id.as_deref(),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(tasks))
}

async fn get_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Task>, (StatusCode, String)> {
    let task = db::get_task(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "任务不存在".to_string()))?;
    Ok(Json(task))
}

async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTaskRequest>,
) -> Result<Json<Task>, (StatusCode, String)> {
    let now = Utc::now().to_rfc3339();
    let project = db::get_project(&state.pool, &payload.project_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

    let requirement = if let Some(ref rid) = payload.requirement_id {
        db::get_requirement(&state.pool, rid)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    } else {
        None
    };

    let proj_prompts = db::list_prompts_for_owner(&state.pool, "project", &project.id)
        .unwrap_or_default();
    let req_prompts = if let Some(ref req) = requirement {
        db::list_prompts_for_owner(&state.pool, "requirement", &req.id).unwrap_or_default()
    } else {
        Vec::new()
    };
    let task_prompts = Vec::new(); // Initially empty

    let mut task = Task {
        id: format!("task-{}", uuid::Uuid::new_v4()),
        project_id: payload.project_id,
        requirement_id: payload.requirement_id,
        title: payload.title,
        task_type: payload.task_type,
        description: payload.description,
        user_input: payload.user_input,
        status: "pending".to_string(),
        composed_prompt: None,
        created_at: now.clone(),
        updated_at: now,
    };

    // Auto compose prompt adhering strictly to prompt order: input -> task prompts -> req prompts -> project prompts
    let prompt = compose_prompt(
        task.user_input.as_deref(),
        &task,
        &task_prompts,
        requirement.as_ref(),
        &req_prompts,
        &project,
        &proj_prompts,
    );
    task.composed_prompt = Some(prompt);

    db::insert_task(&state.pool, &task)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(task))
}

async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTaskRequest>,
) -> Result<Json<Task>, (StatusCode, String)> {
    let mut task = db::get_task(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "任务不存在".to_string()))?;

    if let Some(t) = payload.title {
        task.title = t;
    }
    if let Some(rid) = payload.requirement_id {
        task.requirement_id = if rid.trim().is_empty() { None } else { Some(rid) };
    }
    if let Some(tt) = payload.task_type {
        task.task_type = tt;
    }
    if let Some(desc) = payload.description {
        task.description = desc;
    }
    if let Some(ui) = payload.user_input {
        task.user_input = Some(ui);
    }
    if let Some(status) = payload.status {
        task.status = status;
    }
    if let Some(cp) = payload.composed_prompt {
        task.composed_prompt = Some(cp);
    }
    task.updated_at = Utc::now().to_rfc3339();

    db::update_task(&state.pool, &task)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(task))
}

async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let deleted = db::delete_task(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(Json(serde_json::json!({ "success": true })))
    } else {
        Err((StatusCode::NOT_FOUND, "任务不存在".to_string()))
    }
}

async fn compose_task_prompt(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ComposePromptRequest>,
) -> Result<Json<ComposePromptResponse>, (StatusCode, String)> {
    let mut task = db::get_task(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "任务不存在".to_string()))?;

    let project = db::get_project(&state.pool, &task.project_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

    let requirement = if let Some(ref rid) = task.requirement_id {
        db::get_requirement(&state.pool, rid)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    } else {
        None
    };

    let proj_prompts = db::list_prompts_for_owner(&state.pool, "project", &project.id)
        .unwrap_or_default();
    let req_prompts = if let Some(ref req) = requirement {
        db::list_prompts_for_owner(&state.pool, "requirement", &req.id).unwrap_or_default()
    } else {
        Vec::new()
    };
    let task_prompts = db::list_prompts_for_owner(&state.pool, "task", &task.id)
        .unwrap_or_default();

    let prompt = compose_prompt(
        payload.user_input.as_deref(),
        &task,
        &task_prompts,
        requirement.as_ref(),
        &req_prompts,
        &project,
        &proj_prompts,
    );

    let should_persist = payload.persist.unwrap_or(true);
    if should_persist {
        task.composed_prompt = Some(prompt.clone());
        if let Some(ui) = payload.user_input {
            task.user_input = Some(ui);
        }
        task.updated_at = Utc::now().to_rfc3339();
        let _ = db::update_task(&state.pool, &task);
    }

    Ok(Json(ComposePromptResponse {
        task_id: task.id,
        prompt,
        order: vec![
            "input".to_string(),
            "task".to_string(),
            "requirement".to_string(),
            "project".to_string(),
        ],
    }))
}

async fn run_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<RunTaskRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let mut task = db::get_task(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "任务不存在".to_string()))?;

    let project = db::get_project(&state.pool, &task.project_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

    let requirement = if let Some(ref rid) = task.requirement_id {
        db::get_requirement(&state.pool, rid)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    } else {
        None
    };

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let proj_prompts = db::list_prompts_for_owner(&state.pool, "project", &project.id)
        .unwrap_or_default();
    let req_prompts = if let Some(ref req) = requirement {
        db::list_prompts_for_owner(&state.pool, "requirement", &req.id).unwrap_or_default()
    } else {
        Vec::new()
    };
    let task_prompts = db::list_prompts_for_owner(&state.pool, "task", &task.id)
        .unwrap_or_default();

    // Compose prompt according to the strict order: input -> task prompts -> req prompts -> project prompts
    let prompt = compose_prompt(
        payload.user_input.as_deref().or(task.user_input.as_deref()),
        &task,
        &task_prompts,
        requirement.as_ref(),
        &req_prompts,
        &project,
        &proj_prompts,
    );

    // Persist composed prompt to task
    task.composed_prompt = Some(prompt.clone());
    if let Some(ui) = payload.user_input.clone() {
        task.user_input = Some(ui);
    }
    task.updated_at = Utc::now().to_rfc3339();
    let _ = db::update_task(&state.pool, &task);

    let execution_id = state
        .runner
        .run_task(
            task,
            project.working_dir,
            prompt,
            settings,
            payload.provider,
            payload.model,
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "execution_id": execution_id
    })))
}

async fn abort_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Json<serde_json::Value> {
    let aborted = state.runner.abort_task(&id).await;
    Json(serde_json::json!({ "success": aborted }))
}

async fn list_task_executions(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<crate::models::TaskExecution>>, (StatusCode, String)> {
    let executions = db::list_task_executions(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(executions))
}

// -----------------------------------------------------------------------------
// Prompts Management
// -----------------------------------------------------------------------------
#[derive(Deserialize)]
struct ListPromptsQuery {
    owner_type: Option<String>,
    owner_id: Option<String>,
}

async fn list_prompts(
    State(state): State<AppState>,
    Query(query): Query<ListPromptsQuery>,
) -> Result<Json<Vec<Prompt>>, (StatusCode, String)> {
    let prompts = db::list_prompts(
        &state.pool,
        query.owner_type.as_deref(),
        query.owner_id.as_deref(),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(prompts))
}

async fn get_prompt(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Prompt>, (StatusCode, String)> {
    let prompt = db::get_prompt(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "提示词不存在".to_string()))?;
    Ok(Json(prompt))
}

async fn create_prompt(
    State(state): State<AppState>,
    Json(payload): Json<CreatePromptRequest>,
) -> Result<Json<Prompt>, (StatusCode, String)> {
    let now = Utc::now().to_rfc3339();
    let current_prompts = db::list_prompts_for_owner(&state.pool, &payload.owner_type, &payload.owner_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let sort_order = payload
        .sort_order
        .unwrap_or(current_prompts.len() as i64);

    let prompt = Prompt {
        id: format!("prompt-{}", uuid::Uuid::new_v4()),
        owner_type: payload.owner_type,
        owner_id: payload.owner_id,
        sort_order,
        content: payload.content,
        created_at: now.clone(),
        updated_at: now,
    };

    db::insert_prompt(&state.pool, &prompt)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(prompt))
}

async fn update_prompt(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdatePromptRequest>,
) -> Result<Json<Prompt>, (StatusCode, String)> {
    let mut prompt = db::get_prompt(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "提示词不存在".to_string()))?;

    if let Some(so) = payload.sort_order {
        prompt.sort_order = so;
    }
    if let Some(c) = payload.content {
        prompt.content = c;
    }
    prompt.updated_at = Utc::now().to_rfc3339();

    db::update_prompt(&state.pool, &prompt)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(prompt))
}

async fn delete_prompt(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let deleted = db::delete_prompt(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(Json(serde_json::json!({ "success": true })))
    } else {
        Err((StatusCode::NOT_FOUND, "提示词不存在".to_string()))
    }
}

async fn reorder_prompts(
    State(state): State<AppState>,
    Json(payload): Json<ReorderPromptsRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    db::reorder_prompts(
        &state.pool,
        &payload.owner_type,
        &payload.owner_id,
        &payload.prompt_ids,
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(serde_json::json!({ "success": true })))
}

// -----------------------------------------------------------------------------
// AI Assistance (OpenAI / Gemini / Compatible HTTP API)
// -----------------------------------------------------------------------------
async fn ai_generate_requirement(
    State(state): State<AppState>,
    Json(payload): Json<GenerateRequirementRequest>,
) -> Result<Json<GenerateRequirementResponse>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &payload.project_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let res = generate_requirement_ai(&settings, &payload, &project.name, &project.description)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(res))
}

async fn ai_generate_task(
    State(state): State<AppState>,
    Json(payload): Json<GenerateTaskRequest>,
) -> Result<Json<GenerateTaskResponse>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &payload.project_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

    let requirement = if let Some(ref rid) = payload.requirement_id {
        db::get_requirement(&state.pool, rid)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    } else {
        None
    };

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let res = generate_task_from_requirement_ai(&settings, &payload, requirement.as_ref(), &project)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(res))
}

// -----------------------------------------------------------------------------
// Executions & SSE Stream
// -----------------------------------------------------------------------------
async fn get_execution(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<crate::models::TaskExecution>, (StatusCode, String)> {
    let exec = db::get_task_execution(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "执行记录不存在".to_string()))?;
    Ok(Json(exec))
}

async fn stream_execution_events(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let receiver = state.runner.subscribe();
    let stream = BroadcastStream::new(receiver).filter_map(move |item| {
        let event = match item {
            Ok(evt) => evt,
            Err(_) => return None,
        };

        if event.execution_id == id {
            let json_str = serde_json::to_string(&event).unwrap_or_default();
            Some(Ok(Event::default().data(json_str)))
        } else {
            None
        }
    });

    Sse::new(stream).keep_alive(KeepAlive::default())
}
