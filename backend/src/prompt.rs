use crate::models::{Project, ProjectRepo, Prompt, Requirement, Task};

/// Compose prompt adhering strictly to the prompt order:
/// 1. Current run input (User Input / 附加输入 + Optional Carrying Tag)
/// 2. All task prompts (Task details & prompts / 任务级提示词)
/// 3. All requirement prompts (Requirement specification & prompts / 需求级提示词)
/// 4. All project prompts (Project context & Multi-git repos & prompts / 项目级提示词)
/// 5. Execution guidelines (Pi Agent execution guidelines / 执行准则)
#[allow(dead_code)]
pub fn compose_prompt(
    user_input: Option<&str>,
    task: &Task,
    task_prompts: &[Prompt],
    requirement: Option<&Requirement>,
    requirement_prompts: &[Prompt],
    project: &Project,
    project_prompts: &[Prompt],
) -> String {
    compose_prompt_full(
        user_input,
        None,
        task,
        task_prompts,
        requirement,
        requirement_prompts,
        project,
        project_prompts,
        &[],
    )
}

pub fn compose_prompt_full(
    user_input: Option<&str>,
    carrying_tag: Option<&str>,
    task: &Task,
    task_prompts: &[Prompt],
    requirement: Option<&Requirement>,
    requirement_prompts: &[Prompt],
    project: &Project,
    project_prompts: &[Prompt],
    target_repos: &[ProjectRepo],
) -> String {
    let mut parts = Vec::new();

    // 1. INPUT (User Input / 附加输入 + Carrying Tag)
    let mut input_content = String::new();
    if let Some(tag) = carrying_tag {
        if !tag.trim().is_empty() {
            input_content.push_str(&format!("【携带标签重跑】Tag: {}\n", tag.trim()));
        }
    }
    match user_input.or(task.user_input.as_deref()) {
        Some(s) if !s.trim().is_empty() => {
            input_content.push_str(s.trim());
        }
        _ => {
            if input_content.is_empty() {
                input_content = "无附加输入 (None)".to_string();
            }
        }
    };
    parts.push(format!(
        "# 1. 附加输入 (User Input)\n{}\n",
        input_content.trim()
    ));

    // 2. TASK (Task Details & Prompts / 任务目标与任务级提示词)
    let task_type_cn = match task.task_type.as_str() {
        "test" => "测试任务 (Test)",
        "develop" => "开发任务 (Develop)",
        other => other,
    };
    let mut task_section = format!(
        "# 2. 任务目标与专属提示词 (Task Details & Prompts)\n- 任务ID: {}\n- 任务标题: {}\n- 任务类型: {}\n",
        task.id, task.title, task_type_cn
    );

    if !target_repos.is_empty() {
        task_section.push_str("- 目标代码库 (Target Repositories):\n");
        for repo in target_repos {
            task_section.push_str(&format!(
                "  - [{}] (分支: {}, 目录: {})\n",
                repo.label, repo.branch, repo.local_dir
            ));
        }
    }

    task_section.push_str(&format!(
        "- 任务说明:\n{}\n",
        task.description.trim()
    ));

    if !task_prompts.is_empty() {
        task_section.push_str("\n## 任务级提示词列表 (Task Prompts):\n");
        for (i, p) in task_prompts.iter().enumerate() {
            task_section.push_str(&format!("### [任务提示词 #{}] (ID: {})\n{}\n\n", i + 1, p.id, p.content.trim()));
        }
    } else {
        task_section.push_str("\n## 任务级提示词列表 (Task Prompts):\n无额外任务级提示词\n");
    }
    parts.push(task_section);

    // 3. REQUIREMENT (Requirement Specification & Prompts / 需求规格与需求级提示词)
    if let Some(req) = requirement {
        let mut req_section = format!(
            "# 3. 所属需求与规格提示词 (Requirement Specification & Prompts)\n- 需求ID: {}\n- 需求标题: {}\n- 优先级: {}\n- 状态: {}\n- 需求详情与验收标准:\n{}\n",
            req.id, req.title, req.priority, req.status, req.content.trim()
        );

        if !requirement_prompts.is_empty() {
            req_section.push_str("\n## 需求级提示词列表 (Requirement Prompts):\n");
            for (i, p) in requirement_prompts.iter().enumerate() {
                req_section.push_str(&format!("### [需求提示词 #{}] (ID: {})\n{}\n\n", i + 1, p.id, p.content.trim()));
            }
        } else {
            req_section.push_str("\n## 需求级提示词列表 (Requirement Prompts):\n无额外需求级提示词\n");
        }
        parts.push(req_section);
    } else {
        parts.push("# 3. 所属需求与规格提示词 (Requirement Specification & Prompts)\n未关联特定需求 (Standalone Task)\n".to_string());
    }

    // 4. PROJECT (Project Context & Multi-Git & Prompts / 项目上下文与项目级提示词)
    let mut proj_section = format!(
        "# 4. 项目上下文与通用提示词 (Project Context & Prompts)\n- 项目ID: {}\n- 项目名称: {}\n- 项目描述: {}\n",
        project.id,
        project.name,
        project.description.trim()
    );

    if !project.repos.is_empty() {
        proj_section.push_str("\n## 多代码库配置 (Multi-Git Repositories):\n");
        for (i, repo) in project.repos.iter().enumerate() {
            proj_section.push_str(&format!(
                "- [代码库 #{}: {}]{}\n  - 仓库地址: {}\n  - 分支: {}\n  - 本地宿主机目录: {}\n",
                i + 1,
                repo.label,
                if repo.is_default { " (默认/Primary)" } else { "" },
                repo.git_url,
                repo.branch,
                repo.local_dir
            ));
        }
    } else {
        proj_section.push_str(&format!(
            "- Git 仓库: {}\n- 分支: {}\n- 工作目录: {}\n",
            project.git_url, project.branch, project.working_dir
        ));
    }

    if !project_prompts.is_empty() {
        proj_section.push_str("\n## 项目级通用提示词列表 (Project Prompts):\n");
        for (i, p) in project_prompts.iter().enumerate() {
            proj_section.push_str(&format!("### [项目提示词 #{}] (ID: {})\n{}\n\n", i + 1, p.id, p.content.trim()));
        }
    } else {
        proj_section.push_str("\n## 项目级通用提示词列表 (Project Prompts):\n无额外项目级提示词\n");
    }
    parts.push(proj_section);

    // 5. Execution Guidelines for Pi agent toolchain
    parts.push(
        "# 5. 执行准则 (Execution Guidelines)\n- Pi Agent 运行于当前宿主机 (App Host)，请使用内置工具链 (read, write, edit, bash) 开展工作。\n- 遵循现有工程规范与代码风格。\n- 完成代码改动后，在对应代码库目录运行必要测试以确保质量。\n".to_string()
    );

    parts.join("\n")
}

