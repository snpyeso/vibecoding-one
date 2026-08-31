use crate::agent::AgentRunner;
use crate::ai::{generate_requirement_ai, generate_task_from_requirement_ai};
use crate::db::{self, DbPool};
use crate::git::{
    get_git_status, git_clone, git_fetch, git_pull, sync_repo, test_ssh_connection, GitStatusInfo,
};
use crate::masking::{mask_secret, resolve_secret};
use crate::models::{
    ComposePromptRequest, ComposePromptResponse, CreateProjectRequest, CreatePromptRequest,
    CreateRequirementRequest, CreateTagRequest, CreateTaskRequest, DevelopLog, GenerateRequirementRequest,
    GenerateRequirementResponse, GenerateTaskRequest, GenerateTaskResponse, GitSyncResult,
    MaskedSettings, Project, ProjectRepo, Prompt, ReorderPromptsRequest, Requirement,
    RerunWithTagRequest, RunTaskRequest, Settings, Tag, Task, TestConnectionRequest,
    TestConnectionResponse, TestReport, TestSshConnectionRequest,
    TestSshConnectionResponse, UpdateProjectRequest, UpdatePromptRequest, UpdateRequirementRequest,
    UpdateSettingsRequest, UpdateTagRequest, UpdateTaskRequest,
};
use crate::prompt::compose_prompt_full;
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
        .route("/api/settings/test-ssh", post(test_ssh_connection_endpoint))
        // Projects & Multi-Git Repos
        .route("/api/projects", get(list_projects).post(create_project))
        .route(
            "/api/projects/:id",
            get(get_project).put(update_project).delete(delete_project),
        )
        .route("/api/projects/:id/repos", get(list_project_repos).post(create_project_repo))
        .route("/api/projects/:id/git/status", get(get_project_git_status))
        .route("/api/projects/:id/git/sync", post(sync_project_git))
        .route("/api/projects/:id/git/fetch", post(fetch_project_git))
        .route("/api/projects/:id/git/pull", post(pull_project_git))
        .route("/api/projects/:id/repos/:repo_id/git/status", get(get_project_repo_git_status))
        .route("/api/projects/:id/repos/:repo_id/git/sync", post(sync_project_repo_git))
        .route("/api/projects/:id/repos/:repo_id/git/fetch", post(fetch_project_repo_git))
        .route("/api/projects/:id/repos/:repo_id/git/pull", post(pull_project_repo_git))
        .route("/api/projects/:id/repos/:repo_id/git/clone", post(clone_project_repo_git))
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
        .route("/api/tasks/:id/develop-logs", get(list_task_develop_logs))
        .route("/api/tasks/:id/latest-untested-develop-log", get(get_task_latest_untested_develop_log))
        .route("/api/tasks/:id/test-reports", get(list_task_test_reports))
        .route("/api/develop-logs/:id", get(get_develop_log_by_id))
        .route("/api/test-reports/:id", get(get_test_report_by_id))
        // Tags (Requirement, Task, Test tags)
        .route("/api/tags", get(list_tags).post(create_tag))
        .route("/api/tags/:id", get(get_tag).put(update_tag).delete(delete_tag))
        .route("/api/tags/:id/close", put(close_tag))
        .route("/api/tags/:id/reopen", put(reopen_tag))
        .route("/api/tags/:id/rerun", post(rerun_with_tag))
        // Prompts (Project / Requirement / Task multi-prompts)
        .route("/api/prompts", get(list_prompts).post(create_prompt))
        .route("/api/prompts/reorder", put(reorder_prompts))
        .route(
            "/api/prompts/:id",
            get(get_prompt).put(update_prompt).delete(delete_prompt),
        )
        // AI Assistance (OpenAI / Gemini / Compatible HTTP API)
        .route("/api/ai/generate-requirement", post(ai_generate_requirement))
        .route("/api/ai/split-requirement", post(ai_split_requirement))
        .route("/api/ai/generate-task", post(ai_generate_task))
        .route("/api/ai/generate-tasks", post(ai_generate_tasks))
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
        "app": "vibecoding one",
        "version": "0.1.0",
        "pi_agent": "@earendil-works/pi-coding-agent",
        "execution_host": "local_deployment_host"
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

        ssh_key_path: s.ssh_key_path.clone(),
        ssh_has_key_path: s.ssh_key_path.as_ref().map(|k| !k.trim().is_empty()).unwrap_or(false),
        known_hosts_path: s.known_hosts_path.clone(),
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

    let resolve_opt_path = |sub: Option<String>, cur: Option<String>| match sub {
        Some(s) => {
            let t = s.trim();
            if t.is_empty() {
                None
            } else {
                Some(t.to_string())
            }
        }
        None => cur,
    };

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

        ssh_key_path: resolve_opt_path(payload.ssh_key_path, current.ssh_key_path),
        known_hosts_path: resolve_opt_path(payload.known_hosts_path, current.known_hosts_path),
    };

    db::update_settings(&state.pool, &new_settings)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(to_masked_settings(&new_settings)))
}

