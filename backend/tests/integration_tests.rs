use backend::db::{self, create_pool, init_db};
use backend::masking::{mask_secret, resolve_secret};
use backend::models::{Project, Prompt, Requirement, Task};
use backend::prompt::{compose_prompt, verify_prompt_order};
use tempfile::NamedTempFile;

#[test]
fn test_strict_prompt_order_verification() {
    let project = Project {
        id: "proj-order-test".to_string(),
        name: "DevForge Test Project".to_string(),
        description: "DevForge Test Description".to_string(),
        git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
        working_dir: "/workspace/vibecoding-one".to_string(),
        branch: "main".to_string(),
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

    let prompt = compose_prompt(
        Some("Custom User Input Override"),
        &task,
        &task_prompts,
        Some(&requirement),
        &req_prompts,
        &project,
        &proj_prompts,
    );

    // Verify boolean order check
    assert!(verify_prompt_order(&prompt), "Prompt order must be: input -> task -> requirement -> project");

    // Explicit position index checks
    let idx_input = prompt.find("# 1. 附加输入").expect("Input section missing");
    let idx_task = prompt.find("# 2. 任务目标").expect("Task section missing");
    let idx_tp1 = prompt.find("Task Prompt Alpha Directive").expect("Task Prompt Alpha missing");
    let idx_tp2 = prompt.find("Task Prompt Beta Directive").expect("Task Prompt Beta missing");
    let idx_req = prompt.find("# 3. 所属需求").expect("Requirement section missing");
    let idx_rp1 = prompt.find("Requirement Prompt Gamma Directive").expect("Req Prompt missing");
    let idx_proj = prompt.find("# 4. 项目上下文").expect("Project section missing");
    let idx_pp1 = prompt.find("Project Prompt Delta Directive").expect("Proj Prompt missing");

    assert!(idx_input < idx_task, "Input must precede Task");
    assert!(idx_task < idx_tp1, "Task header must precede Task prompt 1");
    assert!(idx_tp1 < idx_tp2, "Task prompt 1 must precede Task prompt 2");
    assert!(idx_tp2 < idx_req, "Task prompts must precede Requirement");
    assert!(idx_req < idx_rp1, "Requirement header must precede Requirement prompt 1");
    assert!(idx_rp1 < idx_proj, "Requirement prompts must precede Project");
    assert!(idx_proj < idx_pp1, "Project header must precede Project prompt 1");

    // Content checks
    assert!(prompt.contains("Custom User Input Override"));
    assert!(prompt.contains("Test Task Title"));
    assert!(prompt.contains("Test Requirement Title"));
    assert!(prompt.contains("DevForge Test Project"));
}

#[test]
fn test_sqlite_seed_and_multi_prompts_persistence() {
    let tmp_file = NamedTempFile::new().unwrap();
    let db_path = tmp_file.path().to_str().unwrap();

    let pool = create_pool(db_path);
    init_db(&pool).expect("Init DB failed");

    // Check seed project (1 project)
    let projects = db::list_projects(&pool).unwrap();
    assert_eq!(projects.len(), 1, "Expected exactly 1 seeded project");
    let seed_proj = &projects[0];
    assert_eq!(seed_proj.id, "proj-devforge-001");
    assert_eq!(seed_proj.git_url, "https://github.com/snpyeso/vibecoding-one.git");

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
    assert!(test_prompt.contains("【安全与密钥隔离】"));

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