/// Helper to verify section order indices in a prompt
#[allow(dead_code)]
pub fn verify_prompt_order(prompt: &str) -> bool {
    let input_idx = prompt.find("# 1. 附加输入");
    let task_idx = prompt.find("# 2. 任务目标");
    let req_idx = prompt.find("# 3. 所属需求");
    let proj_idx = prompt.find("# 4. 项目上下文");

    match (input_idx, task_idx, req_idx, proj_idx) {
        (Some(i), Some(t), Some(r), Some(p)) => i < t && t < r && r < p,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compose_prompt_order_with_multi_prompts() {
        let project = Project {
            id: "proj-1".to_string(),
            name: "DevForge Demo".to_string(),
            description: "DevForge Project Description".to_string(),
            git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
            working_dir: "/workspace/vibecoding-one".to_string(),
            branch: "main".to_string(),
            repos: vec![
                ProjectRepo {
                    id: "repo-1".to_string(),
                    project_id: "proj-1".to_string(),
                    label: "frontend".to_string(),
                    git_url: "https://github.com/snpyeso/vibecoding-one.git".to_string(),
                    branch: "main".to_string(),
                    local_dir: "/workspace/vibecoding-one/frontend".to_string(),
                    is_default: true,
                    created_at: "2026-08-31T00:00:00Z".to_string(),
                    updated_at: "2026-08-31T00:00:00Z".to_string(),
                },
                ProjectRepo {
                    id: "repo-2".to_string(),
                    project_id: "proj-1".to_string(),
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
            id: "req-1".to_string(),
            project_id: "proj-1".to_string(),
            title: "User Auth Spec".to_string(),
            content: "Implement JWT login and token verification".to_string(),
            priority: "high".to_string(),
            status: "in_progress".to_string(),
            created_at: "2026-08-31T00:00:00Z".to_string(),
            updated_at: "2026-08-31T00:00:00Z".to_string(),
        };

        let task = Task {
            id: "task-1".to_string(),
            project_id: "proj-1".to_string(),
            requirement_id: Some("req-1".to_string()),
            repo_ids: vec!["repo-1".to_string(), "repo-2".to_string()],
            title: "Write auth handler".to_string(),
            task_type: "develop".to_string(),
            description: "Create login API route in axum".to_string(),
            user_input: Some("Use sha256 or bcrypt for password hashing".to_string()),
            status: "pending".to_string(),
            composed_prompt: None,
            created_at: "2026-08-31T00:00:00Z".to_string(),
            updated_at: "2026-08-31T00:00:00Z".to_string(),
        };

        let task_prompts = vec![
            Prompt {
                id: "tp-1".to_string(),
                owner_type: "task".to_string(),
                owner_id: "task-1".to_string(),
                sort_order: 0,
                content: "Task Prompt Alpha: Ensure token expiry is 24h".to_string(),
                created_at: "2026-08-31T00:00:00Z".to_string(),
                updated_at: "2026-08-31T00:00:00Z".to_string(),
            },
            Prompt {
                id: "tp-2".to_string(),
                owner_type: "task".to_string(),
                owner_id: "task-1".to_string(),
                sort_order: 1,
                content: "Task Prompt Beta: Return 401 on invalid token".to_string(),
                created_at: "2026-08-31T00:00:00Z".to_string(),
                updated_at: "2026-08-31T00:00:00Z".to_string(),
            },
        ];

        let req_prompts = vec![
            Prompt {
                id: "rp-1".to_string(),
                owner_type: "requirement".to_string(),
                owner_id: "req-1".to_string(),
                sort_order: 0,
                content: "Req Prompt Alpha: All endpoints must follow REST standards".to_string(),
                created_at: "2026-08-31T00:00:00Z".to_string(),
                updated_at: "2026-08-31T00:00:00Z".to_string(),
            },
        ];

        let proj_prompts = vec![
            Prompt {
                id: "pp-1".to_string(),
                owner_type: "project".to_string(),
                owner_id: "proj-1".to_string(),
                sort_order: 0,
                content: "Proj Prompt Alpha: Use async/await and rust idiom".to_string(),
                created_at: "2026-08-31T00:00:00Z".to_string(),
                updated_at: "2026-08-31T00:00:00Z".to_string(),
            },
        ];

        let prompt = compose_prompt_full(
            Some("Extra user note"),
            Some("multi-git-tag"),
            &task,
            &task_prompts,
            Some(&requirement),
            &req_prompts,
            &project,
            &proj_prompts,
            &project.repos,
        );

        assert!(verify_prompt_order(&prompt), "Prompt order must be: input -> task -> requirement -> project");

        let pos_input = prompt.find("# 1. 附加输入").unwrap();
        let pos_task_head = prompt.find("# 2. 任务目标").unwrap();
        let pos_tp1 = prompt.find("Task Prompt Alpha").unwrap();
        let pos_tp2 = prompt.find("Task Prompt Beta").unwrap();
        let pos_req_head = prompt.find("# 3. 所属需求").unwrap();
        let pos_rp1 = prompt.find("Req Prompt Alpha").unwrap();
        let pos_proj_head = prompt.find("# 4. 项目上下文").unwrap();
        let pos_pp1 = prompt.find("Proj Prompt Alpha").unwrap();

        assert!(pos_input < pos_task_head);
        assert!(pos_task_head < pos_tp1);
        assert!(pos_tp1 < pos_tp2);
        assert!(pos_tp2 < pos_req_head);
        assert!(pos_req_head < pos_rp1);
        assert!(pos_rp1 < pos_proj_head);
        assert!(pos_proj_head < pos_pp1);

        assert!(prompt.contains("【携带标签重跑】Tag: multi-git-tag"));
        assert!(prompt.contains("Extra user note"));
        assert!(prompt.contains("目标代码库 (Target Repositories)"));
        assert!(prompt.contains("[backend]"));
        assert!(prompt.contains("多代码库配置 (Multi-Git Repositories)"));
        assert!(prompt.contains("frontend"));
        assert!(prompt.contains("backend"));
    }
}
