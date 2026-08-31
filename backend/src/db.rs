use crate::models::{
    DevelopLog, Project, ProjectRepo, Prompt, Requirement, Settings, Tag, Task, TaskExecution,
    TestReport,
};
use crate::prompt::compose_prompt_full;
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
            auto_commit INTEGER NOT NULL DEFAULT 0,
            ssh_key_path TEXT,
            known_hosts_path TEXT
        );

        CREATE TABLE IF NOT EXISTS projects (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            git_url TEXT NOT NULL DEFAULT '',
            working_dir TEXT NOT NULL DEFAULT '',
            branch TEXT NOT NULL DEFAULT 'main',
            status TEXT NOT NULL DEFAULT 'active',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS project_repos (
            id TEXT PRIMARY KEY,
            project_id TEXT NOT NULL,
            label TEXT NOT NULL,
            git_url TEXT NOT NULL,
            branch TEXT NOT NULL DEFAULT 'main',
            local_dir TEXT NOT NULL,
            is_default INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_project_repos_pid ON project_repos (project_id);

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
            repo_ids TEXT NOT NULL DEFAULT '[]',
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

        CREATE TABLE IF NOT EXISTS tags (
            id TEXT PRIMARY KEY,
            target_type TEXT NOT NULL,
            target_id TEXT NOT NULL,
            name TEXT NOT NULL,
            color TEXT NOT NULL DEFAULT 'indigo',
            status TEXT NOT NULL DEFAULT 'open',
            created_by TEXT NOT NULL DEFAULT 'User',
            created_at TEXT NOT NULL,
            closed_at TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_tags_target ON tags (target_type, target_id, status);

        CREATE TABLE IF NOT EXISTS task_executions (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            kind TEXT NOT NULL DEFAULT 'develop',
            status TEXT NOT NULL DEFAULT 'running',
            prompt TEXT NOT NULL,
            agent_mode TEXT NOT NULL DEFAULT 'pi_rpc',
            provider TEXT NOT NULL,
            model TEXT NOT NULL,
            logs TEXT NOT NULL DEFAULT '',
            tool_calls TEXT NOT NULL DEFAULT '[]',
            summary_json TEXT,
            tested_by_execution_id TEXT,
            tested_develop_execution_id TEXT,
            started_at TEXT NOT NULL,
            completed_at TEXT,
            error_message TEXT,
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS develop_logs (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            execution_id TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'success',
            summary TEXT NOT NULL,
            checklist_json TEXT NOT NULL DEFAULT '[]',
            tested_by_execution_id TEXT,
            tested_at TEXT,
            created_at TEXT NOT NULL,
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
            FOREIGN KEY (execution_id) REFERENCES task_executions(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_develop_logs_task ON develop_logs (task_id, created_at DESC);

        CREATE TABLE IF NOT EXISTS test_reports (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL,
            execution_id TEXT NOT NULL,
            develop_execution_id TEXT,
            develop_log_id TEXT,
            status TEXT NOT NULL DEFAULT 'success',
            title TEXT NOT NULL,
            summary TEXT NOT NULL,
            passed_items_json TEXT NOT NULL DEFAULT '[]',
            failed_items_json TEXT NOT NULL DEFAULT '[]',
            rectification_items_json TEXT NOT NULL DEFAULT '[]',
            created_at TEXT NOT NULL,
            FOREIGN KEY (task_id) REFERENCES tasks(id) ON DELETE CASCADE,
            FOREIGN KEY (execution_id) REFERENCES task_executions(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_test_reports_task ON test_reports (task_id, created_at DESC);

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

    // Safe migration: add repo_ids / repo_id column if tasks table was created before
    let _ = conn.execute("ALTER TABLE tasks ADD COLUMN repo_ids TEXT DEFAULT '[]'", []);
    let _ = conn.execute("ALTER TABLE tasks ADD COLUMN repo_id TEXT", []);
    let _ = conn.execute("ALTER TABLE settings ADD COLUMN ssh_key_path TEXT", []);
    let _ = conn.execute("ALTER TABLE settings ADD COLUMN known_hosts_path TEXT", []);
    let _ = conn.execute("ALTER TABLE task_executions ADD COLUMN kind TEXT DEFAULT 'develop'", []);
    let _ = conn.execute("ALTER TABLE task_executions ADD COLUMN summary_json TEXT", []);
    let _ = conn.execute("ALTER TABLE task_executions ADD COLUMN tested_by_execution_id TEXT", []);
    let _ = conn.execute("ALTER TABLE task_executions ADD COLUMN tested_develop_execution_id TEXT", []);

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
                default_provider, auto_commit, ssh_key_path, known_hosts_path
            ) VALUES (
                1, NULL, 'https://generativelanguage.googleapis.com', 'gemini-2.5-flash',
                NULL, 'https://api.openai.com/v1', 'gpt-4o',
                'DeepSeek', NULL, 'https://api.deepseek.com/v1', 'deepseek-chat',
                'openai', 0, NULL, NULL
            )
            "#,
            [],
        )?;
    }

    // Check if seed data should be inserted (Seed 1 project with multi repos, 1 requirement, 2 tasks, sample tags)
    let project_count: i64 = conn.query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))?;

    if project_count == 0 {
        seed_data(&conn)?;
    }

    Ok(())
}

fn seed_data(conn: &rusqlite::Connection) -> Result<(), rusqlite::Error> {
    let now = Utc::now().to_rfc3339();

    // 1. Seed Project (Multi-Git Repositories)
    let project = Project {
        id: "proj-devforge-001".to_string(),
        name: "vibecoding one 智能研发工作台".to_string(),
        description: "基于 Vue 3 + Vite + TS 与 Rust + SQLite 的敏捷研发管理平台，无缝驱动宿主机 Pi Coding Agent (RPC模式) 执行全流程多代码库编码与测试。".to_string(),
        git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
        working_dir: "/workspace/vibecoding-one".to_string(),
        branch: "main".to_string(),
        repos: vec![
            ProjectRepo {
                id: "repo-seed-001".to_string(),
                project_id: "proj-devforge-001".to_string(),
                label: "frontend".to_string(),
                git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
                branch: "main".to_string(),
                local_dir: "/workspace/vibecoding-one/frontend".to_string(),
                is_default: true,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
            ProjectRepo {
                id: "repo-seed-002".to_string(),
                project_id: "proj-devforge-001".to_string(),
                label: "backend".to_string(),
                git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
                branch: "main".to_string(),
                local_dir: "/workspace/vibecoding-one/backend".to_string(),
                is_default: false,
                created_at: now.clone(),
                updated_at: now.clone(),
            },
        ],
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

    for repo in &project.repos {
        conn.execute(
            r#"
            INSERT INTO project_repos (id, project_id, label, git_url, branch, local_dir, is_default, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                repo.id,
                repo.project_id,
                repo.label,
                repo.git_url,
                repo.branch,
                repo.local_dir,
                if repo.is_default { 1 } else { 0 },
                repo.created_at,
                repo.updated_at
            ],
        )?;
    }

    // Seed Project Prompts
    let project_prompts = vec![
        Prompt {
            id: "prompt-devforge-proj-001".to_string(),
            owner_type: "project".to_string(),
            owner_id: project.id.clone(),
            sort_order: 0,
            content: "【项目工程规范】代码库支持多 Git 仓库（前端 Vue 3 与后端 Rust 2021），确保模块结构清晰，所有改动需提供完备的单元与集成测试。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        Prompt {
            id: "prompt-devforge-proj-002".to_string(),
            owner_type: "project".to_string(),
            owner_id: project.id.clone(),
            sort_order: 1,
            content: "【安全与宿主机执行】Pi Agent RPC 直接运行于当前部署宿主机，服务端 API 密钥严格脱敏保护，禁止在任何代码中硬编码明文。".to_string(),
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
        title: "Pi Coding Agent RPC 协议驱动与多仓库流水线集成".to_string(),
        content: "1. 接入宿主机 @earendil-works/pi-coding-agent RPC 模式 (pi --mode rpc)。\n2. 统一调度内置工具 read/write/edit/bash 进行自动化开发与测试验证。\n3. 支持多 Git 代码库协同（frontend / backend）。\n4. 提示词组装严格遵循【input -> task -> requirement -> project】四级顺序并持久化存储。\n5. 支持需求、任务与测试标签体系，支持开放标签重跑与历史记录底部归档。".to_string(),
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
            content: "【RPC 协议要求】Pi Coding Agent 通过 --mode rpc 启动并运行于宿主机，严格通过 stdin/stdout 解析 JSON 消息体与 tool_execution 事件流。".to_string(),
            created_at: now.clone(),
            updated_at: now.clone(),
        },
        Prompt {
            id: "prompt-devforge-req-002".to_string(),
            owner_type: "requirement".to_string(),
            owner_id: requirement.id.clone(),
            sort_order: 1,
            content: "【四级提示词装配准则】必须严格按照 1.附加输入 ➔ 2.任务级提示词 ➔ 3.需求级提示词 ➔ 4.项目级提示词（含多Git配置）顺序完整装配并写入 SQLite。".to_string(),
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
    let task1_user_input = "遵循 Pi RPC 规范，在宿主机本地目录执行开发，实时推送工具调用事件。";
    let mut task1 = Task {
        id: "task-devforge-001".to_string(),
        project_id: project.id.clone(),
        requirement_id: Some(requirement.id.clone()),
        repo_ids: vec!["repo-seed-001".to_string(), "repo-seed-002".to_string()],
        title: "实现 Pi Coding Agent RPC 交互与多代码库桥接".to_string(),
        task_type: "develop".to_string(),
        description: "在后端架构中编写 Pi RPC 进程桥接层，通过 stdin/stdout 与宿主机 pi --mode rpc 交互，捕获 read、write、edit、bash 工具事件并记录完整执行历史。".to_string(),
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
            content: "【开发约束】在 tokio 异步环境中管理宿主机 Pi CLI 子进程生命周期，支持用户随时主动 abort 中断执行。".to_string(),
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

    let prompt1 = compose_prompt_full(
        task1.user_input.as_deref(),
        None,
        &task1,
        &task1_prompts,
        Some(&requirement),
        &requirement_prompts,
        &project,
        &project_prompts,
        &project.repos,
    );
    task1.composed_prompt = Some(prompt1.clone());

    conn.execute(
        r#"
        INSERT INTO tasks (id, project_id, requirement_id, repo_ids, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
        "#,
        params![
            task1.id,
            task1.project_id,
            task1.requirement_id,
            serde_json::to_string(&task1.repo_ids).unwrap_or_else(|_| "[]".to_string()),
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
    let task2_user_input = "执行严格的顺序校验测试 (assert input_pos < task_pos < req_pos < proj_pos) 以及多仓库与标签测试。";
    let mut task2 = Task {
        id: "task-devforge-002".to_string(),
        project_id: project.id.clone(),
        requirement_id: Some(requirement.id.clone()),
        repo_ids: vec!["repo-seed-001".to_string(), "repo-seed-002".to_string()],
        title: "自动化测试套件：多仓库、标签流转与四级顺序验证".to_string(),
        task_type: "test".to_string(),
        description: "编写单元测试与集成测试，覆盖提示词四级顺序、多 Git 仓库切换、标签开启重跑与关闭归档等核心功能。".to_string(),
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
            content: "【多仓库与标签规范】测试多 Git 仓库独立配置及标签开放/关闭/重跑完整生命周期。".to_string(),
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

    let prompt2 = compose_prompt_full(
        task2.user_input.as_deref(),
        None,
        &task2,
        &task2_prompts,
        Some(&requirement),
        &requirement_prompts,
        &project,
        &project_prompts,
        &project.repos,
    );
    task2.composed_prompt = Some(prompt2.clone());

    conn.execute(
        r#"
        INSERT INTO tasks (id, project_id, requirement_id, repo_ids, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
        "#,
        params![
            task2.id,
            task2.project_id,
            task2.requirement_id,
            serde_json::to_string(&task2.repo_ids).unwrap_or_else(|_| "[]".to_string()),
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

    // 5. Seed Tags
    let seed_tags = vec![
        Tag {
            id: "tag-seed-001".to_string(),
            target_type: "requirement".to_string(),
            target_id: requirement.id.clone(),
            name: "multi-git-v1".to_string(),
            color: "indigo".to_string(),
            status: "open".to_string(),
            created_by: "Architecture".to_string(),
            created_at: now.clone(),
            closed_at: None,
        },
        Tag {
            id: "tag-seed-002".to_string(),
            target_type: "task".to_string(),
            target_id: task1.id.clone(),
            name: "pi-rpc-bridge".to_string(),
            color: "sage".to_string(),
            status: "open".to_string(),
            created_by: "DevLead".to_string(),
            created_at: now.clone(),
            closed_at: None,
        },
        Tag {
            id: "tag-seed-003".to_string(),
            target_type: "task".to_string(),
            target_id: task2.id.clone(),
            name: "prompt-order-v1".to_string(),
            color: "ochre".to_string(),
            status: "closed".to_string(),
            created_by: "QA".to_string(),
            created_at: now.clone(),
            closed_at: Some(now.clone()),
        },
    ];

    for t in &seed_tags {
        conn.execute(
            r#"
            INSERT INTO tags (id, target_type, target_id, name, color, status, created_by, created_at, closed_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                t.id,
                t.target_type,
                t.target_id,
                t.name,
                t.color,
                t.status,
                t.created_by,
                t.created_at,
                t.closed_at
            ],
        )?;
    }

    // 6. Seed Initial Develop Execution & Develop Log for Task 1
    let seed_exec_id = "exec-seed-dev-001".to_string();
    let seed_summary = "实现 Pi RPC 进程子进程桥接逻辑，支持标准 stdin/stdout JSONL 流式通信。捕获 read、write、edit、bash 工具调用生命周期与参数并持久化。".to_string();
    let seed_checklist = vec![
        "验证 Pi RPC 子进程能在宿主机目录正常拉起".to_string(),
        "验证 read / write / edit / bash 工具调用事件正常记录到 DB".to_string(),
        "验证 SSE 事件流能够实时向前端推送".to_string(),
    ];
    let seed_checklist_json = serde_json::to_string(&seed_checklist).unwrap_or_else(|_| "[]".to_string());

    conn.execute(
        r#"
        INSERT INTO task_executions (
            id, task_id, kind, status, prompt, agent_mode, provider, model, logs, tool_calls, summary_json, tested_by_execution_id, tested_develop_execution_id, started_at, completed_at, error_message
        ) VALUES (?1, ?2, 'develop', 'success', ?3, 'pi_rpc', 'openai', 'gpt-4o', 'Pi Agent executed successfully.', '[]', ?4, NULL, NULL, ?5, ?5, NULL)
        "#,
        params![
            seed_exec_id,
            task1.id,
            prompt1,
            seed_summary,
            now
        ],
    )?;

    conn.execute(
        r#"
        INSERT INTO develop_logs (
            id, task_id, execution_id, status, summary, checklist_json, tested_by_execution_id, tested_at, created_at
        ) VALUES (?1, ?2, ?3, 'success', ?4, ?5, NULL, NULL, ?6)
        "#,
        params![
            "devlog-seed-001",
            task1.id,
            seed_exec_id,
            seed_summary,
            seed_checklist_json,
            now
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
               default_provider, auto_commit, ssh_key_path, known_hosts_path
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
                ssh_key_path: row.get(12)?,
                known_hosts_path: row.get(13)?,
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
            auto_commit = ?12,
            ssh_key_path = ?13,
            known_hosts_path = ?14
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
            if settings.auto_commit { 1 } else { 0 },
            settings.ssh_key_path,
            settings.known_hosts_path
        ],
    )?;
    Ok(())
}

// Projects & Multi-Git Repos
pub fn list_project_repos(pool: &DbPool, project_id: &str) -> Result<Vec<ProjectRepo>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut stmt = conn.prepare(
        "SELECT id, project_id, label, git_url, branch, local_dir, is_default, created_at, updated_at FROM project_repos WHERE project_id = ?1 ORDER BY is_default DESC, created_at ASC"
    )?;
    let rows = stmt.query_map(params![project_id], |row| {
        Ok(ProjectRepo {
            id: row.get(0)?,
            project_id: row.get(1)?,
            label: row.get(2)?,
            git_url: row.get(3)?,
            branch: row.get(4)?,
            local_dir: row.get(5)?,
            is_default: row.get::<_, i64>(6)? != 0,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
        })
    })?;

    let mut repos = Vec::new();
    for r in rows {
        repos.push(r?);
    }
    Ok(repos)
}

pub fn get_project_repo(pool: &DbPool, id: &str) -> Result<Option<ProjectRepo>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, project_id, label, git_url, branch, local_dir, is_default, created_at, updated_at FROM project_repos WHERE id = ?1",
        params![id],
        |row| {
            Ok(ProjectRepo {
                id: row.get(0)?,
                project_id: row.get(1)?,
                label: row.get(2)?,
                git_url: row.get(3)?,
                branch: row.get(4)?,
                local_dir: row.get(5)?,
                is_default: row.get::<_, i64>(6)? != 0,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    ).optional()
}

pub fn insert_project_repo(pool: &DbPool, repo: &ProjectRepo) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        INSERT INTO project_repos (id, project_id, label, git_url, branch, local_dir, is_default, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
        params![
            repo.id,
            repo.project_id,
            repo.label,
            repo.git_url,
            repo.branch,
            repo.local_dir,
            if repo.is_default { 1 } else { 0 },
            repo.created_at,
            repo.updated_at
        ],
    )?;
    Ok(())
}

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
            repos: Vec::new(),
            status: row.get(6)?,
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
        })
    })?;

    let mut projects = Vec::new();
    for r in rows {
        let mut proj = r?;
        proj.repos = list_project_repos(pool, &proj.id)?;
        if proj.repos.is_empty() && !proj.git_url.is_empty() {
            // Provide virtual primary repo fallback
            proj.repos.push(ProjectRepo {
                id: format!("repo-default-{}", proj.id),
                project_id: proj.id.clone(),
                label: "main".to_string(),
                git_url: proj.git_url.clone(),
                branch: proj.branch.clone(),
                local_dir: proj.working_dir.clone(),
                is_default: true,
                created_at: proj.created_at.clone(),
                updated_at: proj.updated_at.clone(),
            });
        }
        projects.push(proj);
    }
    Ok(projects)
}

pub fn get_project(pool: &DbPool, id: &str) -> Result<Option<Project>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let proj_opt = conn.query_row(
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
                repos: Vec::new(),
                status: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    ).optional()?;

    if let Some(mut proj) = proj_opt {
        proj.repos = list_project_repos(pool, &proj.id)?;
        if proj.repos.is_empty() && !proj.git_url.is_empty() {
            proj.repos.push(ProjectRepo {
                id: format!("repo-default-{}", proj.id),
                project_id: proj.id.clone(),
                label: "main".to_string(),
                git_url: proj.git_url.clone(),
                branch: proj.branch.clone(),
                local_dir: proj.working_dir.clone(),
                is_default: true,
                created_at: proj.created_at.clone(),
                updated_at: proj.updated_at.clone(),
            });
        }
        Ok(Some(proj))
    } else {
        Ok(None)
    }
}

pub fn insert_project(pool: &DbPool, project: &Project) -> Result<(), rusqlite::Error> {
    let mut conn = pool.get().expect("DB pool error");
    let tx = conn.transaction()?;

    let primary_git_url = project.repos.iter().find(|r| r.is_default).or(project.repos.first())
        .map(|r| r.git_url.clone()).unwrap_or_else(|| project.git_url.clone());
    let primary_local_dir = project.repos.iter().find(|r| r.is_default).or(project.repos.first())
        .map(|r| r.local_dir.clone()).unwrap_or_else(|| project.working_dir.clone());
    let primary_branch = project.repos.iter().find(|r| r.is_default).or(project.repos.first())
        .map(|r| r.branch.clone()).unwrap_or_else(|| project.branch.clone());

    tx.execute(
        r#"
        INSERT INTO projects (id, name, description, git_url, working_dir, branch, status, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
        params![
            project.id,
            project.name,
            project.description,
            primary_git_url,
            primary_local_dir,
            primary_branch,
            project.status,
            project.created_at,
            project.updated_at
        ],
    )?;

    for repo in &project.repos {
        tx.execute(
            r#"
            INSERT INTO project_repos (id, project_id, label, git_url, branch, local_dir, is_default, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            "#,
            params![
                repo.id,
                repo.project_id,
                repo.label,
                repo.git_url,
                repo.branch,
                repo.local_dir,
                if repo.is_default { 1 } else { 0 },
                repo.created_at,
                repo.updated_at
            ],
        )?;
    }

    tx.commit()?;
    Ok(())
}

pub fn update_project(pool: &DbPool, project: &Project) -> Result<(), rusqlite::Error> {
    let mut conn = pool.get().expect("DB pool error");
    let tx = conn.transaction()?;

    let primary_git_url = project.repos.iter().find(|r| r.is_default).or(project.repos.first())
        .map(|r| r.git_url.clone()).unwrap_or_else(|| project.git_url.clone());
    let primary_local_dir = project.repos.iter().find(|r| r.is_default).or(project.repos.first())
        .map(|r| r.local_dir.clone()).unwrap_or_else(|| project.working_dir.clone());
    let primary_branch = project.repos.iter().find(|r| r.is_default).or(project.repos.first())
        .map(|r| r.branch.clone()).unwrap_or_else(|| project.branch.clone());

    tx.execute(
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
            primary_git_url,
            primary_local_dir,
            primary_branch,
            project.status,
            project.updated_at
        ],
    )?;

    if !project.repos.is_empty() {
        tx.execute("DELETE FROM project_repos WHERE project_id = ?1", params![project.id])?;
        for repo in &project.repos {
            tx.execute(
                r#"
                INSERT INTO project_repos (id, project_id, label, git_url, branch, local_dir, is_default, created_at, updated_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                "#,
                params![
                    repo.id,
                    repo.project_id,
                    repo.label,
                    repo.git_url,
                    repo.branch,
                    repo.local_dir,
                    if repo.is_default { 1 } else { 0 },
                    repo.created_at,
                    repo.updated_at
                ],
            )?;
        }
    }

    tx.commit()?;
    Ok(())
}

pub fn delete_project(pool: &DbPool, id: &str) -> Result<bool, rusqlite::Error> {
    let _ = delete_prompts_by_owner(pool, "project", id);
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM projects WHERE id = ?1", params![id])?;
    let _ = conn.execute("DELETE FROM project_repos WHERE project_id = ?1", params![id]);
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
    let _ = delete_tags_by_target(pool, "requirement", id);
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM requirements WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

pub(crate) fn parse_repo_ids_str(raw: Option<String>) -> Vec<String> {
    match raw {
        Some(s) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                Vec::new()
            } else if trimmed.starts_with('[') {
                serde_json::from_str::<Vec<String>>(trimmed).unwrap_or_default()
            } else {
                trimmed
                    .split(',')
                    .map(|x| x.trim().to_string())
                    .filter(|x| !x.is_empty())
                    .collect()
            }
        }
        None => Vec::new(),
    }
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
            "SELECT id, project_id, requirement_id, COALESCE(repo_ids, repo_id, '[]'), title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE project_id = ?1 AND requirement_id = ?2 ORDER BY created_at DESC"
        }
        (Some(_), None) => {
            "SELECT id, project_id, requirement_id, COALESCE(repo_ids, repo_id, '[]'), title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE project_id = ?1 ORDER BY created_at DESC"
        }
        (None, Some(_)) => {
            "SELECT id, project_id, requirement_id, COALESCE(repo_ids, repo_id, '[]'), title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE requirement_id = ?1 ORDER BY created_at DESC"
        }
        (None, None) => {
            "SELECT id, project_id, requirement_id, COALESCE(repo_ids, repo_id, '[]'), title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks ORDER BY created_at DESC"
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
        let raw_repos: Option<String> = row.get(3)?;
        tasks.push(Task {
            id: row.get(0)?,
            project_id: row.get(1)?,
            requirement_id: row.get(2)?,
            repo_ids: parse_repo_ids_str(raw_repos),
            title: row.get(4)?,
            task_type: row.get(5)?,
            description: row.get(6)?,
            user_input: row.get(7)?,
            status: row.get(8)?,
            composed_prompt: row.get(9)?,
            created_at: row.get(10)?,
            updated_at: row.get(11)?,
        });
    }

    Ok(tasks)
}

pub fn get_task(pool: &DbPool, id: &str) -> Result<Option<Task>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, project_id, requirement_id, COALESCE(repo_ids, repo_id, '[]'), title, task_type, description, user_input, status, composed_prompt, created_at, updated_at FROM tasks WHERE id = ?1",
        params![id],
        |row| {
            let raw_repos: Option<String> = row.get(3)?;
            Ok(Task {
                id: row.get(0)?,
                project_id: row.get(1)?,
                requirement_id: row.get(2)?,
                repo_ids: parse_repo_ids_str(raw_repos),
                title: row.get(4)?,
                task_type: row.get(5)?,
                description: row.get(6)?,
                user_input: row.get(7)?,
                status: row.get(8)?,
                composed_prompt: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        },
    ).optional()
}

pub fn insert_task(pool: &DbPool, task: &Task) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let repo_ids_json = serde_json::to_string(&task.repo_ids).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        r#"
        INSERT INTO tasks (id, project_id, requirement_id, repo_ids, title, task_type, description, user_input, status, composed_prompt, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
        "#,
        params![
            task.id,
            task.project_id,
            task.requirement_id,
            repo_ids_json,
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
    let repo_ids_json = serde_json::to_string(&task.repo_ids).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        r#"
        UPDATE tasks SET
            requirement_id = ?2,
            repo_ids = ?3,
            title = ?4,
            task_type = ?5,
            description = ?6,
            user_input = ?7,
            status = ?8,
            composed_prompt = ?9,
            updated_at = ?10
        WHERE id = ?1
        "#,
        params![
            task.id,
            task.requirement_id,
            repo_ids_json,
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
    let _ = delete_tags_by_target(pool, "task", id);
    let _ = delete_tags_by_target(pool, "test", id);
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM tasks WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

// -------------------------------------------------------------
// Tags (Requirement, Task, Test tags)
// -------------------------------------------------------------

pub fn list_tags(
    pool: &DbPool,
    target_type: Option<&str>,
    target_id: Option<&str>,
    status: Option<&str>,
) -> Result<Vec<Tag>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut tags = Vec::new();

    let mut query = "SELECT id, target_type, target_id, name, color, status, created_by, created_at, closed_at FROM tags WHERE 1=1".to_string();
    let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(tt) = target_type {
        query.push_str(" AND target_type = ?");
        params_vec.push(Box::new(tt.to_string()));
    }
    if let Some(tid) = target_id {
        query.push_str(" AND target_id = ?");
        params_vec.push(Box::new(tid.to_string()));
    }
    if let Some(st) = status {
        query.push_str(" AND status = ?");
        params_vec.push(Box::new(st.to_string()));
    }

    query.push_str(" ORDER BY created_at DESC");

    let mut stmt = conn.prepare(&query)?;
    let param_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|b| b.as_ref()).collect();
    let rows = stmt.query_map(&param_refs[..], |row| {
        Ok(Tag {
            id: row.get(0)?,
            target_type: row.get(1)?,
            target_id: row.get(2)?,
            name: row.get(3)?,
            color: row.get(4)?,
            status: row.get(5)?,
            created_by: row.get(6)?,
            created_at: row.get(7)?,
            closed_at: row.get(8)?,
        })
    })?;

    for r in rows {
        tags.push(r?);
    }
    Ok(tags)
}

pub fn get_tag(pool: &DbPool, id: &str) -> Result<Option<Tag>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, target_type, target_id, name, color, status, created_by, created_at, closed_at FROM tags WHERE id = ?1",
        params![id],
        |row| {
            Ok(Tag {
                id: row.get(0)?,
                target_type: row.get(1)?,
                target_id: row.get(2)?,
                name: row.get(3)?,
                color: row.get(4)?,
                status: row.get(5)?,
                created_by: row.get(6)?,
                created_at: row.get(7)?,
                closed_at: row.get(8)?,
            })
        },
    ).optional()
}

pub fn insert_tag(pool: &DbPool, tag: &Tag) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        INSERT INTO tags (id, target_type, target_id, name, color, status, created_by, created_at, closed_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
        params![
            tag.id,
            tag.target_type,
            tag.target_id,
            tag.name,
            tag.color,
            tag.status,
            tag.created_by,
            tag.created_at,
            tag.closed_at
        ],
    )?;
    Ok(())
}

pub fn update_tag(pool: &DbPool, tag: &Tag) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE tags SET
            name = ?2,
            color = ?3,
            status = ?4,
            closed_at = ?5
        WHERE id = ?1
        "#,
        params![tag.id, tag.name, tag.color, tag.status, tag.closed_at],
    )?;
    Ok(())
}

pub fn close_tag(pool: &DbPool, id: &str) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE tags SET status = 'closed', closed_at = ?2 WHERE id = ?1",
        params![id, now],
    )?;
    Ok(())
}

pub fn reopen_tag(pool: &DbPool, id: &str) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        "UPDATE tags SET status = 'open', closed_at = NULL WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

pub fn delete_tag(pool: &DbPool, id: &str) -> Result<bool, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute("DELETE FROM tags WHERE id = ?1", params![id])?;
    Ok(affected > 0)
}

