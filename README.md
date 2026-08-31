# DevForge 智能敏捷研发工作台

[![Rust](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Vue3](https://img.shields.io/badge/Vue-3.5-brightgreen.svg)](https://vuejs.org/)
[![Vite](https://img.shields.io/badge/Vite-6.0-blueviolet.svg)](https://vitejs.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue.svg)](https://www.typescriptlang.org/)
[![SQLite](https://img.shields.io/badge/SQLite-3-lightgrey.svg)](https://www.sqlite.org/)
[![Pi Agent](https://img.shields.io/badge/Pi%20Agent-RPC%20v0.74+-emerald.svg)](https://pi.dev)

DevForge 是一套面向 AI 原生软件工程的敏捷研发工作台，采用 **Vue 3 + Vite + TypeScript** 现代化中文前端与 **Rust (Axum) + SQLite** 高性能后端，深度集成官方 **Pi Coding Agent (`pi.dev` / `@earendil-works/pi-coding-agent`)** RPC 协议与工具链调度。

---

## 🌟 核心特性与架构规范

### 1. 严格四级提示词装配流水线 (Prompt Pipeline)
DevForge 在组装给 Pi Coding Agent 的提示词时，严格遵循以下四级递进顺序：
1. **附加输入 (`input`)**：用户追加的即时指令、额外算法约束或运行时参数，置于最顶层。
2. **任务目标 (`task`)**：当前任务类型（研发 `develop` / 测试 `test`）、标题与详细实现说明。
3. **所属需求 (`requirement`)**：业务规格说明、验收准则与技术指标。
4. **项目上下文 (`project`)**：Git 仓库地址、工作目录、分支与工程全局背景。

所有生成的组合提示词均自动持久化存储至 SQLite 数据库 (`tasks.composed_prompt`)，并在前端与后端单元测试中提供严格的顺序断言校验：
$$\text{Index}(\text{input}) < \text{Index}(\text{task}) < \text{Index}(\text{requirement}) < \text{Index}(\text{project})$$

### 2. 服务端 API 密钥安全脱敏 (Server-Side Masking)
- 支持 **Google Gemini**、**OpenAI** 以及 **OpenAI 兼容协议 (DeepSeek, Ollama, vLLM 等)**。
- 密钥在服务端安全持久化存储，前端获取设置时自动返回脱敏占位符（如 `sk-proj-****abcd`、`AIzaSy****1234`）。
- 提交更新时，若前端保留脱敏占位符，后端智能识别并保留数据库中原有真实密钥，杜绝密钥在网络与日志中明文暴露。

### 3. Pi Coding Agent RPC 协议驱动
- 遵循官方 `@earendil-works/pi-coding-agent` RPC 标准模式 (`pi --mode rpc`)，严禁使用自制 diff 工具。
- 通过标准输入输出 (JSONL) 实时调度 Pi Agent 内置工具链：
  - `read`：读取工程文件内容与上下文；
  - `write`：创建与覆写工程源码文件；
  - `edit`：基于模式匹配与代码定位精确修改文件；
  - `bash`：在项目工作目录安全执行终端构建与测试命令。
- 后端通过 Server-Sent Events (SSE) 向前端实时推送 Agent 思考过程、工具调用参数与执行结果。

### 4. 自动数据库初始化与种子数据 (Seed Data)
数据库初始化时自动填充示例数据：
- **1 个项目**：`DevForge 智能研发工作台` (`https://github.com/snpyeso/vibecoding-one.git`)
- **1 条需求**：`Pi Coding Agent RPC 协议驱动与提示词流水线集成`
- **2 个任务**：
  - `[develop]` 实现 Pi Coding Agent RPC 交互与工具链事件监听
  - `[test]` 自动化测试套件：提示词顺序与服务端脱敏验证

---

## 📁 目录结构

```text
vibecoding-one/
├── backend/                  # Rust Axum 后端
│   ├── Cargo.toml            # 依赖配置
│   ├── src/
│   │   ├── main.rs           # 服务启动与路由装配
│   │   ├── lib.rs            # 核心库导出
│   │   ├── models.rs         # 业务实体 (Project, Requirement, Task, Settings)
│   │   ├── db.rs             # SQLite 连接池、迁移与种子数据
│   │   ├── prompt.rs         # 4 级提示词装配器与顺序验证
│   │   ├── agent.rs          # Pi Coding Agent RPC 进程管理器与事件流
│   │   ├── git.rs            # Git 工作区与仓库状态检查
│   │   ├── masking.rs        # 服务端 API Key 脱敏解析
│   │   └── api.rs            # RESTful API 与 SSE 端点
│   └── tests/
│       └── integration_tests.rs # 提示词定序、持久化与脱敏集成测试
├── frontend/                 # Vue 3 + Vite + TypeScript 前端
│   ├── package.json
│   ├── vite.config.ts        # Vite 配置与后端代理
│   ├── tailwind.config.js    # TailwindCSS 样式配置
│   └── src/
│       ├── main.ts           # Vue 入口
│       ├── App.vue           # 根组件
│       ├── types/            # TypeScript 类型定义
│       ├── api/              # API Client 与 SSE 订阅
│       ├── router/           # 路由系统
│       ├── stores/           # Pinia 状态管理
│       ├── components/       # 模态框、执行控制台与导航组件
│       ├── views/            # 项目、需求、任务、提示词装配与设置视图
│       └── tests/            # 前端提示词顺序校验测试
├── package.json              # 根目录统一构建脚本
└── README.md
```

---

## 🚀 快速开始

### 环境依赖
- **Rust**: 1.85.0+ (`cargo`)
- **Node.js**: v20+ / v22+ (`npm`)
- **Pi Coding Agent**: `@earendil-works/pi-coding-agent` (可选全局安装 `npm i -g @earendil-works/pi-coding-agent@legacy-node20`)

### 1. 运行后端 (Rust)
```bash
cd backend
cargo run
```
后端默认运行在 `http://127.0.0.1:3000`，自动初始化 SQLite 数据库 `devforge.db` 并填充种子数据。

### 2. 运行前端 (Vue 3)
```bash
cd frontend
npm install
npm run dev
```
前端开发服务器启动于 `http://localhost:5173`。

---

## 🧪 测试与质量验证

### 运行后端测试套件
```bash
cargo test --manifest-path backend/Cargo.toml
```
测试内容包含：
- ✅ 严格四级提示词顺序断言 (`assert idx_input < idx_task < idx_req < idx_proj`)
- ✅ SQLite 数据库初始化与种子项目、需求、任务持久化验证
- ✅ Gemini 与 OpenAI 密钥服务端脱敏与安全保留更新逻辑

### 运行前端测试与构建
```bash
cd frontend
npm test       # 运行 Vitest 测试
npm run build  # 运行 vue-tsc 类型检查与 Vite 生产打包
```

---

## 🔌 API 核心端点

| 方法 | 路径 | 描述 |
|---|---|---|
| `GET` | `/api/health` | 服务健康检查与版本状态 |
| `GET` | `/api/settings` | 获取系统设置 (API Key 自动脱敏) |
| `POST` | `/api/settings` | 更新模型设置 (自动安全过滤脱敏占位符) |
| `POST` | `/api/settings/test` | 测试服务商连通性 (Gemini / OpenAI / Custom) |
| `GET` | `/api/projects` | 获取所有项目列表 |
| `GET` | `/api/projects/:id/git/status` | 获取指定项目的 Git 工作区与分支状态 |
| `GET` | `/api/requirements` | 获取需求看板列表 (支持按项目过滤) |
| `GET` | `/api/tasks` | 获取任务列表 (支持按项目/需求/类型/状态过滤) |
| `POST` | `/api/tasks/:id/compose-prompt` | 按照 4 级顺序装配提示词并持久化 |
| `POST` | `/api/tasks/:id/run` | 启动 Pi Coding Agent (RPC 模式) 运行任务 |
| `POST` | `/api/tasks/:id/abort` | 终止正在执行的 Pi Agent 任务 |
| `GET` | `/api/executions/:id/events` | SSE 实时事件流 (工具调用、思考、日志) |

---

## 📄 开源许可证
本项目采用 [MIT License](LICENSE) 开源许可。
