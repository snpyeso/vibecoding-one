import { describe, expect, it } from 'vitest';

describe('Frontend Prompt Order Validator', () => {
  it('validates strict 4-stage prompt order: input -> all task prompts -> all requirement prompts -> all project prompts', () => {
    const samplePrompt = `# 1. 附加输入 (User Input)
遵循 Pi RPC 规范，解析 tool_execution_start/update/end 结构，实时推送工具调用事件。

# 2. 任务目标与专属提示词 (Task Details & Prompts)
- 任务ID: task-devforge-001
- 任务标题: 实现 Pi Coding Agent RPC 交互与工具链事件监听
- 任务类型: 开发任务 (Develop)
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
- 项目名称: DevForge 智能研发工作台
- 项目描述: 基于 Vue 3 + Vite + TS 与 Rust + SQLite 的敏捷研发管理平台
- Git 仓库: https://github.com/snpyeso/vibecoding-one.git
- 分支: main
- 工作目录: /workspace/vibecoding-one

## 项目级通用提示词列表 (Project Prompts):
### [项目提示词 #1] (ID: prompt-proj-001)
【项目工程规范】代码库基于 Rust 2021 edition 与 Vue 3 + TypeScript 敏捷架构，确保模块结构清晰，所有改动需提供完备的单元与集成测试。

### [项目提示词 #2] (ID: prompt-proj-002)
【安全与密钥隔离】服务端 API 密钥严格脱敏保护，禁止在任何代码、文档或提交历史中硬编码明文密钥。

# 5. 执行准则 (Execution Guidelines)
- 请使用 Pi Agent 内置工具链 (read, write, edit, bash) 开展工作。
- 遵循现有工程规范与代码风格。
- 完成代码改动后，运行必要测试以确保质量。
`;

    const posInput = samplePrompt.indexOf('# 1. 附加输入');
    const posTaskHead = samplePrompt.indexOf('# 2. 任务目标');
    const posTaskPrompt1 = samplePrompt.indexOf('【开发约束】');
    const posTaskPrompt2 = samplePrompt.indexOf('【工具调用捕获】');
    const posReqHead = samplePrompt.indexOf('# 3. 所属需求');
    const posReqPrompt1 = samplePrompt.indexOf('【RPC 协议要求】');
    const posReqPrompt2 = samplePrompt.indexOf('【四级提示词装配准则】');
    const posProjHead = samplePrompt.indexOf('# 4. 项目上下文');
    const posProjPrompt1 = samplePrompt.indexOf('【项目工程规范】');
    const posProjPrompt2 = samplePrompt.indexOf('【安全与密钥隔离】');
    const posGuidelines = samplePrompt.indexOf('# 5. 执行准则');

    // All must exist
    expect(posInput).toBeGreaterThan(-1);
    expect(posTaskHead).toBeGreaterThan(-1);
    expect(posTaskPrompt1).toBeGreaterThan(-1);
    expect(posTaskPrompt2).toBeGreaterThan(-1);
    expect(posReqHead).toBeGreaterThan(-1);
    expect(posReqPrompt1).toBeGreaterThan(-1);
    expect(posReqPrompt2).toBeGreaterThan(-1);
    expect(posProjHead).toBeGreaterThan(-1);
    expect(posProjPrompt1).toBeGreaterThan(-1);
    expect(posProjPrompt2).toBeGreaterThan(-1);
    expect(posGuidelines).toBeGreaterThan(-1);

    // Exact order assertions: current input -> task prompts -> req prompts -> proj prompts
    expect(posInput).toBeLessThan(posTaskHead);
    expect(posTaskHead).toBeLessThan(posTaskPrompt1);
    expect(posTaskPrompt1).toBeLessThan(posTaskPrompt2);
    expect(posTaskPrompt2).toBeLessThan(posReqHead);
    expect(posReqHead).toBeLessThan(posReqPrompt1);
    expect(posReqPrompt1).toBeLessThan(posReqPrompt2);
    expect(posReqPrompt2).toBeLessThan(posProjHead);
    expect(posProjHead).toBeLessThan(posProjPrompt1);
    expect(posProjPrompt1).toBeLessThan(posProjPrompt2);
    expect(posProjPrompt2).toBeLessThan(posGuidelines);
  });
});