pub fn delete_tags_by_target(pool: &DbPool, target_type: &str, target_id: &str) -> Result<usize, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let affected = conn.execute(
        "DELETE FROM tags WHERE target_type = ?1 AND target_id = ?2",
        params![target_type, target_id],
    )?;
    Ok(affected)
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
        INSERT INTO task_executions (
            id, task_id, kind, status, prompt, agent_mode, provider, model,
            logs, tool_calls, summary_json, tested_by_execution_id, tested_develop_execution_id,
            started_at, completed_at, error_message
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
        "#,
        params![
            execution.id,
            execution.task_id,
            execution.kind,
            execution.status,
            execution.prompt,
            execution.agent_mode,
            execution.provider,
            execution.model,
            execution.logs,
            execution.tool_calls,
            execution.summary_json,
            execution.tested_by_execution_id,
            execution.tested_develop_execution_id,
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
    summary_json: Option<&str>,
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
            summary_json = COALESCE(?5, summary_json),
            completed_at = ?6,
            error_message = ?7
        WHERE id = ?1
        "#,
        params![id, status, logs, tool_calls, summary_json, completed_at, error_message],
    )?;
    Ok(())
}

pub fn update_task_execution_kind_and_tested(
    pool: &DbPool,
    id: &str,
    kind: &str,
    tested_by_execution_id: Option<&str>,
    tested_develop_execution_id: Option<&str>,
) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.execute(
        r#"
        UPDATE task_executions SET
            kind = ?2,
            tested_by_execution_id = COALESCE(?3, tested_by_execution_id),
            tested_develop_execution_id = COALESCE(?4, tested_develop_execution_id)
        WHERE id = ?1
        "#,
        params![id, kind, tested_by_execution_id, tested_develop_execution_id],
    )?;
    Ok(())
}