async fn test_ssh_connection_endpoint(
    State(state): State<AppState>,
    Json(payload): Json<TestSshConnectionRequest>,
) -> Json<TestSshConnectionResponse> {
    let mut settings = match db::get_settings(&state.pool) {
        Ok(s) => s,
        Err(e) => {
            return Json(TestSshConnectionResponse {
                success: false,
                message: format!("无法读取设置: {}", e),
                resolved_ssh_command: "ssh".to_string(),
            });
        }
    };

    if let Some(key) = payload.ssh_key_path {
        if !key.trim().is_empty() {
            settings.ssh_key_path = Some(key.trim().to_string());
        }
    }
    if let Some(kh) = payload.known_hosts_path {
        if !kh.trim().is_empty() {
            settings.known_hosts_path = Some(kh.trim().to_string());
        }
    }

    let target = payload.host.unwrap_or_else(|| "git@gitlab.com".to_string());
    match test_ssh_connection(&target, &settings).await {
        Ok((success, message, resolved_ssh_command)) => Json(TestSshConnectionResponse {
            success,
            message,
            resolved_ssh_command,
        }),
        Err(e) => Json(TestSshConnectionResponse {
            success: false,
            message: e,
            resolved_ssh_command: "ssh".to_string(),
        }),
    }
}

async fn test_connection(
    State(state): State<AppState>,
    Json(payload): Json<TestConnectionRequest>,
) -> Json<TestConnectionResponse> {
    let mut settings = match db::get_settings(&state.pool) {
        Ok(s) => s,
        Err(e) => {
            return Json(TestConnectionResponse {
                success: false,
                message: format!("无法获取设置: {}", e),
            })
        }
    };

    if payload.provider == "gitlab_ssh" || payload.provider == "ssh" {
        if let Some(key) = payload.ssh_key_path {
            if !key.trim().is_empty() {
                settings.ssh_key_path = Some(key.trim().to_string());
            }
        }
        if let Some(kh) = payload.known_hosts_path {
            if !kh.trim().is_empty() {
                settings.known_hosts_path = Some(kh.trim().to_string());
            }
        }
        let target = payload.host.unwrap_or_else(|| "git@gitlab.com".to_string());
        return match test_ssh_connection(&target, &settings).await {
            Ok((success, message, _cmd)) => Json(TestConnectionResponse { success, message }),
            Err(e) => Json(TestConnectionResponse { success: false, message: e }),
        };
    }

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
// Projects & Multi-Git Repos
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
    let project_id = format!("proj-{}", uuid::Uuid::new_v4());

    let mut repos = Vec::new();
    if let Some(repo_inputs) = payload.repos {
        for (idx, r) in repo_inputs.into_iter().enumerate() {
            repos.push(ProjectRepo {
                id: r.id.unwrap_or_else(|| format!("repo-{}", uuid::Uuid::new_v4())),
                project_id: project_id.clone(),
                label: r.label,
                git_url: r.git_url,
                branch: r.branch.unwrap_or_else(|| "main".to_string()),
                local_dir: r.local_dir,
                is_default: r.is_default.unwrap_or(idx == 0),
                created_at: now.clone(),
                updated_at: now.clone(),
            });
        }
    }

    if repos.is_empty() {
        let single_git = payload.git_url.unwrap_or_else(|| "https://github.com/snpyeso/vibecoding-one.git".to_string());
        let single_dir = payload.working_dir.unwrap_or_else(|| "/workspace/vibecoding-one".to_string());
        let single_branch = payload.branch.unwrap_or_else(|| "main".to_string());
        repos.push(ProjectRepo {
            id: format!("repo-{}", uuid::Uuid::new_v4()),
            project_id: project_id.clone(),
            label: "main".to_string(),
            git_url: single_git,
            branch: single_branch,
            local_dir: single_dir,
            is_default: true,
            created_at: now.clone(),
            updated_at: now.clone(),
        });
    }

    let default_repo = repos.iter().find(|r| r.is_default).unwrap_or(&repos[0]);

    let project = Project {
        id: project_id,
        name: payload.name,
        description: payload.description.unwrap_or_default(),
        git_url: default_repo.git_url.clone(),
        working_dir: default_repo.local_dir.clone(),
        branch: default_repo.branch.clone(),
        repos,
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

    let now = Utc::now().to_rfc3339();

    if let Some(name) = payload.name {
        project.name = name;
    }
    if let Some(desc) = payload.description {
        project.description = desc;
    }
    if let Some(status) = payload.status {
        project.status = status;
    }

    if let Some(repo_inputs) = payload.repos {
        let mut new_repos = Vec::new();
        for (idx, r) in repo_inputs.into_iter().enumerate() {
            new_repos.push(ProjectRepo {
                id: r.id.unwrap_or_else(|| format!("repo-{}", uuid::Uuid::new_v4())),
                project_id: project.id.clone(),
                label: r.label,
                git_url: r.git_url,
                branch: r.branch.unwrap_or_else(|| "main".to_string()),
                local_dir: r.local_dir,
                is_default: r.is_default.unwrap_or(idx == 0),
                created_at: now.clone(),
                updated_at: now.clone(),
            });
        }
        if !new_repos.is_empty() {
            project.repos = new_repos;
        }
    } else if let Some(git_url) = payload.git_url {
        project.git_url = git_url;
    }

    if let Some(working_dir) = payload.working_dir {
        project.working_dir = working_dir;
    }
    if let Some(branch) = payload.branch {
        project.branch = branch;
    }
    project.updated_at = now;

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

async fn list_project_repos(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<ProjectRepo>>, (StatusCode, String)> {
    let repos = db::list_project_repos(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(repos))
}

#[derive(Deserialize)]
struct CreateRepoInput {
    label: String,
    git_url: String,
    branch: Option<String>,
    local_dir: String,
    is_default: Option<bool>,
}

async fn create_project_repo(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<CreateRepoInput>,
) -> Result<Json<ProjectRepo>, (StatusCode, String)> {
    let now = Utc::now().to_rfc3339();
    let repo = ProjectRepo {
        id: format!("repo-{}", uuid::Uuid::new_v4()),
        project_id: id,
        label: payload.label,
        git_url: payload.git_url,
        branch: payload.branch.unwrap_or_else(|| "main".to_string()),
        local_dir: payload.local_dir,
        is_default: payload.is_default.unwrap_or(false),
        created_at: now.clone(),
        updated_at: now,
    };

    db::insert_project_repo(&state.pool, &repo)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(repo))
}

async fn get_project_git_status(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<GitStatusInfo>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "项目不存在".to_string()))?;

    let target_dir = project.repos.iter().find(|r| r.is_default).map(|r| r.local_dir.as_str())
        .unwrap_or(project.working_dir.as_str());

    let git_status = get_git_status(target_dir)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(git_status))
}

