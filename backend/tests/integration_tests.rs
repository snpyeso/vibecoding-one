use backend::db::{self, create_pool, init_db};
use backend::masking::{mask_secret, resolve_secret};
use backend::models::{
    DevelopLog, Project, ProjectRepo, Prompt, Requirement, Tag, Task, TaskExecution,
    TestRectificationItem, TestReport,
};
use backend::prompt::{compose_prompt_full, verify_prompt_order};
use tempfile::NamedTempFile;

#[test]
fn test_strict_prompt_order_verification() {
    let project = Project {
        id: "proj-order-test".to_string(),
        name: "vibecoding one Test Project".to_string(),
        description: "vibecoding one Test Description".to_string(),
        git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
        working_dir: "/workspace/vibecoding-one".to_string(),
        branch: "main".to_string(),
        repos: vec![
            ProjectRepo {
                id: "repo-t-1".to_string(),
                project_id: "proj-order-test".to_string(),
                label: "frontend".to_string(),
                git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
                branch: "main".to_string(),
                local_dir: "/workspace/vibecoding-one/frontend".to_string(),
                is_default: true,
                created_at: "2026-08-31T00:00:00Z".to_string(),
                updated_at: "2026-08-31T00:00:00Z".to_string(),
            },
            ProjectRepo {
                id: "repo-t-2".to_string(),
                project_id: "proj-order-test".to_string(),
                label: "backend".to_string(),
                git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
                branch: "main".to_string(),
                local_dir: "/workspace/vibecoding-one/backend".to_string(),
                is_default: false,
                created_at: "2026-08-31T00:00:00Z".to_string(),
                updated_at: "2026-08-31T00:00:00Z".to_string(),
            },
        ],
        status: "active".to_string(),
        created_at: "2026-08-31T00:00:00Z".to_string(),
        updated_at: "2026-08-31T00:00:00Z".to_string(),
    };

    let requirement = Requirement {
        id: "req-order-test".to_string(),
        project_id: "proj-order-test".to_string(),
        title: "Test Requirement Title".to_string(),
        content: "Detailed Requirement Specifications and acceptance criteria".to_string(),
        priority: "high".to_string(),
        status: "in_progress".to_string(),
        created_at: "2026-08-31T00:00:00Z".to_string(),
        updated_at: "2026-08-31T00:00:00Z".to_string(),
    };

    let task = Task {
        id: "task-order-test".to_string(),
        project_id: "proj-order-test".to_string(),
        requirement_id: Some("req-order-test".to_string()),
        repo_ids: vec!["repo-t-1".to_string(), "repo-t-2".to_string()],
        title: "Test Task Title".to_string(),
        task_type: "develop".to_string(),
        description: "Detailed Task Description".to_string(),
        user_input: Some("Initial Task Input".to_string()),
        status: "pending".to_string(),
        composed_prompt: None,
        created_at: "2026-08-31T00:00:00Z".to_string(),
        updated_at: "2026-08-31T00:00:00Z".to_string(),
    };

    let task_prompts = vec![
        Prompt {
            id: "p-t1".to_string(),
            owner_type: "task".to_string(),
            owner_id: task.id.clone(),
            sort_order: 0,
            content: "Task Prompt Alpha Directive".to_string(),
            created_at: "2026-08-31T00:00:00Z".to_string(),
            updated_at: "2026-08-31T00:00:00Z".to_string(),
        },
        Prompt {
            id: "p-t2".to_string(),
            owner_type: "task".to_string(),
            owner_id: task.id.clone(),
            sort_order: 1,
            content: "Task Prompt Beta Directive".to_string(),
            created_at: "2026-08-31T00:00:00Z".to_string(),
            updated_at: "2026-08-31T00:00:00Z".to_string(),
        },
    ];

    let req_prompts = vec![
        Prompt {
            id: "p-r1".to_string(),
            owner_type: "requirement".to_string(),
            owner_id: requirement.id.clone(),
            sort_order: 0,
            content: "Requirement Prompt Gamma Directive".to_string(),
            created_at: "2026-08-31T00:00:00Z".to_string(),
            updated_at: "2026-08-31T00:00:00Z".to_string(),
        },
    ];

    let proj_prompts = vec![
        Prompt {
            id: "p-p1".to_string(),
            owner_type: "project".to_string(),
            owner_id: project.id.clone(),
            sort_order: 0,
            content: "Project Prompt Delta Directive".to_string(),
            created_at: "2026-08-31T00:00:00Z".to_string(),
            updated_at: "2026-08-31T00:00:00Z".to_string(),
        },
    ];

    let prompt = compose_prompt_full(
        Some("Custom User Input Override"),
        Some("regression-tag-2026"),
        &task,
        &task_prompts,
        Some(&requirement),
        &req_prompts,
        &project,
        &proj_prompts,
        &project.repos,
    );

    // Verify boolean order check
    assert!(verify_prompt_order(&prompt), "Prompt order must be: input -> task -> requirement -> project");

    // Explicit position index checks
    let idx_input = prompt.find("# 1. 附加输入").expect("Input section missing");
    let idx_tag = prompt.find("【携带标签重跑】Tag: regression-tag-2026").expect("Tag missing");
    let idx_task = prompt.find("# 2. 任务目标").expect("Task section missing");
    let idx_target_repo = prompt.find("目标代码库 (Target Repositories)").expect("Target repo missing");
    let idx_tp1 = prompt.find("Task Prompt Alpha Directive").expect("Task Prompt Alpha missing");
    let idx_tp2 = prompt.find("Task Prompt Beta Directive").expect("Task Prompt Beta missing");
    let idx_req = prompt.find("# 3. 所属需求").expect("Requirement section missing");
    let idx_rp1 = prompt.find("Requirement Prompt Gamma Directive").expect("Req Prompt missing");
    let idx_proj = prompt.find("# 4. 项目上下文").expect("Project section missing");
    let idx_multi_git = prompt.find("多代码库配置 (Multi-Git Repositories)").expect("Multi Git section missing");
    let idx_pp1 = prompt.find("Project Prompt Delta Directive").expect("Proj Prompt missing");

    assert!(idx_input < idx_tag);
    assert!(idx_tag < idx_task, "Input with Tag must precede Task");
    assert!(idx_task < idx_target_repo);
    assert!(idx_target_repo < idx_tp1);
    assert!(idx_tp1 < idx_tp2, "Task prompt 1 must precede Task prompt 2");
    assert!(idx_tp2 < idx_req, "Task prompts must precede Requirement");
    assert!(idx_req < idx_rp1, "Requirement header must precede Requirement prompt 1");
    assert!(idx_rp1 < idx_proj, "Requirement prompts must precede Project");
    assert!(idx_proj < idx_multi_git);
    assert!(idx_multi_git < idx_pp1, "Project header & repos must precede Project prompt 1");

    // Content checks
    assert!(prompt.contains("Custom User Input Override"));
    assert!(prompt.contains("Test Task Title"));
    assert!(prompt.contains("Test Requirement Title"));
    assert!(prompt.contains("vibecoding one Test Project"));
}