pub fn get_task_execution(pool: &DbPool, id: &str) -> Result<Option<TaskExecution>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        r#"
        SELECT id, task_id, COALESCE(kind, 'develop'), status, prompt, agent_mode,
               provider, model, logs, tool_calls, summary_json, tested_by_execution_id,
               tested_develop_execution_id, started_at, completed_at, error_message
        FROM task_executions WHERE id = ?1
        "#,
        params![id],
        |row| {
            Ok(TaskExecution {
                id: row.get(0)?,
                task_id: row.get(1)?,
                kind: row.get(2)?,
                status: row.get(3)?,
                prompt: row.get(4)?,
                agent_mode: row.get(5)?,
                provider: row.get(6)?,
                model: row.get(7)?,
                logs: row.get(8)?,
                tool_calls: row.get(9)?,
                summary_json: row.get(10)?,
                tested_by_execution_id: row.get(11)?,
                tested_develop_execution_id: row.get(12)?,
                started_at: row.get(13)?,
                completed_at: row.get(14)?,
                error_message: row.get(15)?,
            })
        },
    ).optional()
}

pub fn list_task_executions(pool: &DbPool, task_id: &str) -> Result<Vec<TaskExecution>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut stmt = conn.prepare(
        r#"
        SELECT id, task_id, COALESCE(kind, 'develop'), status, prompt, agent_mode,
               provider, model, logs, tool_calls, summary_json, tested_by_execution_id,
               tested_develop_execution_id, started_at, completed_at, error_message
        FROM task_executions WHERE task_id = ?1 ORDER BY started_at DESC
        "#
    )?;
    let rows = stmt.query_map(params![task_id], |row| {
        Ok(TaskExecution {
            id: row.get(0)?,
            task_id: row.get(1)?,
            kind: row.get(2)?,
            status: row.get(3)?,
            prompt: row.get(4)?,
            agent_mode: row.get(5)?,
            provider: row.get(6)?,
            model: row.get(7)?,
            logs: row.get(8)?,
            tool_calls: row.get(9)?,
            summary_json: row.get(10)?,
            tested_by_execution_id: row.get(11)?,
            tested_develop_execution_id: row.get(12)?,
            started_at: row.get(13)?,
            completed_at: row.get(14)?,
            error_message: row.get(15)?,
        })
    })?;

    let mut executions = Vec::new();
    for r in rows {
        executions.push(r?);
    }
    Ok(executions)
}