async fn sync_project_git(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<GitSyncResult>>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "项目不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut results = Vec::new();
    for repo in &project.repos {
        let res = sync_repo(repo, &settings).await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;
        results.push(res);
    }

    Ok(Json(results))
}

async fn fetch_project_git(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<GitSyncResult>>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "项目不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut results = Vec::new();
    for repo in &project.repos {
        let fetch_res = git_fetch(&repo.local_dir, Some("origin"), &settings).await;
        match fetch_res {
            Ok(msg) => results.push(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "fetched".to_string(),
                message: msg,
                success: true,
            }),
            Err(e) => results.push(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "fetch_failed".to_string(),
                message: e,
                success: false,
            }),
        }
    }

    Ok(Json(results))
}

async fn pull_project_git(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<GitSyncResult>>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "项目不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let mut results = Vec::new();
    for repo in &project.repos {
        let pull_res = git_pull(&repo.local_dir, Some("origin"), Some(&repo.branch), &settings).await;
        match pull_res {
            Ok(msg) => results.push(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "pulled".to_string(),
                message: msg,
                success: true,
            }),
            Err(e) => results.push(GitSyncResult {
                repo_id: repo.id.clone(),
                label: repo.label.clone(),
                local_dir: repo.local_dir.clone(),
                action: "pull_failed".to_string(),
                message: e,
                success: false,
            }),
        }
    }

    Ok(Json(results))
}

async fn get_project_repo_git_status(
    State(state): State<AppState>,
    Path((_proj_id, repo_id)): Path<(String, String)>,
) -> Result<Json<GitStatusInfo>, (StatusCode, String)> {
    let repo = db::get_project_repo(&state.pool, &repo_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "代码仓库不存在".to_string()))?;

    let git_status = get_git_status(&repo.local_dir)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(git_status))
}