#[test]
fn test_sqlite_seed_and_multi_prompts_persistence() {
    let tmp_file = NamedTempFile::new().unwrap();
    let db_path = tmp_file.path().to_str().unwrap();

    let pool = create_pool(db_path);
    init_db(&pool).expect("Init DB failed");

    // Check seed project (1 project with multi repos)
    let projects = db::list_projects(&pool).unwrap();
    assert_eq!(projects.len(), 1, "Expected exactly 1 seeded project");
    let seed_proj = &projects[0];
    assert_eq!(seed_proj.id, "proj-devforge-001");
    assert_eq!(seed_proj.repos.len(), 2, "Expected 2 seeded project repos");
    assert_eq!(seed_proj.repos[0].label, "frontend");
    assert_eq!(seed_proj.repos[1].label, "backend");

    // Check seed project prompts (2 prompts)
    let proj_prompts = db::list_prompts_for_owner(&pool, "project", &seed_proj.id).unwrap();
    assert_eq!(proj_prompts.len(), 2, "Expected 2 seeded project prompts");
    assert_eq!(proj_prompts[0].sort_order, 0);
    assert_eq!(proj_prompts[1].sort_order, 1);

    // Check seed requirement (1 requirement)
    let reqs = db::list_requirements(&pool, None).unwrap();
    assert_eq!(reqs.len(), 1, "Expected exactly 1 seeded requirement");
    let seed_req = &reqs[0];
    assert_eq!(seed_req.id, "req-devforge-001");
    assert_eq!(seed_req.project_id, seed_proj.id);

    // Check seed requirement prompts (2 prompts)
    let req_prompts = db::list_prompts_for_owner(&pool, "requirement", &seed_req.id).unwrap();
    assert_eq!(req_prompts.len(), 2, "Expected 2 seeded requirement prompts");
    assert_eq!(req_prompts[0].sort_order, 0);
    assert_eq!(req_prompts[1].sort_order, 1);

    // Check seed tasks (2 tasks)
    let tasks = db::list_tasks(&pool, None, None).unwrap();
    assert_eq!(tasks.len(), 2, "Expected exactly 2 seeded tasks");

    let develop_task = tasks.iter().find(|t| t.task_type == "develop").unwrap();
    let test_task = tasks.iter().find(|t| t.task_type == "test").unwrap();

    // Check task prompts
    let dev_task_prompts = db::list_prompts_for_owner(&pool, "task", &develop_task.id).unwrap();
    assert_eq!(dev_task_prompts.len(), 2, "Expected 2 seeded develop task prompts");

    let test_task_prompts = db::list_prompts_for_owner(&pool, "task", &test_task.id).unwrap();
    assert_eq!(test_task_prompts.len(), 2, "Expected 2 seeded test task prompts");

    assert!(develop_task.composed_prompt.is_some());
    assert!(test_task.composed_prompt.is_some());

    let dev_prompt = develop_task.composed_prompt.as_ref().unwrap();
    assert!(verify_prompt_order(dev_prompt), "Seeded develop task prompt must satisfy order");
    assert!(dev_prompt.contains("【开发约束】"));
    assert!(dev_prompt.contains("【RPC 协议要求】"));
    assert!(dev_prompt.contains("【项目工程规范】"));

    let test_prompt = test_task.composed_prompt.as_ref().unwrap();
    assert!(verify_prompt_order(test_prompt), "Seeded test task prompt must satisfy order");
    assert!(test_prompt.contains("【测试断言规范】"));
    assert!(test_prompt.contains("【四级提示词装配准则】"));
    assert!(test_prompt.contains("【安全与宿主机执行】"));

    // Check seeded tags (3 seeded tags: 2 open, 1 closed)
    let all_tags = db::list_tags(&pool, None, None, None).unwrap();
    assert_eq!(all_tags.len(), 3);

    let open_tags = db::list_tags(&pool, None, None, Some("open")).unwrap();
    assert_eq!(open_tags.len(), 2);

    let closed_tags = db::list_tags(&pool, None, None, Some("closed")).unwrap();
    assert_eq!(closed_tags.len(), 1);
    assert_eq!(closed_tags[0].name, "prompt-order-v1");
    assert!(closed_tags[0].closed_at.is_some());

    // Test prompt CRUD & Reorder operations
    let new_prompt = Prompt {
        id: "p-custom-test-1".to_string(),
        owner_type: "task".to_string(),
        owner_id: develop_task.id.clone(),
        sort_order: 2,
        content: "New dynamic test prompt content".to_string(),
        created_at: "2026-08-31T00:00:00Z".to_string(),
        updated_at: "2026-08-31T00:00:00Z".to_string(),
    };
    db::insert_prompt(&pool, &new_prompt).unwrap();

    let fetched_p = db::get_prompt(&pool, "p-custom-test-1").unwrap().unwrap();
    assert_eq!(fetched_p.content, "New dynamic test prompt content");

    // Reorder prompts
    db::reorder_prompts(
        &pool,
        "task",
        &develop_task.id,
        &[
            "p-custom-test-1".to_string(),
            dev_task_prompts[0].id.clone(),
            dev_task_prompts[1].id.clone(),
        ],
    )
    .unwrap();

    let reordered = db::list_prompts_for_owner(&pool, "task", &develop_task.id).unwrap();
    assert_eq!(reordered[0].id, "p-custom-test-1");
    assert_eq!(reordered[0].sort_order, 0);

    // Delete prompt
    let deleted = db::delete_prompt(&pool, "p-custom-test-1").unwrap();
    assert!(deleted);
    let after_delete = db::get_prompt(&pool, "p-custom-test-1").unwrap();
    assert!(after_delete.is_none());
}