// -------------------------------------------------------------
// Develop Logs (AI 开发记录)
// -------------------------------------------------------------

pub fn insert_develop_log(pool: &DbPool, log: &DevelopLog) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let checklist_json = serde_json::to_string(&log.checklist).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        r#"
        INSERT INTO develop_logs (id, task_id, execution_id, status, summary, checklist_json, tested_by_execution_id, tested_at, created_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
        "#,
        params![
            log.id,
            log.task_id,
            log.execution_id,
            log.status,
            log.summary,
            checklist_json,
            log.tested_by_execution_id,
            log.tested_at,
            log.created_at
        ],
    )?;
    Ok(())
}

pub fn list_develop_logs(pool: &DbPool, task_id: &str) -> Result<Vec<DevelopLog>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut stmt = conn.prepare(
        "SELECT id, task_id, execution_id, status, summary, checklist_json, tested_by_execution_id, tested_at, created_at FROM develop_logs WHERE task_id = ?1 ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map(params![task_id], |row| {
        let checklist_raw: String = row.get(5)?;
        let checklist: Vec<String> = serde_json::from_str(&checklist_raw).unwrap_or_default();
        Ok(DevelopLog {
            id: row.get(0)?,
            task_id: row.get(1)?,
            execution_id: row.get(2)?,
            status: row.get(3)?,
            summary: row.get(4)?,
            checklist,
            tested_by_execution_id: row.get(6)?,
            tested_at: row.get(7)?,
            created_at: row.get(8)?,
        })
    })?;

    let mut logs = Vec::new();
    for r in rows {
        logs.push(r?);
    }
    Ok(logs)
}