async fn sync_project_repo_git(
    State(state): State<AppState>,
    Path((_proj_id, repo_id)): Path<(String, String)>,
) -> Result<Json<GitSyncResult>, (StatusCode, String)> {
    let repo = db::get_project_repo(&state.pool, &repo_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "代码仓库不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let res = sync_repo(&repo, &settings).await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(res))
}

async fn fetch_project_repo_git(
    State(state): State<AppState>,
    Path((_proj_id, repo_id)): Path<(String, String)>,
) -> Result<Json<GitSyncResult>, (StatusCode, String)> {
    let repo = db::get_project_repo(&state.pool, &repo_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "代码仓库不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let fetch_res = git_fetch(&repo.local_dir, Some("origin"), &settings).await;
    match fetch_res {
        Ok(msg) => Ok(Json(GitSyncResult {
            repo_id: repo.id,
            label: repo.label,
            local_dir: repo.local_dir,
            action: "fetched".to_string(),
            message: msg,
            success: true,
        })),
        Err(e) => Ok(Json(GitSyncResult {
            repo_id: repo.id,
            label: repo.label,
            local_dir: repo.local_dir,
            action: "fetch_failed".to_string(),
            message: e,
            success: false,
        })),
    }
}

async fn pull_project_repo_git(
    State(state): State<AppState>,
    Path((_proj_id, repo_id)): Path<(String, String)>,
) -> Result<Json<GitSyncResult>, (StatusCode, String)> {
    let repo = db::get_project_repo(&state.pool, &repo_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "代码仓库不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let pull_res = git_pull(&repo.local_dir, Some("origin"), Some(&repo.branch), &settings).await;
    match pull_res {
        Ok(msg) => Ok(Json(GitSyncResult {
            repo_id: repo.id,
            label: repo.label,
            local_dir: repo.local_dir,
            action: "pulled".to_string(),
            message: msg,
            success: true,
        })),
        Err(e) => Ok(Json(GitSyncResult {
            repo_id: repo.id,
            label: repo.label,
            local_dir: repo.local_dir,
            action: "pull_failed".to_string(),
            message: e,
            success: false,
        })),
    }
}

async fn clone_project_repo_git(
    State(state): State<AppState>,
    Path((_proj_id, repo_id)): Path<(String, String)>,
) -> Result<Json<GitSyncResult>, (StatusCode, String)> {
    let repo = db::get_project_repo(&state.pool, &repo_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "代码仓库不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let clone_res = git_clone(&repo.git_url, &repo.local_dir, Some(&repo.branch), &settings).await;
    match clone_res {
        Ok(msg) => Ok(Json(GitSyncResult {
            repo_id: repo.id,
            label: repo.label,
            local_dir: repo.local_dir,
            action: "cloned".to_string(),
            message: msg,
            success: true,
        })),
        Err(e) => Ok(Json(GitSyncResult {
            repo_id: repo.id,
            label: repo.label,
            local_dir: repo.local_dir,
            action: "clone_failed".to_string(),
            message: e,
            success: false,
        })),
    }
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

    let repo_ids = if let Some(ref rids) = payload.repo_ids {
        rids.clone()
    } else if let Some(ref rid) = payload.repo_id {
        vec![rid.clone()]
    } else {
        project.repos.iter().map(|r| r.id.clone()).collect()
    };

    let target_repos: Vec<ProjectRepo> = project.repos.iter()
        .filter(|r| repo_ids.contains(&r.id))
        .cloned()
        .collect();

    let final_repos = if target_repos.is_empty() {
        project.repos.clone()
    } else {
        target_repos
    };

    let mut task = Task {
        id: format!("task-{}", uuid::Uuid::new_v4()),
        project_id: payload.project_id,
        requirement_id: payload.requirement_id,
        repo_ids: if repo_ids.is_empty() { project.repos.iter().map(|r| r.id.clone()).collect() } else { repo_ids },
        title: payload.title,
        task_type: payload.task_type,
        description: payload.description,
        user_input: payload.user_input,
        status: "pending".to_string(),
        composed_prompt: None,
        created_at: now.clone(),
        updated_at: now,
    };

    // Auto compose prompt adhering strictly to prompt order: input -> task prompts -> req prompts -> project prompts (multi-git)
    let prompt = compose_prompt_full(
        task.user_input.as_deref(),
        None,
        &task,
        &task_prompts,
        requirement.as_ref(),
        &req_prompts,
        &project,
        &proj_prompts,
        &final_repos,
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
    if let Some(rids) = payload.repo_ids {
        task.repo_ids = rids;
    } else if let Some(rep_id) = payload.repo_id {
        task.repo_ids = if rep_id.trim().is_empty() { Vec::new() } else { vec![rep_id] };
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

    let target_repo_ids = payload.repo_ids.unwrap_or_else(|| {
        if let Some(ref rid) = payload.repo_id {
            vec![rid.clone()]
        } else if !task.repo_ids.is_empty() {
            task.repo_ids.clone()
        } else {
            project.repos.iter().map(|r| r.id.clone()).collect()
        }
    });

    let target_repos: Vec<ProjectRepo> = project.repos.iter()
        .filter(|r| target_repo_ids.contains(&r.id))
        .cloned()
        .collect();

    let final_repos = if target_repos.is_empty() {
        project.repos.clone()
    } else {
        target_repos
    };

    let prompt = compose_prompt_full(
        payload.user_input.as_deref(),
        payload.carrying_tag.as_deref(),
        &task,
        &task_prompts,
        requirement.as_ref(),
        &req_prompts,
        &project,
        &proj_prompts,
        &final_repos,
    );

    let should_persist = payload.persist.unwrap_or(true);
    if should_persist {
        task.composed_prompt = Some(prompt.clone());
        if let Some(ui) = payload.user_input {
            task.user_input = Some(ui);
        }
        if !target_repo_ids.is_empty() {
            task.repo_ids = target_repo_ids;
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

    let target_repo_ids = payload.repo_ids.unwrap_or_else(|| {
        if let Some(ref rid) = payload.repo_id {
            vec![rid.clone()]
        } else if !task.repo_ids.is_empty() {
            task.repo_ids.clone()
        } else {
            project.repos.iter().map(|r| r.id.clone()).collect()
        }
    });

    let target_repos: Vec<ProjectRepo> = project.repos.iter()
        .filter(|r| target_repo_ids.contains(&r.id))
        .cloned()
        .collect();

    let final_repos = if target_repos.is_empty() {
        project.repos.clone()
    } else {
        target_repos
    };

    let task_kind = payload.task_type.clone().unwrap_or_else(|| task.task_type.clone());
    let is_test = task_kind == "test";

    let tested_develop_log = if is_test {
        let log_res = if let Some(ref d_id) = payload.tested_develop_log_id {
            db::get_develop_log(&state.pool, d_id)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        } else {
            db::get_latest_untested_develop_log(&state.pool, &task.id)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        };

        if log_res.is_none() && payload.force != Some(true) {
            return Err((
                StatusCode::BAD_REQUEST,
                "当前任务暂无未测试的开发记录。请先点击「🌿 开发」生成代码改动与验证清单后再执行测试。".to_string(),
            ));
        }
        log_res
    } else {
        None
    };

    // Compose prompt according to the strict order: input -> task prompts -> req prompts -> project prompts (multi-git)
    let effective_input = if is_test {
        if let Some(ref dev_log) = tested_develop_log {
            let checklist_str = if !dev_log.checklist.is_empty() {
                dev_log.checklist.iter().map(|c| format!("- [ ] {}", c)).collect::<Vec<_>>().join("\n")
            } else {
                "- [ ] 验证代码改动与核心功能正常运行\n- [ ] 运行自动化测试套件确保无回归".to_string()
            };

            format!(
                "【针对最新开发记录进行验证测试】\n关联开发记录 ID: {}\n开发完成时间: {}\n关键改动信息概要:\n{}\n\n需要验证的验收清单:\n{}\n\n附加测试指令:\n{}",
                dev_log.id,
                dev_log.created_at,
                dev_log.summary,
                checklist_str,
                payload.user_input.as_deref().unwrap_or("执行自动化测试套件与规范验证")
            )
        } else {
            payload.user_input.as_deref().unwrap_or("执行自动化测试套件与规范验证").to_string()
        }
    } else {
        payload.user_input.as_deref().or(task.user_input.as_deref()).unwrap_or("").to_string()
    };

    let prompt = compose_prompt_full(
        if effective_input.trim().is_empty() { None } else { Some(&effective_input) },
        payload.carrying_tag.as_deref(),
        &task,
        &task_prompts,
        requirement.as_ref(),
        &req_prompts,
        &project,
        &proj_prompts,
        &final_repos,
    );

    // Persist composed prompt to task
    task.composed_prompt = Some(prompt.clone());
    if let Some(ui) = payload.user_input.clone() {
        task.user_input = Some(ui);
    }
    if !target_repo_ids.is_empty() {
        task.repo_ids = target_repo_ids;
    }
    task.updated_at = Utc::now().to_rfc3339();
    let _ = db::update_task(&state.pool, &task);

    let tested_dev_log_id = tested_develop_log.as_ref().map(|d| d.id.clone());

    let execution_id = state
        .runner
        .run_task(
            task,
            final_repos,
            project.working_dir.clone(),
            prompt,
            settings,
            payload.provider,
            payload.model,
            Some(task_kind.clone()),
            tested_dev_log_id.clone(),
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    Ok(Json(serde_json::json!({
        "success": true,
        "execution_id": execution_id,
        "task_type": task_kind,
        "tested_develop_log_id": tested_dev_log_id
    })))
}

async fn list_task_develop_logs(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<DevelopLog>>, (StatusCode, String)> {
    let logs = db::list_develop_logs(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(logs))
}

async fn get_task_latest_untested_develop_log(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Option<DevelopLog>>, (StatusCode, String)> {
    let log_opt = db::get_latest_untested_develop_log(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(log_opt))
}

async fn get_develop_log_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<DevelopLog>, (StatusCode, String)> {
    let log = db::get_develop_log(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "开发记录不存在".to_string()))?;
    Ok(Json(log))
}

async fn list_task_test_reports(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<TestReport>>, (StatusCode, String)> {
    let reports = db::list_test_reports(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(reports))
}

async fn get_test_report_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TestReport>, (StatusCode, String)> {
    let report = db::get_test_report(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "测试报告不存在".to_string()))?;
    Ok(Json(report))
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
// Tags (Requirement, Task, Test tags)
// -----------------------------------------------------------------------------
#[derive(Deserialize)]
struct ListTagsQuery {
    target_type: Option<String>,
    target_id: Option<String>,
    status: Option<String>,
}

async fn list_tags(
    State(state): State<AppState>,
    Query(query): Query<ListTagsQuery>,
) -> Result<Json<Vec<Tag>>, (StatusCode, String)> {
    let tags = db::list_tags(
        &state.pool,
        query.target_type.as_deref(),
        query.target_id.as_deref(),
        query.status.as_deref(),
    )
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(tags))
}

async fn get_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Tag>, (StatusCode, String)> {
    let tag = db::get_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "标签不存在".to_string()))?;
    Ok(Json(tag))
}

async fn create_tag(
    State(state): State<AppState>,
    Json(payload): Json<CreateTagRequest>,
) -> Result<Json<Tag>, (StatusCode, String)> {
    if payload.name.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "标签名称不能为空".to_string()));
    }
    let target_type = payload.target_type.trim();
    if target_type != "requirement" && target_type != "task" && target_type != "test" {
        return Err((StatusCode::BAD_REQUEST, "不支持的目标标签类型".to_string()));
    }
    let now = Utc::now().to_rfc3339();
    let tag = Tag {
        id: format!("tag-{}", uuid::Uuid::new_v4()),
        target_type: target_type.to_string(),
        target_id: payload.target_id,
        name: payload.name.trim().to_string(),
        color: payload.color.unwrap_or_else(|| "indigo".to_string()),
        status: "open".to_string(),
        created_by: payload.created_by.unwrap_or_else(|| "User".to_string()),
        created_at: now,
        closed_at: None,
    };

    db::insert_tag(&state.pool, &tag)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(tag))
}

async fn update_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTagRequest>,
) -> Result<Json<Tag>, (StatusCode, String)> {
    let mut tag = db::get_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "标签不存在".to_string()))?;

    if let Some(n) = payload.name {
        tag.name = n;
    }
    if let Some(c) = payload.color {
        tag.color = c;
    }
    if let Some(s) = payload.status {
        tag.status = s;
    }
    if payload.closed_at.is_some() {
        tag.closed_at = payload.closed_at;
    }

    db::update_tag(&state.pool, &tag)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    Ok(Json(tag))
}

async fn close_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Tag>, (StatusCode, String)> {
    db::close_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let tag = db::get_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "标签不存在".to_string()))?;

    Ok(Json(tag))
}

