# vibecoding one 智能敏捷研发驾驶舱

[![Rust](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Vue3](https://img.shields.io/badge/Vue-3.5-brightgreen.svg)](https://vuejs.org/)
[![Vite](https://img.shields.io/badge/Vite-6.0-blueviolet.svg)](https://vitejs.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue.svg)](https://www.typescriptlang.org/)
[![SQLite](https://img.shields.io/badge/SQLite-3-lightgrey.svg)](https://www.sqlite.org/)
[![Pi Agent](https://img.shields.io/badge/Pi%20Agent-RPC%20v0.74+-emerald.svg)](https://pi.dev)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**vibecoding one** 是一套专为 AI 原生软件工程打造的敏捷研发驾驶舱。系统采用 **Vue 3 + Vite + TypeScript** 现代化前端与 **Rust (Axum) + SQLite** 高性能后端，深度融合官方 **Pi Coding Agent (`pi.dev` / `@earendil-works/pi-coding-agent`)** RPC 协议与本地宿主机工具链调度。

[English Documentation (README.md)](README.md) | **[中文文档 (README.zh.md)](README.zh.md)**

---

## 🎨 界面展示与架构图示 (Screenshots & System Architecture)

### 1. 研发驾驶舱主页全貌 (Cockpit Home Overview)
![01-cockpit-home](docs/screenshots/01-cockpit-home.png)

### 2. 工程信息树与多代码库管理 (工程信息树 / 点项目看需求列表)
![02-project-view](docs/screenshots/02-project-view.png)

### 3. 需求规格看板与AI智能拆解 (需求视图 / 点需求看任务)
![03-requirement-view](docs/screenshots/03-requirement-view.png)

### 4. 敏捷任务树与双按钮驱动 (开发 / 测试)
![04-task-tree](docs/screenshots/04-task-tree.png)

### 5. 提示词编辑器与四级继承流水线 (提示词编辑器)
![05-prompt-editor](docs/screenshots/05-prompt-editor.png)

### 6. 测试标签体系与整改点流转 (测试标签与一键打标)
![06-test-tags](docs/screenshots/06-test-tags.png)

### 7. 驾驶舱设置与服务端密钥安全脱敏 (设置 / API Key 与 SSH 配置)
![07-settings](docs/screenshots/07-settings.png)

### 8. 历史标签审计与底部归档记录 (底部归档记录)
![08-archive-tags](docs/screenshots/08-archive-tags.png)

---

## 🌟 核心特性与架构规范

### 1. 多 Git 代码库协同架构 (Multi-Git per Project)
- **取代单一 `git_url`**：每个工程项目支持管理多个独立的 Git 仓库（如前端 `frontend`、后端 `backend`、文档库 `docs` 等）。
- **完整仓库元数据**：每个仓库具备独立的标签 (`label`)、远程仓库地址 (`git_url`)、当前分支 (`branch`) 以及宿主机本地工作目录 (`local_dir`)。
- **定向任务调度**：创建任务与执行研发/测试时，可指定针对特定目标代码库，Pi Coding Agent 将在对应仓库目录精准执行修改与验证。

### 2. 宿主机本地 Pi RPC 驱动 (Local Host Execution)
- **本地宿主机运行，非云端黑盒**：Pi Coding Agent RPC 进程 (`pi --mode rpc`) **直接运行于当前部署宿主机（应用运行所在主机）**，而非云端沙箱环境。
- **标准工具链调度**：遵循官方标准通过标准输入输出 (JSONL) 实时调度宿主机本地工具：
  - `read`：读取宿主机项目目录源码与上下文；
  - `write`：在宿主机目录创建或覆写源码文件；
  - `edit`：基于精确模式匹配修改代码，杜绝自制 diff 缺陷；
  - `bash`：在宿主机代码库目录中直接执行终端构建与自动化测试命令。
- **实时事件推送**：后端通过 Server-Sent Events (SSE) 向前端流式推送 Agent 思考轨迹、工具调用参数与执行结果。

### 3. 标签全生命周期体系 (Tags on Requirement / Task / Test)
- **自由打标 (Anyone Can Tag)**：开发者、测试人员或评审者可随时为需求、任务、测试打上分类与状态标签（如 `#regression`、`#bug:auth`、`#v1.1-release`）。
- **开放标签携带重跑 (Open Tags Rerun)**：开放状态（Open）的标签直观展示在卡片顶部，用户点击「🚀 带标签重跑」即可启动 Pi Agent，将标签以最高优先级注入提示词第一级协同执行。
- **关闭标签底部归档 (Closed Tags as Bottom Record)**：用户点击关闭标签后，标签自动从活跃区移出，**仅作为历史审计记录留存于需求/任务页面的最底部记录栏**，保持工作台清爽整洁并支持随时重新开启。

### 4. 严格四级提示词装配流水线 (Prompt Pipeline)
装配给 Pi Coding Agent 的提示词严格遵循四级递进顺序：
1. **附加输入 (`input`)**：即时指令与携带重跑的标签（如 `【携带标签重跑】Tag: ...`），置于最顶层。
2. **任务目标 (`task`)**：当前任务类型（🌿 开发 `develop` / 🧪 测试 `test`）、目标代码库、标题与实现说明。
3. **所属需求 (`requirement`)**：业务规格说明、验收准则与技术指标。
4. **项目上下文 (`project`)**：多 Git 仓库配置列表（前端/后端地址、分支、本地目录）与全局规范。

顺序断言校验：
$$\text{Index}(\text{input}) < \text{Index}(\text{task}) < \text{Index}(\text{requirement}) < \text{Index}(\text{project})$$

### 5. 极简双按钮驱动 (Two Task Buttons)
任务卡片摒弃冗余操作，仅保留两个核心驱动按钮：
- **🌿 开 发 (Develop)**：驱动 Pi Agent 编写与重构代码。
- **🧪 测 试 (Test)**：驱动 Pi Agent 运行自动化测试套件与规范验证。

### 6. 服务端 API 密钥安全脱敏 (Server-Side Masking)
- 支持 **Google Gemini**、**OpenAI** 以及 **OpenAI 兼容协议 (DeepSeek, Ollama, vLLM 等)**。
- 密钥在服务端安全存储，前端获取时自动返回掩码（如 `sk-proj-****abcd`）。
- 提交更新时，若保留脱敏占位符，后端智能保留原密钥，杜绝密钥泄露。

---

## 💻 宿主机安装与快速启动

> **第一步（必须单独做）：全局安装 Pi Coding Agent**
>
> 启动本项目 **不会** 安装 Pi。`cargo run`、前端依赖安装、首次建库都不会带上它。
> 开发 / 测试按钮依赖宿主机 PATH 里的 `pi`（后端实际执行 `pi --mode rpc`）。
> 请先在 **VPS / Linux / macOS / Windows** 上全局安装 `@earendil-works/pi-coding-agent`，再执行 `pi --help` 验证。
> 具体命令见下面各系统章节第 1 步。
>
> 若启动任务时报 `无法启动 Pi CLI 进程 (pi --mode rpc)`，就是宿主机还没装好 `pi`。

### 宿主机必须手动安装（程序不会装）

| 依赖 | 版本 | 说明 |
|---|---|---|
| **Pi Coding Agent** | 全局命令 `pi` | **单独安装**；项目启动不安装 |
| Node.js | 20 或 22+ | 前端与全局安装 `pi` |
| Rust | 1.85+（`rustc` / `cargo`） | 编译后端 |
| Git | 2.30+ | 克隆本仓库与业务仓库 |
| OpenSSH | `ssh` | GitLab SSH 拉代码 |
| Windows 额外 | Visual Studio C++ Build Tools | 编译 Rust 必需 |

### 程序会自动安装

| 时机 | 会装什么 |
|---|---|---|
| 在 `frontend/` 安装前端依赖 | Vue / Vite 等包装入 `frontend/node_modules` |
| 在 `backend/` 执行 `cargo run` | Rust crates；SQLite 为 bundled，不必另装 libsqlite |
| 后端首次启动 | 自动创建 `devforge.db`（相对 `backend/` 工作目录） |

不要用仓库根目录的一键并发启动脚本：根 `package.json` 依赖不存在的 `concurrently` 和 `backend` 脚本。请开 **两个终端** 分别启动后端与前端。


### 依赖环境要求
- **Rust**: 1.85.0+ (`rustc`, `cargo`)
- **Node.js**: v20.x 或 v22.x+ (`node`, `npm`)
- **Pi Coding Agent**: `@earendil-works/pi-coding-agent` (全局安装)
- **Git**: 2.30+ (`git`)

---

### A. 在 Windows 环境下运行 (Windows PowerShell / CMD)

#### 1. 安装 Rust 与 Node.js
1. 下载并安装 [Rust for Windows (rustup-init.exe)](https://www.rust-lang.org/tools/install)。
2. 下载并安装 [Node.js LTS (v20+ 或 v22+)](https://nodejs.org/)。
3. 全局安装 Pi Coding Agent：
```powershell
npm install -g @earendil-works/pi-coding-agent
```

#### 2. 克隆项目与安装依赖
```powershell
git clone https://github.com/snpyeso/vibecoding-one.git
cd vibecoding-one

# 安装前端依赖
cd frontend
npm install
cd ..
```

#### 3. 启动后端服务 (Rust Axum)
打开第一个 PowerShell 终端：
```powershell
cd backend
cargo run
```
后端默认运行于 `http://127.0.0.1:3000`，自动初始化 SQLite 数据库 `devforge.db` 并加载种子数据。

#### 4. 启动前端服务 (Vue 3 Vite)
打开第二个 PowerShell 终端：
```powershell
cd frontend
npm run dev
```
前端开发服务器启动于 `http://localhost:5173`。

---

### B. 在 Linux 环境下运行 (Ubuntu / Debian / CentOS)

#### 1. 安装基础依赖与 Rust
```bash
# 更新软件包列表
sudo apt update && sudo apt install -y curl build-essential git

# 安装 Rust 工具链
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# 安装 Node.js (v20 LTS)
curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
sudo apt install -y nodejs

# 全局安装 Pi Coding Agent
npm install -g @earendil-works/pi-coding-agent
```

#### 2. 克隆项目与安装前端依赖
```bash
git clone https://github.com/snpyeso/vibecoding-one.git
cd vibecoding-one

cd frontend
npm install
cd ..
```

#### 3. 启动后端服务 (Rust Axum)
```bash
cd backend
cargo run
```
后端服务监听在 `http://127.0.0.1:3000`。

#### 4. 启动前端服务 (Vue 3 Vite)
```bash
cd frontend
npm run dev -- --host
```
在浏览器中访问 `http://localhost:5173` 进入研发驾驶舱。

---

---

### C. 在 macOS 上运行

1. 安装 Node / Git：brew install node git
2. 先全局安装 @earendil-works/pi-coding-agent（命令与 Windows / Linux 第 1 步相同），然后 pi --help
3. 安装 Rust（rustup），再 source cargo env
4. 克隆后进入 frontend/ 安装前端依赖，再进入 backend/ 执行 cargo run
5. 另开终端：在 frontend/ 执行开发服务器
6. 浏览器打开 http://127.0.0.1:5173

---

### D. VPS（与 Linux 相同）

把 VPS 当 Linux 宿主机：Pi 装在这台 VPS 上，业务 git 仓库也要在这台机器的磁盘上。

1. 按上面 B. Linux 安装 Pi、Rust、Node、Git、OpenSSH。
2. 后端：进入 backend/ 后 cargo run（默认 3000，可用环境变量 PORT 改）。
3. 前端：进入 frontend/ 后带 --host 启动开发服务器，让局域网 / 公网能访问 5173。
4. 安全组或防火墙放行 5173（以及是否直接暴露 3000）。生产可在前面挂 nginx 反代。


## 🌐 端口与网络配置

| 服务模块 | 默认端口 | 协议 / 路由 | 说明 |
|---|---|---|---|
| **后端 API (Rust)** | `3000` | HTTP / SSE (`/api/*`) | RESTful 接口与 Pi Agent SSE 事件流 |
| **前端 UI (Vite)** | `5173` | HTTP | Vue 3 驾驶舱（自动代理 `/api` 至 3000） |

---

## 🔑 AI 服务商与 API 密钥配置

进入驾驶舱右上角 **「⚙️ 驾驶舱设置」** 配置模型：

1. **OpenAI 官方**：
   - Base URL: `https://api.openai.com/v1`
   - Model: `gpt-4o`
   - API Key: `sk-...`
2. **Google Gemini**：
   - Base URL: `https://generativelanguage.googleapis.com`
   - Model: `gemini-2.5-flash`
   - API Key: `AIza...`
3. **DeepSeek / 自定义兼容服务**：
   - Provider Name: `DeepSeek`
   - Base URL: `https://api.deepseek.com/v1`
   - Model: `deepseek-chat`
   - API Key: `sk-...`

点击 **「🔌 测试连通性」** 即可就地验证密钥有效性，所有密钥受服务端脱敏保护。

---

## 🦊 GitLab SSH 配置与多仓库拉取指南 (Windows & Linux)

vibecoding one 全面支持 GitLab SSH 协议（公有云 `git@gitlab.com:group/repo.git` 与私有部署实例 `git@gitlab.example.com:group/repo.git`、`ssh://git@host/group/repo.git` 以及 HTTPS）。在执行 Pi Agent 研发与测试流水线时，工作目录仍为宿主机本地目录，需要时通过 GitLab SSH 快速拉取或克隆最新代码。

### 1. 生成 SSH 密钥对

#### A. 在 Windows 环境下 (PowerShell / Git Bash)
打开 PowerShell 终端：
```powershell
# 推荐生成 ED25519 算法密钥（或 RSA 4096 密钥：ssh-keygen -t rsa -b 4096）
ssh-keygen -t ed25519 -C "your_email@example.com"
```
按回车确认保存路径（默认为 `C:\Users\<你的用户名>\.ssh\id_ed25519`）。

#### B. 在 Linux 环境下 (Ubuntu / Debian / CentOS)
打开 Bash 终端：
```bash
ssh-keygen -t ed25519 -C "your_email@example.com"
# 确保私钥文件权限安全
chmod 600 ~/.ssh/id_ed25519
chmod 700 ~/.ssh
```

---

### 2. 将 SSH 公钥添加至 GitLab

1. **复制公钥内容**：
   - **Windows (PowerShell)**：
     ```powershell
     Get-Content ~/.ssh/id_ed25519.pub | Set-Clipboard
     # 或查看内容手动复制：
     Get-Content ~/.ssh/id_ed25519.pub
     ```
   - **Linux**：
     ```bash
     cat ~/.ssh/id_ed25519.pub
     ```
2. 登录 GitLab（如 `https://gitlab.com` 或私有 GitLab 实例）。
3. 点击右上角头像 ➔ **Edit profile (编辑个人资料)** ➔ 左侧菜单 **SSH Keys**。
4. 点击 **Add new key (添加新密钥)**，将公钥内容完整粘贴至 **Key** 文本框中，填写标题后点击 **Add key**。

---

### 3. 测试 SSH 连通性 (ssh -T)

在本地宿主机终端执行连通性测试命令：

```bash
# 针对 GitLab 官方云端：
ssh -T git@gitlab.com

# 针对自建/企业私有 GitLab 实例：
ssh -T git@gitlab.example.com
```

如果输出包含类似 `Welcome to GitLab, @your_username!` 即表示 SSH 密钥认证成功。

> **提示**：如果使用宿主机后台代理 `ssh-agent`，可执行：
> - Linux: `eval $(ssh-agent -s) && ssh-add ~/.ssh/id_ed25519`
> - Windows: 在服务中启动 `OpenSSH Authentication Agent` 并执行 `ssh-add ~/.ssh/id_ed25519`。

---

### 4. 在 vibecoding one 驾驶舱中配置与使用

1. **驾驶舱设置 (⚙️ 驾驶舱设置)**：
   - 展开 **「🦊 GitLab / Git SSH 认证配置」**。
   - **SSH 私钥文件路径 (`ssh_key_path`)**：填入私钥路径（如 `~/.ssh/id_ed25519` 或 `~/.ssh/id_rsa`）。系统将自动注入 `GIT_SSH_COMMAND="ssh -o IdentitiesOnly=yes -i ..."` 进行严格隔离认证。
   - 若留空，系统将优先使用宿主机后台的 `ssh-agent`。
   - 点击 **「🔌 测试 GitLab SSH 握手」** 即可在驾驶舱内直接验证连通性。
   - **安全保证**：服务端绝不读取、记录或返回私钥明文内容。
2. **项目创建与编辑**：
   - 新建或编辑项目时，多 Git 仓库地址可直接粘贴 GitLab SSH 地址（例如 `git@gitlab.com:group/frontend.git` 或 `git@gitlab.example.com:group/backend.git`）。
   - 在项目卡片中点击 **「🔄 同步代码库」** 即可一键拉取最新远程变更。
3. **Pi Agent 本地执行**：
   - Pi Agent 研发/测试任务依然在宿主机本地目录 (`local_dir`) 中高速执行，需要时随时通过 SSH 从 GitLab 拉取代码。

---

## 🧪 自动化测试与质量断言

### 后端测试套件 (Rust)
```bash
cargo test --manifest-path backend/Cargo.toml
```
覆盖项：
- ✅ 多代码库与携带标签四级提示词顺序断言 (`assert idx_input < idx_tag < idx_task < idx_req < idx_proj`)
- ✅ GitLab SSH 格式解析 (`git@gitlab.com:...`, `git@gitlab.example.com:...`, `ssh://...`)
- ✅ `GIT_SSH_COMMAND` 与 `IdentitiesOnly=yes` 安全隔离及 host ssh-agent 回退
- ✅ SQLite 多 Git 仓库关联、初始种子与标签生命周期持久化
- ✅ 标签开放流转、关闭归档至底部记录与重新开启逻辑
- ✅ 服务端 API Key 安全脱敏与更新隔离

### 前端测试套件与类型检查 (Vue 3 / Vitest / vue-tsc)
```bash
cd frontend
npm test       # 运行 Vitest 单元与提示词断言测试
npm run build  # 运行 vue-tsc 严格类型检查与 Vite 生产打包
```

---

## 🔌 API 核心端点

| 方法 | 路径 | 描述 |
|---|---|---|
| `GET` | `/api/health` | 服务健康检查与宿主机执行状态 |
| `GET` | `/api/settings` | 获取系统设置 (API Key 自动脱敏，含 SSH 路径) |
| `POST` | `/api/settings` | 更新系统设置 (安全保留已有密钥与 SSH 配置) |
| `POST` | `/api/settings/test` | 测试服务商连通性 (Gemini / OpenAI / Custom / SSH) |
| `POST` | `/api/settings/test-ssh` | 测试 GitLab SSH 握手连通性与密钥有效性 |
| `GET` | `/api/projects` | 获取所有多 Git 项目列表及仓库详情 |
| `POST` | `/api/projects` | 创建包含多 Git 仓库配置的项目 (支持 GitLab SSH) |
| `GET` | `/api/projects/:id` | 获取指定项目详情 |
| `PUT` | `/api/projects/:id` | 更新项目名称、描述及多 Git 代码库配置 |
| `DELETE` | `/api/projects/:id` | 删除项目及关联代码库 |
| `GET` | `/api/projects/:id/repos` | 获取指定项目的代码库列表 |
| `GET` | `/api/projects/:id/git/status` | 获取项目 Git 仓库状态 |
| `POST` | `/api/projects/:id/git/sync` | 通过 SSH/HTTPS 同步项目下所有代码库 |
| `POST` | `/api/projects/:id/git/fetch` | 通过 SSH/HTTPS 获取项目下所有代码库最新远端分支 |
| `POST` | `/api/projects/:id/git/pull` | 通过 SSH/HTTPS 拉取项目下所有代码库最新代码 |
| `POST` | `/api/projects/:id/repos/:repo_id/git/sync` | 同步指定代码库 (未克隆则自动克隆，否则拉取) |
| `GET` | `/api/requirements` | 获取需求看板列表 (支持按项目过滤) |
| `GET` | `/api/tasks` | 获取任务列表 (支持按项目/需求/代码库过滤) |
| `POST` | `/api/tasks/:id/compose-prompt` | 按照 4 级顺序装配提示词（含多Git上下文） |
| `POST` | `/api/tasks/:id/run` | 启动宿主机 Pi Agent 执行开发或测试任务 (自动注入 SSH 环境) |
| `POST` | `/api/tasks/:id/abort` | 终止正在执行的 Pi Agent 任务 |
| `GET` | `/api/tags` | 查询标签列表 (支持按需求/任务/状态过滤) |
| `POST` | `/api/tags` | 为需求、任务或测试创建新标签 |
| `PUT` | `/api/tags/:id/close` | 关闭标签 (归档至页面底部记录) |
| `PUT` | `/api/tags/:id/reopen` | 重新开启已关闭的标签 |
| `POST` | `/api/tags/:id/rerun` | 一键携带该标签启动开发或测试重跑 |
| GET | /api/tasks/:id/develop-logs | 列出该任务的 AI 开发记录 |
| GET | /api/tasks/:id/latest-untested-develop-log | 取该任务最新一条未测试的开发记录 |
| GET | /api/tasks/:id/test-reports | 列出该任务的测试报告（含整改点） |
| GET | /api/develop-logs/:id | 获取单条开发记录 |
| GET | /api/test-reports/:id | 获取单条测试报告 |
| `GET` | `/api/executions/:id/events` | SSE 实时事件流 (工具调用、思考、日志) |

---

## 📄 开源许可证
本项目采用 [MIT License](LICENSE) 开源许可。