pub fn get_develop_log(pool: &DbPool, id: &str) -> Result<Option<DevelopLog>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, task_id, execution_id, status, summary, checklist_json, tested_by_execution_id, tested_at, created_at FROM develop_logs WHERE id = ?1",
        params![id],
        |row| {
            let checklist_raw: String = row.get(5)?;
            let checklist: Vec<String> = serde_json::from_str(&checklist_raw).unwrap_or_default();
            Ok(DevelopLog {
                id: row.get(0)?,
                task_id: row.get(1)?,
                execution_id: row.get(2)?,
                status: row.get(3)?,
                summary: row.get(4)?,
                checklist,
                tested_by_execution_id: row.get(6)?,
                tested_at: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    ).optional()
}

pub fn get_latest_untested_develop_log(pool: &DbPool, task_id: &str) -> Result<Option<DevelopLog>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, task_id, execution_id, status, summary, checklist_json, tested_by_execution_id, tested_at, created_at FROM develop_logs WHERE task_id = ?1 AND (tested_by_execution_id IS NULL OR tested_by_execution_id = '') ORDER BY created_at DESC LIMIT 1",
        params![task_id],
        |row| {
            let checklist_raw: String = row.get(5)?;
            let checklist: Vec<String> = serde_json::from_str(&checklist_raw).unwrap_or_default();
            Ok(DevelopLog {
                id: row.get(0)?,
                task_id: row.get(1)?,
                execution_id: row.get(2)?,
                status: row.get(3)?,
                summary: row.get(4)?,
                checklist,
                tested_by_execution_id: row.get(6)?,
                tested_at: row.get(7)?,
                created_at: row.get(8)?,
            })
        },
    ).optional()
}