async fn reopen_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Tag>, (StatusCode, String)> {
    db::reopen_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let tag = db::get_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "标签不存在".to_string()))?;

    Ok(Json(tag))
}

async fn delete_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let deleted = db::delete_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    if deleted {
        Ok(Json(serde_json::json!({ "success": true })))
    } else {
        Err((StatusCode::NOT_FOUND, "标签不存在".to_string()))
    }
}

async fn rerun_with_tag(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<RerunWithTagRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let tag = db::get_tag(&state.pool, &id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "标签不存在".to_string()))?;

    let tag_name = payload.tag_name.unwrap_or(tag.name);

    match tag.target_type.as_str() {
        "task" => {
            let task = db::get_task(&state.pool, &tag.target_id)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                .ok_or((StatusCode::NOT_FOUND, "目标任务不存在".to_string()))?;

            let project = db::get_project(&state.pool, &task.project_id)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

            let requirement = if let Some(ref rid) = task.requirement_id {
                db::get_requirement(&state.pool, rid).ok().flatten()
            } else {
                None
            };

            let settings = db::get_settings(&state.pool)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

            let proj_prompts = db::list_prompts_for_owner(&state.pool, "project", &project.id).unwrap_or_default();
            let req_prompts = if let Some(ref req) = requirement {
                db::list_prompts_for_owner(&state.pool, "requirement", &req.id).unwrap_or_default()
            } else {
                Vec::new()
            };
            let task_prompts = db::list_prompts_for_owner(&state.pool, "task", &task.id).unwrap_or_default();

            let target_repo_ids = payload.repo_ids.unwrap_or_else(|| {
                if let Some(ref rid) = payload.repo_id {
                    vec![rid.clone()]
                } else if !task.repo_ids.is_empty() {
                    task.repo_ids.clone()
                } else {
                    project.repos.iter().map(|r| r.id.clone()).collect()
                }
            });

            let target_repos: Vec<ProjectRepo> = project.repos.iter()
                .filter(|r| target_repo_ids.contains(&r.id))
                .cloned()
                .collect();

            let final_repos = if target_repos.is_empty() {
                project.repos.clone()
            } else {
                target_repos
            };

            let prompt = compose_prompt_full(
                payload.user_input.as_deref().or(task.user_input.as_deref()),
                Some(&tag_name),
                &task,
                &task_prompts,
                requirement.as_ref(),
                &req_prompts,
                &project,
                &proj_prompts,
                &final_repos,
            );

            let mut updated_task = task.clone();
            updated_task.composed_prompt = Some(prompt.clone());
            if let Some(ui) = payload.user_input.clone() {
                updated_task.user_input = Some(ui);
            }
            if !target_repo_ids.is_empty() {
                updated_task.repo_ids = target_repo_ids;
            }
            updated_task.updated_at = Utc::now().to_rfc3339();
            let _ = db::update_task(&state.pool, &updated_task);

            let is_test = task.task_type == "test";
            let tested_dev_log_id = if is_test {
                db::get_latest_untested_develop_log(&state.pool, &task.id)
                    .ok()
                    .flatten()
                    .map(|d| d.id)
            } else {
                None
            };

            let execution_id = state
                .runner
                .run_task(
                    updated_task,
                    final_repos,
                    project.working_dir.clone(),
                    prompt,
                    settings,
                    payload.provider,
                    payload.model,
                    Some(task.task_type.clone()),
                    tested_dev_log_id,
                )
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

            Ok(Json(serde_json::json!({
                "success": true,
                "execution_id": execution_id,
                "carrying_tag": tag_name,
                "task_id": task.id
            })))
        }
        "requirement" => {
            // Find an existing task or create a test/develop task under this requirement
            let req = db::get_requirement(&state.pool, &tag.target_id)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                .ok_or((StatusCode::NOT_FOUND, "目标需求不存在".to_string()))?;

            let project = db::get_project(&state.pool, &req.project_id)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

            let existing_tasks = db::list_tasks(&state.pool, Some(&project.id), Some(&req.id))
                .unwrap_or_default();

            let task_to_run = if let Some(t) = existing_tasks.first() {
                t.clone()
            } else {
                let now = Utc::now().to_rfc3339();
                let default_repos = project.repos.iter().map(|r| r.id.clone()).collect();
                let new_task = Task {
                    id: format!("task-{}", uuid::Uuid::new_v4()),
                    project_id: project.id.clone(),
                    requirement_id: Some(req.id.clone()),
                    repo_ids: payload.repo_ids.clone().unwrap_or_else(|| payload.repo_id.clone().map(|r| vec![r]).unwrap_or(default_repos)),
                    title: format!("重跑需求验证 [{}]", tag_name),
                    task_type: "develop".to_string(),
                    description: format!("携带标签 [{}] 重新运行需求规格落地与验证。", tag_name),
                    user_input: payload.user_input.clone(),
                    status: "pending".to_string(),
                    composed_prompt: None,
                    created_at: now.clone(),
                    updated_at: now,
                };
                db::insert_task(&state.pool, &new_task)
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
                new_task
            };

            let settings = db::get_settings(&state.pool)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

            let proj_prompts = db::list_prompts_for_owner(&state.pool, "project", &project.id).unwrap_or_default();
            let req_prompts = db::list_prompts_for_owner(&state.pool, "requirement", &req.id).unwrap_or_default();
            let task_prompts = db::list_prompts_for_owner(&state.pool, "task", &task_to_run.id).unwrap_or_default();

            let target_repo_ids = payload.repo_ids.unwrap_or_else(|| {
                if let Some(ref rid) = payload.repo_id {
                    vec![rid.clone()]
                } else if !task_to_run.repo_ids.is_empty() {
                    task_to_run.repo_ids.clone()
                } else {
                    project.repos.iter().map(|r| r.id.clone()).collect()
                }
            });

            let target_repos: Vec<ProjectRepo> = project.repos.iter()
                .filter(|r| target_repo_ids.contains(&r.id))
                .cloned()
                .collect();

            let final_repos = if target_repos.is_empty() {
                project.repos.clone()
            } else {
                target_repos
            };

            let prompt = compose_prompt_full(
                payload.user_input.as_deref().or(task_to_run.user_input.as_deref()),
                Some(&tag_name),
                &task_to_run,
                &task_prompts,
                Some(&req),
                &req_prompts,
                &project,
                &proj_prompts,
                &final_repos,
            );

            let mut updated_task = task_to_run.clone();
            updated_task.composed_prompt = Some(prompt.clone());
            if !target_repo_ids.is_empty() {
                updated_task.repo_ids = target_repo_ids;
            }
            updated_task.updated_at = Utc::now().to_rfc3339();
            let _ = db::update_task(&state.pool, &updated_task);

            let execution_id = state
                .runner
                .run_task(
                    updated_task,
                    final_repos,
                    project.working_dir.clone(),
                    prompt,
                    settings,
                    payload.provider,
                    payload.model,
                    Some(task_to_run.task_type.clone()),
                    None,
                )
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

            Ok(Json(serde_json::json!({
                "success": true,
                "execution_id": execution_id,
                "carrying_tag": tag_name,
                "task_id": task_to_run.id
            })))
        }
        "test" => {
            let task = if let Ok(Some(t)) = db::get_task(&state.pool, &tag.target_id) {
                t
            } else if let Ok(Some(exec)) = db::get_task_execution(&state.pool, &tag.target_id) {
                db::get_task(&state.pool, &exec.task_id)
                    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                    .ok_or((StatusCode::NOT_FOUND, "测试关联的目标任务不存在".to_string()))?
            } else {
                return Err((StatusCode::NOT_FOUND, "目标测试关联任务不存在".to_string()));
            };

            let project = db::get_project(&state.pool, &task.project_id)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
                .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

            let requirement = if let Some(ref rid) = task.requirement_id {
                db::get_requirement(&state.pool, rid).ok().flatten()
            } else {
                None
            };

            let settings = db::get_settings(&state.pool)
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

            let proj_prompts = db::list_prompts_for_owner(&state.pool, "project", &project.id).unwrap_or_default();
            let req_prompts = if let Some(ref req) = requirement {
                db::list_prompts_for_owner(&state.pool, "requirement", &req.id).unwrap_or_default()
            } else {
                Vec::new()
            };
            let task_prompts = db::list_prompts_for_owner(&state.pool, "task", &task.id).unwrap_or_default();

            let target_repo_ids = payload.repo_ids.unwrap_or_else(|| {
                if let Some(ref rid) = payload.repo_id {
                    vec![rid.clone()]
                } else if !task.repo_ids.is_empty() {
                    task.repo_ids.clone()
                } else {
                    project.repos.iter().map(|r| r.id.clone()).collect()
                }
            });

            let target_repos: Vec<ProjectRepo> = project.repos.iter()
                .filter(|r| target_repo_ids.contains(&r.id))
                .cloned()
                .collect();

            let final_repos = if target_repos.is_empty() {
                project.repos.clone()
            } else {
                target_repos
            };

            let base_input = payload.user_input.as_deref()
                .or(task.user_input.as_deref())
                .unwrap_or("请执行当前工程自动化测试套件与规范验证。");

            let test_input = if base_input.contains("【自动化测试模式】") {
                base_input.to_string()
            } else {
                format!("【自动化测试模式】针对代码改动在宿主机工作目录运行测试套件与规范验证:\n{}", base_input)
            };

            let prompt = compose_prompt_full(
                Some(&test_input),
                Some(&tag_name),
                &task,
                &task_prompts,
                requirement.as_ref(),
                &req_prompts,
                &project,
                &proj_prompts,
                &final_repos,
            );

            let mut updated_task = task.clone();
            updated_task.composed_prompt = Some(prompt.clone());
            if let Some(ui) = payload.user_input.clone() {
                updated_task.user_input = Some(ui);
            }
            if !target_repo_ids.is_empty() {
                updated_task.repo_ids = target_repo_ids;
            }
            updated_task.updated_at = Utc::now().to_rfc3339();
            let _ = db::update_task(&state.pool, &updated_task);

            let tested_dev_log_id = db::get_latest_untested_develop_log(&state.pool, &task.id)
                .ok()
                .flatten()
                .map(|d| d.id);

            let execution_id = state
                .runner
                .run_task(
                    updated_task,
                    final_repos,
                    project.working_dir.clone(),
                    prompt,
                    settings,
                    payload.provider,
                    payload.model,
                    Some("test".to_string()),
                    tested_dev_log_id,
                )
                .await
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

            Ok(Json(serde_json::json!({
                "success": true,
                "execution_id": execution_id,
                "carrying_tag": tag_name,
                "task_id": task.id
            })))
        }
        _ => Err((StatusCode::BAD_REQUEST, "不支持的目标标签类型".to_string())),
    }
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

