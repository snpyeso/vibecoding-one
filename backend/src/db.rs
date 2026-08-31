use crate::models::{
    Project, Prompt, Requirement, Settings, Task, TaskExecution,
};
use crate::prompt::compose_prompt;
use chrono::Utc;
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{params, OptionalExtension};
use std::sync::Arc;

pub type DbPool = Arc<Pool<SqliteConnectionManager>>;

pub fn create_pool(db_path: &str) -> DbPool {
    let manager = SqliteConnectionManager::file(db_path);
    let pool = Pool::builder()
        .max_size(10)
        .build(manager)
        .expect("Failed to create SQLite connection pool");
    Arc::new(pool)
}

pub fn init_db(pool: &DbPool) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("Failed to get DB connection from pool");

    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            gemini_api_key TEXT,
            gemini_base_url TEXT,
            gemini_model TEXT,
            openai_api_key TEXT,
            openai_base_url TEXT,
            openai_model TEXT,
            custom_provider_name TEXT,
            custom_api_key TEXT,
            custom_base_url TEXT,
            custom_model TEXT,
            default_provider TEXT NOT NULL DEFAULT 'openai',
            auto_commit INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            git_url TEXT NOT NULL,
            working_dir TEXT NOT NULL,
            branch TEXT NOT NULL DEFAULT 'main',
            status TEXT NOT NULL DEFAULT 'active',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS requirements (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            title TEXT NOT NULL,
            content TEXT NOT NULL,
            priority TEXT NOT NULL DEFAULT 'medium',
            status TEXT NOT NULL DEFAULT 'pending',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            requirement_id TEXT,
            title TEXT NOT NULL,
            task_type TEXT NOT NULL DEFAULT 'develop',
            description TEXT NOT NULL,
            user_input TEXT,
            status TEXT NOT NULL DEFAULT 'pending',
            composed_prompt TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE,
            FOREIGN KEY (requirement_id) REFERENCES requirements(id) ON DELETE SET NULL
        );

        CREATE TABLE IF NOT EXISTS task_executions (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'running',
            prompt TEXT NOT NULL,
            agent_mode TEXT NOT NULL DEFAULT 'pi_rpc',
            provider TEXT NOT NULL,
            model TEXT NOT NULL,
            logs TEXT NOT NULL DEFAULT '',
            tool_calls TEXT NOT NULL DEFAULT '[]',
            started_at TEXT NOT NULL,
            completed_at TEXT,
            error_message TEXT,
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS prompts (
            id TEXT PRIMARY KEY,
            owner_type TEXT NOT NULL,
            owner_id TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0,
            content TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_prompts_owner ON prompts (owner_type, owner_id, sort_order);
        "#,
    )?;

    // Ensure settings row exists
    let settings_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM settings WHERE id = 1",
        [],
        |r| r.get(0),
    )?;

    if settings_count == 0 {
        conn.execute(
            r#"
            INSERT INTO settings (
                id, gemini_api_key, gemini_base_url, gemini_model,
                openai_api_key, openai_base_url, openai_model,
                custom_provider_name, custom_api_key, custom_base_url, custom_model,
                default_provider, auto_commit
            ) VALUES (
                1, NULL, 'https://generativelanguage.googleapis.com', 'gemini-2.5-flash',
                NULL, 'https://api.openai.com/v1', 'gpt-4o',
                'DeepSeek', NULL, 'https://api.deepseek.com/v1', 'deepseek-chat',
                'openai', 0
            )
            "#,
            [],
        )?;
    }

    // Check if seed data should be inserted (Seed 1 project, 1 requirement, 2 tasks)
    let project_count: i64 = conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;

    if project_count == 0 {
        seed_data(&conn)?;
    }

    Ok(())
}