pub fn mark_develop_log_tested(
    pool: &DbPool,
    log_id: &str,
    test_execution_id: &str,
) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE develop_logs SET tested_by_execution_id = ?2, tested_at = ?3 WHERE id = ?1",
        params![log_id, test_execution_id, now],
    )?;
    Ok(())
}

// -------------------------------------------------------------
// Test Reports (AI 测试报告)
// -------------------------------------------------------------

pub fn insert_test_report(pool: &DbPool, report: &TestReport) -> Result<(), rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let passed_items_json = serde_json::to_string(&report.passed_items).unwrap_or_else(|_| "[]".to_string());
    let failed_items_json = serde_json::to_string(&report.failed_items).unwrap_or_else(|_| "[]".to_string());
    let rectification_items_json = serde_json::to_string(&report.rectification_items).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        r#"
        INSERT INTO test_reports (
            id, task_id, execution_id, develop_execution_id, develop_log_id,
            status, title, summary, passed_items_json, failed_items_json,
            rectification_items_json, created_at
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
        "#,
        params![
            report.id,
            report.task_id,
            report.execution_id,
            report.develop_execution_id,
            report.develop_log_id,
            report.status,
            report.title,
            report.summary,
            passed_items_json,
            failed_items_json,
            rectification_items_json,
            report.created_at
        ],
    )?;
    Ok(())
}