#[test]
fn test_tags_lifecycle_and_closed_records() {
    let tmp_file = NamedTempFile::new().unwrap();
    let db_path = tmp_file.path().to_str().unwrap();

    let pool = create_pool(db_path);
    init_db(&pool).expect("Init DB failed");

    // 1. Create a tag on task
    let tag = Tag {
        id: "tag-test-001".to_string(),
        target_type: "task".to_string(),
        target_id: "task-devforge-001".to_string(),
        name: "bug:memory-leak".to_string(),
        color: "terracotta".to_string(),
        status: "open".to_string(),
        created_by: "SecurityAudit".to_string(),
        created_at: "2026-08-31T00:00:00Z".to_string(),
        closed_at: None,
    };
    db::insert_tag(&pool, &tag).unwrap();

    // Verify open tags on task
    let task_open_tags = db::list_tags(&pool, Some("task"), Some("task-devforge-001"), Some("open")).unwrap();
    assert!(task_open_tags.iter().any(|t| t.name == "bug:memory-leak"));

    // 2. Close tag
    db::close_tag(&pool, &tag.id).unwrap();
    let closed_tag = db::get_tag(&pool, &tag.id).unwrap().unwrap();
    assert_eq!(closed_tag.status, "closed");
    assert!(closed_tag.closed_at.is_some());

    // 3. Verify closed tag shows in bottom records query (status = closed)
    let closed_tags = db::list_tags(&pool, Some("task"), Some("task-devforge-001"), Some("closed")).unwrap();
    assert!(closed_tags.iter().any(|t| t.id == tag.id));

    // 4. Reopen tag
    db::reopen_tag(&pool, &tag.id).unwrap();
    let reopened = db::get_tag(&pool, &tag.id).unwrap().unwrap();
    assert_eq!(reopened.status, "open");
    assert!(reopened.closed_at.is_none());

    // 5. Delete tag
    let deleted = db::delete_tag(&pool, &tag.id).unwrap();
    assert!(deleted);
    let after_del = db::get_tag(&pool, &tag.id).unwrap();
    assert!(after_del.is_none());

    // 6. Test Tag with target_type = "test"
    let test_tag = Tag {
        id: "tag-test-type-001".to_string(),
        target_type: "test".to_string(),
        target_id: "task-devforge-001".to_string(),
        name: "regression-e2e-2026".to_string(),
        color: "lavender".to_string(),
        status: "open".to_string(),
        created_by: "QALead".to_string(),
        created_at: "2026-08-31T00:00:00Z".to_string(),
        closed_at: None,
    };
    db::insert_tag(&pool, &test_tag).unwrap();

    let open_test_tags = db::list_tags(&pool, Some("test"), Some("task-devforge-001"), Some("open")).unwrap();
    assert_eq!(open_test_tags.len(), 1);
    assert_eq!(open_test_tags[0].name, "regression-e2e-2026");

    // Close test tag
    db::close_tag(&pool, &test_tag.id).unwrap();
    let closed_test_tags = db::list_tags(&pool, Some("test"), Some("task-devforge-001"), Some("closed")).unwrap();
    assert_eq!(closed_test_tags.len(), 1);
    assert_eq!(closed_test_tags[0].id, "tag-test-type-001");

    // Reopen test tag
    db::reopen_tag(&pool, &test_tag.id).unwrap();
    let reopened_test = db::get_tag(&pool, &test_tag.id).unwrap().unwrap();
    assert_eq!(reopened_test.status, "open");
}