fn seed_data(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    let now = Utc::now().to_rfc3339();

    // 1. Seed Project
    let project = Project {
        id: "proj-devforge-001".to_string(),
        name: "DevForge 智能研发工作台".to_string(),
        description: "基于 Vue 3 + Vite + TS 与 Rust + SQLite 的敏捷研发管理平台，无缝驱动 Pi Coding Agent 执行全流程编码与测试。".to_string(),
        git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
        working_dir: "/workspace/vibecoding-one".to_string(),
        branch: "main".to_string(),
        status: "active".to_string(),
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    conn.execute(
        r#"
        INSERT INTO projects (id, name, description, git_url, working_dir, branch, status, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
        params![
            project.id,
            project.name,
            project.description,
            project.git_url,
            project.working_dir,
            project.branch,
            project.status,
            project.created_at,
            project.updated_at
        ],
    )?;

    // Seed Project Prompts
    let project_prompts = vec![
        Prompt {
            id: "prompt-devforge-proj-001".to_string(),
            owner_type: "project".to_string(),
            owner_id: project.id.clone(),
            sort_order: 0,
            content: "【项目工程规范】代码库基于 Rust 2021 edition 与 Vue 3 + TypeScript 敏捷架构，确保模块结构清晰，所有改动需提供完备的单元与集成测试。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        Prompt {
            id: "prompt-devforge-proj-002".to_string(),
            owner_type: "project".to_string(),
            owner_id: project.id.clone(),
            sort_order: 1,
            content: "【安全与密钥隔离】服务端 API 密钥严格脱敏保护，禁止在任何代码、文档或提交历史中硬编码明文密钥。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
    ];

    for p in &project_prompts {
        conn.execute(
            r#"
            INSERT INTO prompts (id, owner_type, owner_id, sort_order, content, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            params![p.id, p.owner_type, p.owner_id, p.sort_order, p.content, p.created_at, p.updated_at],
        )?;
    }

    // 2. Seed Requirement
    let requirement = Requirement {
        id: "req-devforge-001".to_string(),
        project_id: project.id.clone(),
        title: "Pi Coding Agent RPC 协议驱动与提示词流水线集成".to_string(),
        content: "1. 接入 @earendil-works/pi-coding-agent RPC 模式 (pi --mode rpc)。\n2. 统一调度内置工具 read/write/edit/bash 进行自动化开发与测试验证，严禁自制 diff 工具。\n3. 提示词组装严格遵循【input -> task -> requirement -> project】四级顺序并持久化存储。\n4. 服务端安全存储与脱敏展示 Gemini、OpenAI 及兼容协议 API 密钥。".to_string(),
        priority: "high".to_string(),
        status: "in_progress".to_string(),
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    conn.execute(
        r#"
        INSERT INTO requirements (id, project_id, title, content, priority, status, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        "#,
        params![
            requirement.id,
            requirement.project_id,
            requirement.title,
            requirement.content,
            requirement.priority,
            requirement.status,
            requirement.created_at,
            requirement.updated_at
        ],
    )?;

    // Seed Requirement Prompts
    let requirement_prompts = vec![
        Prompt {
            id: "prompt-devforge-req-001".to_string(),
            owner_type: "requirement".to_string(),
            owner_id: requirement.id.clone(),
            sort_order: 0,
            content: "【RPC 协议要求】Pi Coding Agent 通过 --mode rpc 启动，严格通过 stdin/stdout 解析 JSON 消息体与 tool_execution 事件流。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        Prompt {
            id: "prompt-devforge-req-002".to_string(),
            owner_type: "requirement".to_string(),
            owner_id: requirement.id.clone(),
            sort_order: 1,
            content: "【四级提示词装配准则】必须严格按照 1.附加输入 ➔ 2.任务级提示词 ➔ 3.需求级提示词 ➔ 4.项目级提示词顺序完整装配并写入 SQLite。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
    ];

    for p in &requirement_prompts {
        conn.execute(
            r#"
            INSERT INTO prompts (id, owner_type, owner_id, sort_order, content, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            params![p.id, p.owner_type, p.owner_id, p.sort_order, p.content, p.created_at, p.updated_at],
        )?;
    }

    // 3. Seed Task 1 (Develop)
    let task1_user_input = "遵循 Pi RPC 规范，解析 tool_execution_start/update/end 结构，实时推送工具调用事件。";
    let mut task1 = Task {
        id: "task-devforge-001".to_string(),
        project_id: project.id.clone(),
        requirement_id: Some(requirement.id.clone()),
        title: "实现 Pi Coding Agent RPC 交互与工具链事件监听".to_string(),
        task_type: "develop".to_string(),
        description: "在后端架构中编写 Pi RPC 进程桥接层，通过 stdin/stdout 与 pi --mode rpc 交互，捕获 read、write、edit、bash 工具事件并记录完整执行历史。".to_string(),
        user_input: Some(task1_user_input.to_string()),
        status: "pending".to_string(),
        composed_prompt: None,
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    let task1_prompts = vec![
        Prompt {
            id: "prompt-devforge-task1-001".to_string(),
            owner_type: "task".to_string(),
            owner_id: task1.id.clone(),
            sort_order: 0,
            content: "【开发约束】在 tokio 异步环境中管理 Pi CLI 子进程生命周期，支持用户随时主动 abort 中断执行。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        Prompt {
            id: "prompt-devforge-task1-002".to_string(),
            owner_type: "task".to_string(),
            owner_id: task1.id.clone(),
            sort_order: 1,
            content: "【工具调用捕获】精确捕获 read, write, edit, bash 四类工具调用的开始、参数、结果与错误标记，存入 tool_calls。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
    ];

    for p in &task1_prompts {
        conn.execute(
            r#"
            INSERT INTO prompts (id, owner_type, owner_id, sort_order, content, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            params![p.id, p.owner_type, p.owner_id, p.sort_order, p.content, p.created_at, p.updated_at],
        )?;
    }

    let prompt1 = compose_prompt(
        task1.user_input.as_deref(),
        &task1,
        &task1_prompts,
        Some(&requirement),
        &requirement_prompts,
        &project,
        &project_prompts,
    );
    task1.composed_prompt = Some(prompt1.clone());

    conn.execute(
        r#"
        INSERT INTO tasks (id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
        "#,
        params![
            task1.id,
            task1.project_id,
            task1.requirement_id,
            task1.title,
            task1.task_type,
            task1.description,
            task1.user_input,
            task1.status,
            task1.composed_prompt,
            task1.created_at,
            task1.updated_at
        ],
    )?;

    // 4. Seed Task 2 (Test)
    let task2_user_input = "执行严格的顺序校验测试 (assert input_pos < task_pos < req_pos < proj_pos) 以及密钥脱敏测试。";
    let mut task2 = Task {
        id: "task-devforge-002".to_string(),
        project_id: project.id.clone(),
        requirement_id: Some(requirement.id.clone()),
        title: "自动化测试套件：提示词顺序与服务端脱敏验证".to_string(),
        task_type: "test".to_string(),
        description: "编写单元测试与集成测试，覆盖提示词四级顺序、持久化字段完整性、SQLite 读写、设置项脱敏等核心功能。".to_string(),
        user_input: Some(task2_user_input.to_string()),
        status: "pending".to_string(),
        composed_prompt: None,
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    let task2_prompts = vec![
        Prompt {
            id: "prompt-devforge-task2-001".to_string(),
            owner_type: "task".to_string(),
            owner_id: task2.id.clone(),
            sort_order: 0,
            content: "【测试断言规范】编写 Rust 与 Vitest 双端测试，严格断言附加输入、任务提示词、需求提示词与项目提示词的位置索引单调递增。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        Prompt {
            id: "prompt-devforge-task2-002".to_string(),
            owner_type: "task".to_string(),
            owner_id: task2.id.clone(),
            sort_order: 1,
            content: "【脱敏断言规范】测试 resolve_secret 遇到掩码 sk-*** 时不覆盖原密钥，遇到新输入明文时正常更新。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
    ];

    for p in &task2_prompts {
        conn.execute(
            r#"
            INSERT INTO prompts (id, owner_type, owner_id, sort_order, content, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            "#,
            params![p.id, p.owner_type, p.owner_id, p.sort_order, p.content, p.created_at, p.updated_at],
        )?;
    }

    let prompt2 = compose_prompt(
        task2.user_input.as_deref(),
        &task2,
        &task2_prompts,
        Some(&requirement),
        &requirement_prompts,
        &project,
        &project_prompts,
    );
    task2.composed_prompt = Some(prompt2.clone());

    conn.execute(
        r#"
        INSERT INTO tasks (id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
        "#,
        params![
            task2.id,
            task2.project_id,
            task2.requirement_id,
            task2.title,
            task2.task_type,
            task2.description,
            task2.user_input,
            task2.status,
            task2.composed_prompt,
            task2.created_at,
            task2.updated_at
        ],
    )?;

    Ok(())
}

// -------------------------------------------------------------
// Database Queries and Mutations
// -------------------------------------------------------------

pub fn get_settings(pool: &DbPool) -> Result<Settings, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        r#"
        SELECT gemini_api_key, gemini_base_url, gemini_model,
               openai_api_key, openai_base_url, openai_model,
               custom_provider_name, custom_api_key, custom_base_url, custom_model,
               default_provider, auto_commit
        FROM settings WHERE id = 1
        "#,
        [],
        |row| {
            Ok(Settings {
                gemini_api_key: row.get(0)?,
                gemini_base_url: row.get(1)?,
                gemini_model: row.get(2)?,
                openai_api_key: row.get(3)?,
                openai_base_url: row.get(4)?,
                openai_model: row.get(5)?,
                custom_provider_name: row.get(6)?,
                custom_api_key: row.get(7)?,
                custom_base_url: row.get(8)?,
                custom_model: row.get(9)?,
                default_provider: row.get(10)?,
                auto_commit: row.get::<_, i64>(11)? != 0,
            })
        },
    )
}

pub fn update_settings(pool: &DbPool, settings: &Settings) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE settings SET
            gemini_api_key = ?1,
            gemini_base_url = ?2,
            gemini_model = ?3,
            openai_api_key = ?4,
            openai_base_url = ?5,
            openai_model = ?6,
            custom_provider_name = ?7,
            custom_api_key = ?8,
            custom_base_url = ?9,
            custom_model = ?10,
            default_provider = ?11,
            auto_commit = ?12
        WHERE id = 1
        "#,
        params![
            settings.gemini_api_key,
            settings.gemini_base_url,
            settings.gemini_model,
            settings.openai_api_key,
            settings.openai_base_url,
            settings.openai_model,
            settings.custom_provider_name,
            settings.custom_api_key,
            settings.custom_base_url,
            settings.custom_model,
            settings.default_provider,
            if settings.auto_commit { 1 } else { 0 }
        ],
    )?;
    Ok(())
}

// Projects
pub fn list_projects(pool: &DbPool) -> Result<Vec<Project>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut stmt = conn.prepare(
        "SELECT id, name, description, git_url, working_dir, branch, status, created_at, updated_at FROM projects ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Project {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            git_url: row.get(3)?,
            working_dir: row.get(4)?,
            branch: row.get(5)?,
            status: row.get(6)?,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
        })
    })?;

    let mut projects = Vec::new();
    for r in rows {
        projects.push(r?);
    }
    Ok(projects)
}

pub fn get_project(pool: &DbPool, id: &str) -> Result<Option<Project>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, name, description, git_url, working_dir, branch, status, created_at, updated_at FROM projects WHERE id = ?1",
        params![id],
        |row| {
            Ok(Project {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                git_url: row.get(3)?,
                working_dir: row.get(4)?,
                branch: row.get(5)?,
                status: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    ).optional()
}

pub fn insert_project(pool: &DbPool, project: &Project) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        INSERT INTO projects (id, name, description, git_url, working_dir, branch, status, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
        params![
            project.id,
            project.name,
            project.description,
            project.git_url,
            project.working_dir,
            project.branch,
            project.status,
            project.created_at,
            project.updated_at
        ],
    )?;
    Ok(())
}

pub fn update_project(pool: &DbPool, project: &Project) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE projects SET
            name = ?2,
            description = ?3,
            git_url = ?4,
            working_dir = ?5,
            branch = ?6,
            status = ?7,
            updated_at = ?8
        WHERE id = ?1
        "#,
        params![
            project.id,
            project.name,
            project.description,
            project.git_url,
            project.working_dir,
            project.branch,
            project.status,
            project.updated_at
        ],
    )?;
    Ok(())
}

pub fn delete_project(pool: &DbPool, id: &str) -> Result<bool, rusqlite::Error> {
    let _ = delete_prompts_by_owner(pool, "project", id);
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

// Requirements
pub fn list_requirements(pool: &DbPool, project_id: Option<&str>) -> Result<Vec<Requirement>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut requirements = Vec::new();

    if let Some(pid) = project_id {
        let mut stmt = conn.prepare(
            "SELECT id, project_id, title, content, priority, status, created_at, updated_at FROM requirements WHERE project_id = ?1 ORDER BY created_at DESC"
        )?;
        let rows = stmt.query_map(params![pid], |row| {
            Ok(Requirement {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                content: row.get(3)?,
                priority: row.get(4)?,
                status: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;
        for r in rows {
            requirements.push(r?);
        }
    } else {
        let mut stmt = conn.prepare(
            "SELECT id, project_id, title, content, priority, status, created_at, updated_at FROM requirements ORDER BY created_at DESC"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Requirement {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                content: row.get(3)?,
                priority: row.get(4)?,
                status: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;
        for r in rows {
            requirements.push(r?);
        }
    }

    Ok(requirements)
}

pub fn get_requirement(pool: &DbPool, id: &str) -> Result<Option<Requirement>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, project_id, title, content, priority, status, created_at, updated_at FROM requirements WHERE id = ?1",
        params![id],
        |row| {
            Ok(Requirement {
                id: row.get(0)?,
                project_id: row.get(1)?,
                title: row.get(2)?,
                content: row.get(3)?,
                priority: row.get(4)?,
                status: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
            })
        },
    ).optional()
}

pub fn insert_requirement(pool: &DbPool, requirement: &Requirement) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        INSERT INTO requirements (id, project_id, title, content, priority, status, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
        "#,
        params![
            requirement.id,
            requirement.project_id,
            requirement.title,
            requirement.content,
            requirement.priority,
            requirement.status,
            requirement.created_at,
            requirement.updated_at
        ],
    )?;
    Ok(())
}

pub fn update_requirement(pool: &DbPool, requirement: &Requirement) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE requirements SET
            title = ?2,
            content = ?3,
            priority = ?4,
            status = ?5,
            updated_at = ?6
        WHERE id = ?1
        "#,
        params![
            requirement.id,
            requirement.title,
            requirement.content,
            requirement.priority,
            requirement.status,
            requirement.updated_at
        ],
    )?;
    Ok(())
}

pub fn delete_requirement(pool: &DbPool, id: &str) -> Result<bool, rusqlite::Error> {
    let _ = delete_prompts_by_owner(pool, "requirement", id);
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM requirements WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

// Tasks
pub fn list_tasks(
    pool: &DbPool,
    project_id: Option<&str>,
    requirement_id: Option<&str>,
) -> Result<Vec<Task>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut tasks = Vec::new();

    let query = match (project_id, requirement_id) {
        (Some(_), Some(_)) => {
            "SELECT id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE project_id = ?1 AND requirement_id = ?2 ORDER BY created_at DESC"
        }
        (Some(_), None) => {
            "SELECT id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE project_id = ?1 ORDER BY created_at DESC"
        }
        (None, Some(_)) => {
            "SELECT id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE requirement_id = ?1 ORDER BY created_at DESC"
        }
        (None, None) => {
            "SELECT id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks ORDER BY created_at DESC"
        }
    };

    let mut stmt = conn.prepare(query)?;
    let mut rows = match (project_id, requirement_id) {
        (Some(pid), Some(rid)) => stmt.query(params![pid, rid])?,
        (Some(pid), None) => stmt.query(params![pid])?,
        (None, Some(rid)) => stmt.query(params![rid])?,
        (None, None) => stmt.query([])?,
    };

    while let Some(row) = rows.next()? {
        tasks.push(Task {
            id: row.get(0)?,
            project_id: row.get(1)?,
            requirement_id: row.get(2)?,
            title: row.get(3)?,
            task_type: row.get(4)?,
            description: row.get(5)?,
            user_input: row.get(6)?,
            status: row.get(7)?,
            composed_prompt: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        });
    }

    Ok(tasks)
}

pub fn get_task(pool: &DbPool, id: &str) -> Result<Option<Task>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE id = ?1",
        params![id],
        |row| {
            Ok(Task {
                id: row.get(0)?,
                project_id: row.get(1)?,
                requirement_id: row.get(2)?,
                title: row.get(3)?,
                task_type: row.get(4)?,
                description: row.get(5)?,
                user_input: row.get(6)?,
                status: row.get(7)?,
                composed_prompt: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        },
    ).optional()
}

pub fn insert_task(pool: &DbPool, task: &Task) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        INSERT INTO tasks (id, project_id, requirement_id, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
        "#,
        params![
            task.id,
            task.project_id,
            task.requirement_id,
            task.title,
            task.task_type,
            task.description,
            task.user_input,
            task.status,
            task.composed_prompt,
            task.created_at,
            task.updated_at
        ],
    )?;
    Ok(())
}

pub fn update_task(pool: &DbPool, task: &Task) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE tasks SET
            requirement_id = ?2,
            title = ?3,
            task_type = ?4,
            description = ?5,
            user_input = ?6,
            status = ?7,
            composed_prompt = ?8,
            updated_at = ?9
        WHERE id = ?1
        "#,
        params![
            task.id,
            task.requirement_id,
            task.title,
            task.task_type,
            task.description,
            task.user_input,
            task.status,
            task.composed_prompt,
            task.updated_at
        ],
    )?;
    Ok(())
}

pub fn update_task_status(pool: &DbPool, task_id: &str, status: &str) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE tasks SET status = ?2, updated_at = ?3 WHERE id = ?1",
        params![task_id, status, now],
    )?;
    Ok(())
}

pub fn delete_task(pool: &DbPool, id: &str) -> Result<bool, rusqlite::Error> {
    let _ = delete_prompts_by_owner(pool, "task", id);
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

// -------------------------------------------------------------
// Prompts (Project / Requirement / Task multi-prompts)
// -------------------------------------------------------------

pub fn list_prompts(
    pool: &DbPool,
    owner_type: Option<&str>,
    owner_id: Option<&str>,
) -> Result<Vec<Prompt>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut prompts = Vec::new();

    let query = match (owner_type, owner_id) {
        (Some(_), Some(_)) => {
            "SELECT id, owner_type, owner_id, sort_order, content, created_at, updated_at FROM prompts WHERE owner_type = ?1 AND owner_id = ?2 ORDER BY sort_order ASC, created_at ASC"
        }
        (Some(_), None) => {
            "SELECT id, owner_type, owner_id, sort_order, content, created_at, updated_at FROM prompts WHERE owner_type = ?1 ORDER BY sort_order ASC, created_at ASC"
        }
        (None, Some(_)) => {
            "SELECT id, owner_type, owner_id, sort_order, content, created_at, updated_at FROM prompts WHERE owner_id = ?1 ORDER BY sort_order ASC, created_at ASC"
        }
        (None, None) => {
            "SELECT id, owner_type, owner_id, sort_order, content, created_at, updated_at FROM prompts ORDER BY owner_type ASC, owner_id ASC, sort_order ASC"
        }
    };

    let mut stmt = conn.prepare(query)?;
    let mut rows = match (owner_type, owner_id) {
        (Some(ot), Some(oid)) => stmt.query(params![ot, oid])?,
        (Some(ot), None) => stmt.query(params![ot])?,
        (None, Some(oid)) => stmt.query(params![oid])?,
        (None, None) => stmt.query([])?,
    };

    while let Some(row) = rows.next()? {
        prompts.push(Prompt {
            id: row.get(0)?,
            owner_type: row.get(1)?,
            owner_id: row.get(2)?,
            sort_order: row.get(3)?,
            content: row.get(4)?,
            created_at: row.get(5)?,
            updated_at: row.get(6)?,
        });
    }

    Ok(prompts)
}

pub fn list_prompts_for_owner(
    pool: &DbPool,
    owner_type: &str,
    owner_id: &str,
) -> Result<Vec<Prompt>, rusqlite::Error> {
    list_prompts(pool, Some(owner_type), Some(owner_id))
}

pub fn get_prompt(pool: &DbPool, id: &str) -> Result<Option<Prompt>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, owner_type, owner_id, sort_order, content, created_at, updated_at FROM prompts WHERE id = ?1",
        params![id],
        |row| {
            Ok(Prompt {
                id: row.get(0)?,
                owner_type: row.get(1)?,
                owner_id: row.get(2)?,
                sort_order: row.get(3)?,
                content: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    ).optional()
}

pub fn insert_prompt(pool: &DbPool, prompt: &Prompt) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        INSERT INTO prompts (id, owner_type, owner_id, sort_order, content, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
        "#,
        params![
            prompt.id,
            prompt.owner_type,
            prompt.owner_id,
            prompt.sort_order,
            prompt.content,
            prompt.created_at,
            prompt.updated_at
        ],
    )?;
    Ok(())
}

pub fn update_prompt(pool: &DbPool, prompt: &Prompt) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE prompts SET
            sort_order = ?2,
            content = ?3,
            updated_at = ?4
        WHERE id = ?1
        "#,
        params![
            prompt.id,
            prompt.sort_order,
            prompt.content,
            prompt.updated_at
        ],
    )?;
    Ok(())
}