pub fn list_test_reports(pool: &DbPool, task_id: &str) -> Result<Vec<TestReport>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    let mut stmt = conn.prepare(
        "SELECT id, task_id, execution_id, develop_execution_id, develop_log_id, status, title, summary, passed_items_json, failed_items_json, rectification_items_json, created_at FROM test_reports WHERE task_id = ?1 ORDER BY created_at DESC"
    )?;
    let rows = stmt.query_map(params![task_id], |row| {
        let passed_raw: String = row.get(8)?;
        let failed_raw: String = row.get(9)?;
        let rect_raw: String = row.get(10)?;
        Ok(TestReport {
            id: row.get(0)?,
            task_id: row.get(1)?,
            execution_id: row.get(2)?,
            develop_execution_id: row.get(3)?,
            develop_log_id: row.get(4)?,
            status: row.get(5)?,
            title: row.get(6)?,
            summary: row.get(7)?,
            passed_items: serde_json::from_str(&passed_raw).unwrap_or_default(),
            failed_items: serde_json::from_str(&failed_raw).unwrap_or_default(),
            rectification_items: serde_json::from_str(&rect_raw).unwrap_or_default(),
            created_at: row.get(11)?,
        })
    })?;

    let mut reports = Vec::new();
    for r in rows {
        reports.push(r?);
    }
    Ok(reports)
}