#[test]
fn test_server_side_masking() {
    let tmp_file = NamedTempFile::new().unwrap();
    let db_path = tmp_file.path().to_str().unwrap();

    let pool = create_pool(db_path);
    init_db(&pool).expect("Init DB failed");

    // Set mock plaintext keys in database
    let real_gemini_key = "AIzaSyMockSampleSecretKey99999999";
    let real_openai_key = "sk-mock-sample-secret-key-1234567890abcdef";

    let mut settings = db::get_settings(&pool).unwrap();
    settings.gemini_api_key = Some(real_gemini_key.to_string());
    settings.openai_api_key = Some(real_openai_key.to_string());
    db::update_settings(&pool, &settings).unwrap();

    // Verify db contains plaintext
    let stored = db::get_settings(&pool).unwrap();
    assert_eq!(stored.gemini_api_key.as_deref(), Some(real_gemini_key));
    assert_eq!(stored.openai_api_key.as_deref(), Some(real_openai_key));

    // Mask secret helper checks
    let masked_gemini = mask_secret(real_gemini_key);
    let masked_openai = mask_secret(real_openai_key);

    assert!(masked_gemini.contains("****"));
    assert_ne!(masked_gemini, real_gemini_key);
    assert!(masked_openai.contains("****"));
    assert_ne!(masked_openai, real_openai_key);

    // Verify resolve_secret does NOT overwrite when frontend sends back masked key
    let resolved_gemini = resolve_secret(Some(&masked_gemini), stored.gemini_api_key.as_deref());
    assert_eq!(resolved_gemini.as_deref(), Some(real_gemini_key));

    // Verify resolve_secret DOES update when frontend sends brand new key
    let brand_new_key = "sk-mock-brand-new-key-11111111";
    let resolved_new = resolve_secret(Some(brand_new_key), stored.openai_api_key.as_deref());
    assert_eq!(resolved_new.as_deref(), Some(brand_new_key));
}