pub fn delete_prompt(pool: &DbPool, id: &str) -> Result<bool, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM prompts WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

pub fn delete_prompts_by_owner(
    pool: &DbPool,
    owner_type: &str,
    owner_id: &str,
) -> Result<usize, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute(
        "DELETE FROM prompts WHERE owner_type = ?1 AND owner_id = ?2",
        params![owner_type, owner_id],
    )?;
    Ok(affected)
}

pub fn reorder_prompts(
    pool: &DbPool,
    owner_type: &str,
    owner_id: &str,
    prompt_ids: &[String],
) -> Result<(), rusqlite::Error> {
    let mut conn = pool.get().expect("DB pool error");
    let tx = conn.transaction()?;
    let now = Utc::now().to_rfc3339();

    for (index, id) in prompt_ids.iter().enumerate() {
        tx.execute(
            "UPDATE prompts SET sort_order = ?1, updated_at = ?2 WHERE id = ?3 AND owner_type = ?4 AND owner_id = ?5",
            params![index as i64, now, id, owner_type, owner_id],
        )?;
    }

    tx.commit()?;
    Ok(())
}

// Task Executions
pub fn insert_task_execution(pool: &DbPool, execution: &TaskExecution) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        INSERT INTO task_executions (id, task_id, status, prompt, agent_mode, provider, model, logs, tool_calls, started_at, completed_at, error_message)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
        "#,
        params![
            execution.id,
            execution.task_id,
            execution.status,
            execution.prompt,
            execution.agent_mode,
            execution.provider,
            execution.model,
            execution.logs,
            execution.tool_calls,
            execution.started_at,
            execution.completed_at,
            execution.error_message
        ],
    )?;
    Ok(())
}