pub fn get_test_report(pool: &DbPool, id: &str) -> Result<Option<TestReport>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, task_id, execution_id, develop_execution_id, develop_log_id, status, title, summary, passed_items_json, failed_items_json, rectification_items_json, created_at FROM test_reports WHERE id = ?1",
        params![id],
        |row| {
            let passed_raw: String = row.get(8)?;
            let failed_raw: String = row.get(9)?;
            let rect_raw: String = row.get(10)?;
            Ok(TestReport {
                id: row.get(0)?,
                task_id: row.get(1)?,
                execution_id: row.get(2)?,
                develop_execution_id: row.get(3)?,
                develop_log_id: row.get(4)?,
                status: row.get(5)?,
                title: row.get(6)?,
                summary: row.get(7)?,
                passed_items: serde_json::from_str(&passed_raw).unwrap_or_default(),
                failed_items: serde_json::from_str(&failed_raw).unwrap_or_default(),
                rectification_items: serde_json::from_str(&rect_raw).unwrap_or_default(),
                created_at: row.get(11)?,
            })
        },
    ).optional()
}

#[allow(dead_code)]
pub fn get_test_report_by_execution(pool: &DbPool, execution_id: &str) -> Result<Option<TestReport>, rusqlite::Error> {
    let conn = pool.get().expect("DB pool error");
    conn.query_row(
        "SELECT id, task_id, execution_id, develop_execution_id, develop_log_id, status, title, summary, passed_items_json, failed_items_json, rectification_items_json, created_at FROM test_reports WHERE execution_id = ?1",
        params![execution_id],
        |row| {
            let passed_raw: String = row.get(8)?;
            let failed_raw: String = row.get(9)?;
            let rect_raw: String = row.get(10)?;
            Ok(TestReport {
                id: row.get(0)?,
                task_id: row.get(1)?,
                execution_id: row.get(2)?,
                develop_execution_id: row.get(3)?,
                develop_log_id: row.get(4)?,
                status: row.get(5)?,
                title: row.get(6)?,
                summary: row.get(7)?,
                passed_items: serde_json::from_str(&passed_raw).unwrap_or_default(),
                failed_items: serde_json::from_str(&failed_raw).unwrap_or_default(),
                rectification_items: serde_json::from_str(&rect_raw).unwrap_or_default(),
                created_at: row.get(11)?,
            })
        },
    ).optional()
}