#[test]
fn test_task_multi_repo_support() {
    let tmp_file = NamedTempFile::new().unwrap();
    let db_path = tmp_file.path().to_str().unwrap();

    let pool = create_pool(db_path);
    init_db(&pool).expect("Init DB failed");

    // 1. Verify seeded tasks have multi-repo support
    let tasks = db::list_tasks(&pool, None, None).unwrap();
    assert!(!tasks.is_empty());
    for t in &tasks {
        assert_eq!(t.repo_ids.len(), 2, "Seeded tasks should target 2 repos");
        assert!(t.repo_ids.contains(&"repo-seed-001".to_string()));
        assert!(t.repo_ids.contains(&"repo-seed-002".to_string()));
    }

    // 2. Insert a new task targeting multiple repos
    let new_task = Task {
        id: "task-multi-repo-001".to_string(),
        project_id: "proj-devforge-001".to_string(),
        requirement_id: Some("req-devforge-001".to_string()),
        repo_ids: vec!["repo-seed-001".to_string(), "repo-seed-002".to_string()],
        title: "Multi-repo test task".to_string(),
        task_type: "develop".to_string(),
        description: "Task running across frontend and backend".to_string(),
        user_input: Some("Test user input".to_string()),
        status: "pending".to_string(),
        composed_prompt: None,
        created_at: "2026-08-31T00:00:00Z".to_string(),
        updated_at: "2026-08-31T00:00:00Z".to_string(),
    };
    db::insert_task(&pool, &new_task).unwrap();

    // 3. Fetch task back and verify repo_ids
    let fetched = db::get_task(&pool, "task-multi-repo-001").unwrap().unwrap();
    assert_eq!(fetched.repo_ids, vec!["repo-seed-001".to_string(), "repo-seed-002".to_string()]);

    // 4. Update task repo_ids
    let mut updated = fetched;
    updated.repo_ids = vec!["repo-seed-001".to_string()];
    db::update_task(&pool, &updated).unwrap();

    let fetched_after = db::get_task(&pool, "task-multi-repo-001").unwrap().unwrap();
    assert_eq!(fetched_after.repo_ids, vec!["repo-seed-001".to_string()]);
}