async fn ai_split_requirement(
    State(state): State<AppState>,
    Json(payload): Json<crate::models::SplitRequirementRequest>,
) -> Result<Json<Vec<Requirement>>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &payload.project_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

    let requirement = db::get_requirement(&state.pool, &payload.requirement_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "需求不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let sub_reqs = crate::ai::split_requirement_ai(&settings, &requirement, &project, payload.prompt.as_deref())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let mut created_reqs = Vec::new();
    let now = Utc::now().to_rfc3339();

    for r in sub_reqs {
        let req = Requirement {
            id: format!("req-{}", uuid::Uuid::new_v4()),
            project_id: project.id.clone(),
            title: r.title,
            content: r.content,
            priority: r.priority,
            status: "pending".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        db::insert_requirement(&state.pool, &req)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        for (idx, sp) in r.sample_prompts.into_iter().enumerate() {
            let p = Prompt {
                id: format!("prompt-{}", uuid::Uuid::new_v4()),
                owner_type: "requirement".to_string(),
                owner_id: req.id.clone(),
                sort_order: idx as i64,
                content: sp,
                created_at: now.clone(),
                updated_at: now.clone(),
            };
            let _ = db::insert_prompt(&state.pool, &p);
        }

        created_reqs.push(req);
    }

    Ok(Json(created_reqs))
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

async fn ai_generate_tasks(
    State(state): State<AppState>,
    Json(payload): Json<crate::models::GenerateTasksRequest>,
) -> Result<Json<Vec<Task>>, (StatusCode, String)> {
    let project = db::get_project(&state.pool, &payload.project_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::BAD_REQUEST, "关联项目不存在".to_string()))?;

    let requirement = db::get_requirement(&state.pool, &payload.requirement_id)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or((StatusCode::NOT_FOUND, "需求不存在".to_string()))?;

    let settings = db::get_settings(&state.pool)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

    let generated_tasks = crate::ai::generate_tasks_from_requirement_ai(
        &settings,
        Some(&requirement),
        &project,
        payload.prompt.as_deref(),
    )
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e))?;

    let proj_prompts = db::list_prompts_for_owner(&state.pool, "project", &project.id).unwrap_or_default();
    let req_prompts = db::list_prompts_for_owner(&state.pool, "requirement", &requirement.id).unwrap_or_default();

    let mut created_tasks = Vec::new();
    let now = Utc::now().to_rfc3339();

    for t_data in generated_tasks {
        let repo_ids = t_data.repo_ids.unwrap_or_else(|| project.repos.iter().map(|r| r.id.clone()).collect());
        let target_repos: Vec<ProjectRepo> = project.repos.iter()
            .filter(|r| repo_ids.contains(&r.id))
            .cloned()
            .collect();
        let final_repos = if target_repos.is_empty() { project.repos.clone() } else { target_repos };

        let mut task = Task {
            id: format!("task-{}", uuid::Uuid::new_v4()),
            project_id: project.id.clone(),
            requirement_id: Some(requirement.id.clone()),
            repo_ids,
            title: t_data.title,
            task_type: t_data.task_type,
            description: t_data.description,
            user_input: t_data.user_input,
            status: "pending".to_string(),
            composed_prompt: None,
            created_at: now.clone(),
            updated_at: now.clone(),
        };

        let mut task_prompts = Vec::new();
        for (idx, sp) in t_data.sample_prompts.into_iter().enumerate() {
            let p = Prompt {
                id: format!("prompt-{}", uuid::Uuid::new_v4()),
                owner_type: "task".to_string(),
                owner_id: task.id.clone(),
                sort_order: idx as i64,
                content: sp,
                created_at: now.clone(),
                updated_at: now.clone(),
            };
            let _ = db::insert_prompt(&state.pool, &p);
            task_prompts.push(p);
        }

        let prompt = compose_prompt_full(
            task.user_input.as_deref(),
            None,
            &task,
            &task_prompts,
            Some(&requirement),
            &req_prompts,
            &project,
            &proj_prompts,
            &final_repos,
        );
        task.composed_prompt = Some(prompt);

        db::insert_task(&state.pool, &task)
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;

        created_tasks.push(task);
    }

    Ok(Json(created_tasks))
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
