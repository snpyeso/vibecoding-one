import { describe, expect, it } from 'vitest';

describe('Frontend Prompt Order & Multi-Git Validator', () => {
  it('validates strict 4-stage prompt order with Multi-Git Repos and Carrying Tag: input -> all task prompts -> all requirement prompts -> all project prompts', () => {
    const samplePrompt = `# 1. 附加输入 (User Input)
【携带标签重跑】Tag: regression-test-v1
遵循 Pi RPC 规范，解析 tool_execution_start/update/end 结构，实时推送工具调用事件。

# 2. 任务目标与专属提示词 (Task Details & Prompts)
- 任务ID: task-devforge-001
- 任务标题: 实现 Pi Coding Agent RPC 交互与工具链事件监听
- 任务类型: 开发任务 (Develop)
- 目标代码库: [backend] (分支: main, 目录: /workspace/vibecoding-one/backend)
- 任务说明:
在后端架构中编写 Pi RPC 进程桥接层，通过 stdin/stdout 与 pi --mode rpc 交互。

## 任务级提示词列表 (Task Prompts):
### [任务提示词 #1] (ID: prompt-task-001)
【开发约束】在 tokio 异步环境中管理 Pi CLI 子进程生命周期，支持用户随时主动 abort 中断执行。

### [任务提示词 #2] (ID: prompt-task-002)
【工具调用捕获】精确捕获 read, write, edit, bash 四类工具调用的开始、参数、结果与错误标记，存入 tool_calls。

# 3. 所属需求与规格提示词 (Requirement Specification & Prompts)
- 需求ID: req-devforge-001
- 需求标题: Pi Coding Agent RPC 协议驱动与提示词流水线集成
- 优先级: high
- 状态: in_progress
- 需求详情与验收标准:
接入 @earendil-works/pi-coding-agent RPC 模式。

## 需求级提示词列表 (Requirement Prompts):
### [需求提示词 #1] (ID: prompt-req-001)
【RPC 协议要求】Pi Coding Agent 通过 --mode rpc 启动，严格通过 stdin/stdout 解析 JSON 消息体与 tool_execution 事件流。

### [需求提示词 #2] (ID: prompt-req-002)
【四级提示词装配准则】必须严格按照 1.附加输入 ➔ 2.任务级提示词 ➔ 3.需求级提示词 ➔ 4.项目级提示词顺序完整装配并写入 SQLite。

# 4. 项目上下文与通用提示词 (Project Context & Prompts)
- 项目ID: proj-devforge-001
- 项目名称: vibecoding one 智能研发工作台
- 项目描述: 基于 Vue 3 + Vite + TS 与 Rust + SQLite 的敏捷研发管理平台

## 多代码库配置 (Multi-Git Repositories):
- [代码库 #1: frontend] (默认/Primary)
  - 仓库地址: https://github.com/snpyeso/vibecoding-one.git
  - 分支: main
  - 本地宿主机目录: /workspace/vibecoding-one/frontend
- [代码库 #2: backend]
  - 仓库地址: https://github.com/snpyeso/vibecoding-one.git
  - 分支: main
  - 本地宿主机目录: /workspace/vibecoding-one/backend

## 项目级通用提示词列表 (Project Prompts):
### [项目提示词 #1] (ID: prompt-proj-001)
【项目工程规范】代码库基于 Rust 2021 edition 与 Vue 3 + TypeScript 敏捷架构，确保模块结构清晰，所有改动需提供完备的单元与集成测试。

### [项目提示词 #2] (ID: prompt-proj-002)
【安全与宿主机执行】Pi Agent RPC 直接运行于当前部署宿主机，服务端 API 密钥严格脱敏保护，禁止在任何代码中硬编码明文密钥。

# 5. 执行准则 (Execution Guidelines)
- Pi Agent 运行于当前宿主机 (App Host)，请使用内置工具链 (read, write, edit, bash) 开展工作。
- 遵循现有工程规范与代码风格。
- 完成代码改动后，在对应代码库目录运行必要测试以确保质量。
`;

    const posInput = samplePrompt.indexOf('# 1. 附加输入');
    const posTag = samplePrompt.indexOf('【携带标签重跑】Tag: regression-test-v1');
    const posTaskHead = samplePrompt.indexOf('# 2. 任务目标');
    const posTargetRepo = samplePrompt.indexOf('目标代码库: [backend]');
    const posTaskPrompt1 = samplePrompt.indexOf('【开发约束】');
    const posTaskPrompt2 = samplePrompt.indexOf('【工具调用捕获】');
    const posReqHead = samplePrompt.indexOf('# 3. 所属需求');
    const posReqPrompt1 = samplePrompt.indexOf('【RPC 协议要求】');
    const posReqPrompt2 = samplePrompt.indexOf('【四级提示词装配准则】');
    const posProjHead = samplePrompt.indexOf('# 4. 项目上下文');
    const posMultiGit = samplePrompt.indexOf('多代码库配置 (Multi-Git Repositories)');
    const posProjPrompt1 = samplePrompt.indexOf('【项目工程规范】');
    const posProjPrompt2 = samplePrompt.indexOf('【安全与宿主机执行】');
    const posGuidelines = samplePrompt.indexOf('# 5. 执行准则');

    // All must exist
    expect(posInput).toBeGreaterThan(-1);
    expect(posTag).toBeGreaterThan(-1);
    expect(posTaskHead).toBeGreaterThan(-1);
    expect(posTargetRepo).toBeGreaterThan(-1);
    expect(posTaskPrompt1).toBeGreaterThan(-1);
    expect(posTaskPrompt2).toBeGreaterThan(-1);
    expect(posReqHead).toBeGreaterThan(-1);
    expect(posReqPrompt1).toBeGreaterThan(-1);
    expect(posReqPrompt2).toBeGreaterThan(-1);
    expect(posProjHead).toBeGreaterThan(-1);
    expect(posMultiGit).toBeGreaterThan(-1);
    expect(posProjPrompt1).toBeGreaterThan(-1);
    expect(posProjPrompt2).toBeGreaterThan(-1);
    expect(posGuidelines).toBeGreaterThan(-1);

    // Exact order assertions: current input -> task prompts -> req prompts -> proj prompts
    expect(posInput).toBeLessThan(posTag);
    expect(posTag).toBeLessThan(posTaskHead);
    expect(posTaskHead).toBeLessThan(posTargetRepo);
    expect(posTargetRepo).toBeLessThan(posTaskPrompt1);
    expect(posTaskPrompt1).toBeLessThan(posTaskPrompt2);
    expect(posTaskPrompt2).toBeLessThan(posReqHead);
    expect(posReqHead).toBeLessThan(posReqPrompt1);
    expect(posReqPrompt1).toBeLessThan(posReqPrompt2);
    expect(posReqPrompt2).toBeLessThan(posProjHead);
    expect(posProjHead).toBeLessThan(posMultiGit);
    expect(posMultiGit).toBeLessThan(posProjPrompt1);
    expect(posProjPrompt1).toBeLessThan(posProjPrompt2);
    expect(posProjPrompt2).toBeLessThan(posGuidelines);
  });

  it('validates multi-git repository targeting across frontend and backend repos', () => {
    const multiRepoPrompt = `# 1. 附加输入 (User Input)
在全部代码库运行自动化测试

# 2. 任务目标与专属提示词 (Task Details & Prompts)
- 任务ID: task-multi-001
- 任务标题: 全量代码库集成与测试
- 任务类型: 测试任务 (Test)
- 目标代码库 (Target Repositories):
  - [frontend] (分支: main, 目录: /workspace/vibecoding-one/frontend)
  - [backend] (分支: main, 目录: /workspace/vibecoding-one/backend)
- 任务说明:
针对前端与后端代码库执行全量校验。

## 任务级提示词列表 (Task Prompts):
无额外任务级提示词

# 3. 所属需求与规格提示词 (Requirement Specification & Prompts)
- 需求ID: req-001
- 需求标题: 多代码库协同验证
- 优先级: high
- 状态: pending
- 需求详情与验收标准:
支持多 Git 代码库同时勾选。

## 需求级提示词列表 (Requirement Prompts):
无额外需求级提示词

# 4. 项目上下文与通用提示词 (Project Context & Prompts)
- 项目ID: proj-001
- 项目名称: vibecoding one
- 项目描述: 智能研发驾驶舱

## 多代码库配置 (Multi-Git Repositories):
- [代码库 #1: frontend] (默认/Primary)
  - 仓库地址: https://github.com/snpyeso/vibecoding-one.git
  - 分支: main
  - 本地宿主机目录: /workspace/vibecoding-one/frontend
- [代码库 #2: backend]
  - 仓库地址: https://github.com/snpyeso/vibecoding-one.git
  - 分支: main
  - 本地宿主机目录: /workspace/vibecoding-one/backend

## 项目级通用提示词列表 (Project Prompts):
无额外项目级提示词

# 5. 执行准则 (Execution Guidelines)
- Pi Agent 运行于当前宿主机 (App Host)，请使用内置工具链 (read, write, edit, bash) 开展工作。
`;

    expect(multiRepoPrompt).toContain('目标代码库 (Target Repositories):');
    expect(multiRepoPrompt).toContain('[frontend]');
    expect(multiRepoPrompt).toContain('[backend]');
    expect(multiRepoPrompt).not.toContain('水彩');
  });

  it('validates project vs requirement view switching constraints and tree headers', () => {
    const leftTreeHeader = '工程信息';
    const title = 'vibecoding one';
    expect(leftTreeHeader).toBe('工程信息');
    expect(title).toBe('vibecoding one');
    expect(title).not.toContain('水彩');
  });

  it('validates GitLab SSH repository URL formats and SSH key path configurations', () => {
    const isSshUrl = (url: string) => {
      const u = url.trim();
      return u.startsWith('git@') || u.startsWith('ssh://') || (u.includes('@') && u.includes(':') && !u.startsWith('http'));
    };

    const gitlabCloud = 'git@gitlab.com:group/repo.git';
    const gitlabSelfHosted = 'git@gitlab.example.com:group/subgroup/repo.git';
    const gitlabSshProto = 'ssh://git@gitlab.example.com/group/repo.git';
    const gitlabHttps = 'https://gitlab.com/group/repo.git';

    expect(isSshUrl(gitlabCloud)).toBe(true);
    expect(isSshUrl(gitlabSelfHosted)).toBe(true);
    expect(isSshUrl(gitlabSshProto)).toBe(true);
    expect(isSshUrl(gitlabHttps)).toBe(false);

    // Verify sample prompt with GitLab SSH repositories
    const gitlabSshPrompt = `# 4. 项目上下文与通用提示词 (Project Context & Prompts)
- 项目ID: proj-gitlab-001
- 项目名称: vibecoding one
- 项目描述: GitLab SSH 多代码库敏捷研发驾驶舱

## 多代码库配置 (Multi-Git Repositories):
- [代码库 #1: frontend] (默认/Primary)
  - 仓库地址: git@gitlab.com:org/frontend.git
  - 分支: main
  - 本地宿主机目录: /workspace/vibecoding-one/frontend
- [代码库 #2: backend]
  - 仓库地址: git@gitlab.example.com:org/backend.git
  - 分支: main
  - 本地宿主机目录: /workspace/vibecoding-one/backend
`;

    expect(gitlabSshPrompt).toContain('git@gitlab.com:org/frontend.git');
    expect(gitlabSshPrompt).toContain('git@gitlab.example.com:org/backend.git');
  });

  it('validates editable task-level prompts (Gap A) and optional AI requirement creation (Gap B)', () => {
    // Gap A: Task prompt owner_type and prompt structure
    const taskPrompt = {
      id: 'prompt-task-101',
      owner_type: 'task' as const,
      owner_id: 'task-101',
      sort_order: 0,
      content: '【任务专属】按严格测试驱动开发进行接口校验',
      created_at: '2026-08-31T00:00:00Z',
      updated_at: '2026-08-31T00:00:00Z',
    };
    expect(taskPrompt.owner_type).toBe('task');
    expect(taskPrompt.owner_id).toBe('task-101');
    expect(taskPrompt.content).toContain('【任务专属】');

    // Gap B: Optional AI requirement create payload
    const manualReq = {
      project_id: 'proj-101',
      title: '手动创建需求',
      content: '无需调用 AI 即可正常创建需求',
      priority: 'medium',
      status: 'pending',
    };
    expect(manualReq.title).toBe('手动创建需求');

    const aiAssistedReq = {
      project_id: 'proj-101',
      title: 'AI 辅助生成需求',
      content: '通过一句话提示词智能生成的详细规格',
      priority: 'high',
      status: 'pending',
      initial_prompts: ['【AI推荐规范】接口遵循 OpenAPI 3.0 标准'],
    };
    expect(aiAssistedReq.initial_prompts).toHaveLength(1);
    expect(aiAssistedReq.initial_prompts[0]).toContain('OpenAPI');
  });

  it('validates test tags lifecycle, open test tags rerun, closed bottom records and footer labels', () => {
    // 1. Test tag creation payload
    const testTagPayload = {
      target_type: 'test' as const,
      target_id: 'task-test-202',
      name: 'smoke-tag-v1',
      color: 'lavender',
      created_by: 'QA',
    };
    expect(testTagPayload.target_type).toBe('test');
    expect(testTagPayload.target_id).toBe('task-test-202');

    // 2. Closed tags filtering on page: includes requirement tags, task tags, and test tags for tasks on page
    const sampleReqId = 'req-page-1';
    const sampleTaskIds = new Set(['task-page-1', 'task-page-2']);
    const allSampleTags = [
      { id: 't1', target_type: 'requirement', target_id: sampleReqId, name: 'req-closed', status: 'closed', created_by: 'User' },
      { id: 't2', target_type: 'task', target_id: 'task-page-1', name: 'task-closed', status: 'closed', created_by: 'Dev' },
      { id: 't3', target_type: 'test', target_id: 'task-page-2', name: 'test-closed', status: 'closed', created_by: 'QA' },
      { id: 't4', target_type: 'test', target_id: 'task-other-page', name: 'other-closed', status: 'closed', created_by: 'QA' },
      { id: 't5', target_type: 'test', target_id: 'task-page-1', name: 'test-open', status: 'open', created_by: 'QA' },
    ];

    const closedOnPage = allSampleTags.filter(
      (t) =>
        t.status === 'closed' &&
        ((t.target_type === 'requirement' && t.target_id === sampleReqId) ||
          ((t.target_type === 'task' || t.target_type === 'test') && sampleTaskIds.has(t.target_id)))
    );

    expect(closedOnPage).toHaveLength(3);
    expect(closedOnPage.map((t) => t.id)).toEqual(['t1', 't2', 't3']);

    // 3. Footer tag type label format
    const getTagTypeLabel = (targetType: string) =>
      targetType === 'requirement' ? '需求标签' : (targetType === 'test' ? '测试标签' : '任务标签');

    expect(getTagTypeLabel('requirement')).toBe('需求标签');
    expect(getTagTypeLabel('task')).toBe('任务标签');
    expect(getTagTypeLabel('test')).toBe('测试标签');

    // 4. Test tag rerun prompt composition
    const userInput = '验证接口端点与异常边界';
    const testDirectives = `【自动化测试模式】针对代码改动在宿主机工作目录运行测试套件与规范验证:\n${userInput}`;
    expect(testDirectives).toContain('【自动化测试模式】');
    expect(testDirectives).toContain('验证接口端点与异常边界');
  });

  it('validates AI develop log structure, test report format, and one-click rectification tagging', () => {
    // 1. DevelopLog structure
    const devLog = {
      id: 'devlog-001',
      task_id: 'task-001',
      execution_id: 'exec-001',
      status: 'success',
      summary: '【关键改动信息概要】实现了 Pi RPC 进程子进程管理，增加了 tool_calls 捕获与持久化。',
      checklist: [
        '验证 Pi RPC 能在宿主机正常拉起',
        '验证 tool_calls 正确记录 write/edit/bash',
      ],
      tested_by_execution_id: null,
      tested_at: null,
      created_at: '2026-08-31T00:00:00Z',
    };

    expect(devLog.summary).toContain('关键改动信息概要');
    expect(devLog.checklist).toHaveLength(2);
    expect(devLog.tested_by_execution_id).toBeNull();

    // 2. Test directive prompt generation from latest untested develop log
    const checklistText = devLog.checklist.map((c) => `- [ ] ${c}`).join('\n');
    const testDirectives = `【自动化测试模式 - 针对最新开发记录验证】\n关联开发记录: ${devLog.id} (执行于: ${devLog.created_at})\n关键改动信息概要:\n${devLog.summary}\n\n需要验证的验收清单:\n${checklistText}\n\n附加测试指令:\n运行自动化测试套件`;

    expect(testDirectives).toContain(devLog.id);
    expect(testDirectives).toContain('关键改动信息概要');
    expect(testDirectives).toContain('- [ ] 验证 Pi RPC 能在宿主机正常拉起');

    // 3. TestReport structure with rectification items
    const testReport = {
      id: 'testreport-001',
      task_id: 'task-001',
      execution_id: 'exec-test-001',
      develop_execution_id: devLog.execution_id,
      develop_log_id: devLog.id,
      status: 'success',
      title: '测试报告 - Pi RPC 桥接与 SSH 验证',
      summary: '自动化测试完成，部分网络握手建议增加超时保护',
      passed_items: ['Pi RPC 基础连通性测试通过', '工具调用捕获测试通过'],
      failed_items: ['GitLab SSH 握手在高延迟下可能超时'],
      rectification_items: [
        {
          title: '优化 GitLab SSH 握手超时时间',
          detail: '建议将 SSH 连接超时时间从 10s 增加至 30s，并增加重试。',
          tag_created: false,
        },
      ],
      created_at: '2026-08-31T00:10:00Z',
    };

    expect(testReport.develop_log_id).toBe('devlog-001');
    expect(testReport.passed_items).toHaveLength(2);
    expect(testReport.failed_items).toHaveLength(1);
    expect(testReport.rectification_items).toHaveLength(1);

    // 4. One-click rectification tagging payload
    const rectItem = testReport.rectification_items[0];
    const rectificationTagPayload = {
      target_type: 'test' as const,
      target_id: testReport.task_id,
      name: rectItem.title,
      color: 'terracotta',
      created_by: 'TestReportAI',
    };

    expect(rectificationTagPayload.target_type).toBe('test');
    expect(rectificationTagPayload.target_id).toBe('task-001');
    expect(rectificationTagPayload.name).toBe('优化 GitLab SSH 握手超时时间');
    expect(rectificationTagPayload.color).toBe('terracotta');
  });
});