#[test]
fn test_gitlab_ssh_support_and_settings_persistence() {
    let tmp_file = NamedTempFile::new().unwrap();
    let db_path = tmp_file.path().to_str().unwrap();

    let pool = create_pool(db_path);
    init_db(&pool).expect("Init DB failed");

    // 1. Validate GitLab SSH URL acceptance
    let gitlab_cloud = "git@gitlab.com:group/repo.git";
    let gitlab_self_hosted = "git@gitlab.example.com:group/subgroup/repo.git";
    let gitlab_ssh_proto = "ssh://git@gitlab.example.com/group/repo.git";
    let gitlab_https = "https://gitlab.com/group/repo.git";

    assert!(backend::git::is_valid_git_url(gitlab_cloud));
    assert!(backend::git::is_valid_git_url(gitlab_self_hosted));
    assert!(backend::git::is_valid_git_url(gitlab_ssh_proto));
    assert!(backend::git::is_valid_git_url(gitlab_https));

    assert!(backend::git::is_ssh_url(gitlab_cloud));
    assert!(backend::git::is_ssh_url(gitlab_self_hosted));
    assert!(backend::git::is_ssh_url(gitlab_ssh_proto));
    assert!(!backend::git::is_ssh_url(gitlab_https));

    // 2. Test settings persistence with SSH key path and known_hosts
    let mut settings = db::get_settings(&pool).unwrap();
    assert!(settings.ssh_key_path.is_none());
    assert!(settings.known_hosts_path.is_none());

    settings.ssh_key_path = Some("~/.ssh/id_ed25519".to_string());
    settings.known_hosts_path = Some("~/.ssh/known_hosts".to_string());
    db::update_settings(&pool, &settings).unwrap();

    let fetched_settings = db::get_settings(&pool).unwrap();
    assert_eq!(fetched_settings.ssh_key_path.as_deref(), Some("~/.ssh/id_ed25519"));
    assert_eq!(fetched_settings.known_hosts_path.as_deref(), Some("~/.ssh/known_hosts"));

    // 3. Test GIT_SSH_COMMAND generation with IdentitiesOnly
    let custom_key = std::path::Path::new("/tmp/test_id_ed25519");
    let custom_kh = std::path::Path::new("/tmp/test_known_hosts");
    let ssh_cmd = backend::git::build_git_ssh_command(Some(custom_key), Some(custom_kh));

    assert!(ssh_cmd.contains("IdentitiesOnly=yes"), "Must include IdentitiesOnly=yes when SSH key path is set");
    assert!(ssh_cmd.contains("-i \"/tmp/test_id_ed25519\""));
    assert!(ssh_cmd.contains("UserKnownHostsFile=\"/tmp/test_known_hosts\""));
    assert!(ssh_cmd.contains("BatchMode=yes"));
    assert!(ssh_cmd.contains("StrictHostKeyChecking=accept-new"));

    // 4. Test GIT_SSH_COMMAND without key path prefers host ssh-agent
    let agent_cmd = backend::git::build_git_ssh_command(None, None);
    assert!(!agent_cmd.contains("IdentitiesOnly=yes"));
    assert!(!agent_cmd.contains("-i"));
    assert!(agent_cmd.contains("BatchMode=yes"));
}