pub fn update_task_execution(
    pool: &DbPool,
    id: &str,
    status: &str,
    logs: &str,
    tool_calls: &str,
    completed_at: Option<&str>,
    error_message: Option<&str>,
) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE task_executions SET
            status = ?2,
            logs = ?3,
            tool_calls = ?4,
            completed_at = ?5,
            error_message = ?6
        WHERE id = ?1
        "#,
        params![id, status, logs, tool_calls, completed_at, error_message],
    )?;
    Ok(())
}

pub fn get_task_execution(pool: &DbPool, id: &str) -> Result<Option<TaskExecution>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, task_id, status, prompt, agent_mode, provider, model, logs, tool_calls, started_at, completed_at, error_message FROM task_executions WHERE id = ?1",
        params![id],
        |row| {
            Ok(TaskExecution {
                id: row.get(0)?,
                task_id: row.get(1)?,
                status: row.get(2)?,
                prompt: row.get(3)?,
                agent_mode: row.get(4)?,
                provider: row.get(5)?,
                model: row.get(6)?,
                logs: row.get(7)?,
                tool_calls: row.get(8)?,
                started_at: row.get(9)?,
                completed_at: row.get(10)?,
                error_message: row.get(11)?,
            })
        },
    ).optional()
}

pub fn list_task_executions(pool: &DbPool, task_id: &str) -> Result<Vec<TaskExecution>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut stmt = conn.prepare(
        "SELECT id, task_id, status, prompt, agent_mode, provider, model, logs, tool_calls, started_at, completed_at, error_message FROM task_executions WHERE task_id = ?1 ORDER BY started_at DESC"
    )?;
    let rows = stmt.query_map(params![task_id], |row| {
        Ok(TaskExecution {
            id: row.get(0)?,
            task_id: row.get(1)?,
            status: row.get(2)?,
            prompt: row.get(3)?,
            agent_mode: row.get(4)?,
            provider: row.get(5)?,
            model: row.get(6)?,
            logs: row.get(7)?,
            tool_calls: row.get(8)?,
            started_at: row.get(9)?,
            completed_at: row.get(10)?,
            error_message: row.get(11)?,
        })
    })?;

    let mut executions = Vec::new();
    for r in rows {
        executions.push(r?);
    }
    Ok(executions)
}