#[test]
fn test_develop_log_and_test_report_lifecycle() {
    let tmp_file = NamedTempFile::new().unwrap();
    let db_path = tmp_file.path().to_str().unwrap();

    let pool = create_pool(db_path);
    init_db(&pool).expect("Init DB failed");

    let task_id = "task-devforge-001";

    // 1. Check seeded develop log exists
    let seed_dev_logs = db::list_develop_logs(&pool, task_id).unwrap();
    assert!(!seed_dev_logs.is_empty(), "Expected seeded develop log for task 1");
    let initial_untested = db::get_latest_untested_develop_log(&pool, task_id).unwrap();
    assert!(initial_untested.is_some());
    let dev_log = initial_untested.unwrap();
    assert_eq!(dev_log.task_id, task_id);
    assert!(!dev_log.checklist.is_empty());

    // 2. Insert a new develop execution and develop log (with a later timestamp)
    let later_time = (chrono::Utc::now() + chrono::Duration::seconds(60)).to_rfc3339();
    let new_dev_exec = TaskExecution {
        id: "exec-dev-test-002".to_string(),
        task_id: task_id.to_string(),
        kind: "develop".to_string(),
        status: "success".to_string(),
        prompt: "Develop Prompt".to_string(),
        agent_mode: "pi_rpc".to_string(),
        provider: "openai".to_string(),
        model: "gpt-4o".to_string(),
        logs: "Develop execution logs".to_string(),
        tool_calls: "[]".to_string(),
        summary_json: Some(r#"{"summary":"Updated auth and ssh logic","checklist":["Check ssh-agent fallback"]}"#.to_string()),
        tested_by_execution_id: None,
        tested_develop_execution_id: None,
        started_at: later_time.clone(),
        completed_at: Some(later_time.clone()),
        error_message: None,
    };
    db::insert_task_execution(&pool, &new_dev_exec).unwrap();

    let new_dev_log = DevelopLog {
        id: "devlog-test-002".to_string(),
        task_id: task_id.to_string(),
        execution_id: new_dev_exec.id.clone(),
        status: "success".to_string(),
        summary: "Updated auth and ssh logic".to_string(),
        checklist: vec!["Check ssh-agent fallback".to_string(), "Verify GitLab SSH handshake".to_string()],
        tested_by_execution_id: None,
        tested_at: None,
        created_at: later_time,
    };
    db::insert_develop_log(&pool, &new_dev_log).unwrap();

    // 3. Verify latest untested develop log returns the new log
    let latest_untested = db::get_latest_untested_develop_log(&pool, task_id).unwrap().unwrap();
    assert_eq!(latest_untested.id, "devlog-test-002");
    assert_eq!(latest_untested.summary, "Updated auth and ssh logic");
    assert_eq!(latest_untested.checklist.len(), 2);

    // 4. Run test and create test report
    let test_exec = TaskExecution {
        id: "exec-test-test-001".to_string(),
        task_id: task_id.to_string(),
        kind: "test".to_string(),
        status: "success".to_string(),
        prompt: "Test prompt verifying devlog-test-002".to_string(),
        agent_mode: "pi_rpc".to_string(),
        provider: "openai".to_string(),
        model: "gpt-4o".to_string(),
        logs: "Test execution output logs".to_string(),
        tool_calls: "[]".to_string(),
        summary_json: None,
        tested_by_execution_id: None,
        tested_develop_execution_id: Some(new_dev_exec.id.clone()),
        started_at: "2026-08-31T01:10:00Z".to_string(),
        completed_at: Some("2026-08-31T01:12:00Z".to_string()),
        error_message: None,
    };
    db::insert_task_execution(&pool, &test_exec).unwrap();

    let test_report = TestReport {
        id: "testreport-001".to_string(),
        task_id: task_id.to_string(),
        execution_id: test_exec.id.clone(),
        develop_execution_id: Some(new_dev_exec.id.clone()),
        develop_log_id: Some(new_dev_log.id.clone()),
        status: "success".to_string(),
        title: "测试报告 - Pi RPC 桥接与 SSH 验证".to_string(),
        summary: "自动化测试完成，部分网络握手需要增加重试机制".to_string(),
        passed_items: vec!["SSH 密钥加载正常".to_string()],
        failed_items: vec!["网络重试超时".to_string()],
        rectification_items: vec![
            TestRectificationItem {
                title: "修复 GitLab SSH 握手超时重试".to_string(),
                detail: "建议在 connect 时增加 5 秒超时与最多 3 次指数退避重试".to_string(),
                tag_created: Some(false),
                tag_id: None,
            }
        ],
        created_at: "2026-08-31T01:12:00Z".to_string(),
    };
    db::insert_test_report(&pool, &test_report).unwrap();

    // 5. Mark develop log tested
    db::mark_develop_log_tested(&pool, &new_dev_log.id, &test_exec.id).unwrap();

    // 6. Verify develop log is marked tested
    let updated_dev_log = db::get_develop_log(&pool, &new_dev_log.id).unwrap().unwrap();
    assert_eq!(updated_dev_log.tested_by_execution_id.as_deref(), Some(test_exec.id.as_str()));
    assert!(updated_dev_log.tested_at.is_some());

    // 7. Check list_test_reports
    let reports = db::list_test_reports(&pool, task_id).unwrap();
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].rectification_items.len(), 1);
    assert_eq!(reports[0].rectification_items[0].title, "修复 GitLab SSH 握手超时重试");

    // 8. One-click tag creation from rectification item
    let rect_item = &reports[0].rectification_items[0];
    let tag = Tag {
        id: "tag-rect-001".to_string(),
        target_type: "test".to_string(),
        target_id: task_id.to_string(),
        name: rect_item.title.clone(),
        color: "terracotta".to_string(),
        status: "open".to_string(),
        created_by: "TestReportAI".to_string(),
        created_at: "2026-08-31T01:13:00Z".to_string(),
        closed_at: None,
    };
    db::insert_tag(&pool, &tag).unwrap();

    let open_tags = db::list_tags(&pool, Some("test"), Some(task_id), Some("open")).unwrap();
    assert!(open_tags.iter().any(|t| t.name == "修复 GitLab SSH 握手超时重试"));
}
