# vibecoding one - Agile AI Engineering Cockpit

[![Rust](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Vue3](https://img.shields.io/badge/Vue-3.5-brightgreen.svg)](https://vuejs.org/)
[![Vite](https://img.shields.io/badge/Vite-6.0-blueviolet.svg)](https://vitejs.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.7-blue.svg)](https://www.typescriptlang.org/)
[![SQLite](https://img.shields.io/badge/SQLite-3-lightgrey.svg)](https://www.sqlite.org/)
[![Pi Agent](https://img.shields.io/badge/Pi%20Agent-RPC%20v0.74+-emerald.svg)](https://pi.dev)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**vibecoding one** is an AI-native agile software development cockpit Powered by **Vue 3 + Vite + TypeScript** on the frontend and **Rust (Axum) + SQLite** on the backend, it deeply integrates the official **Pi Coding Agent (`pi.dev` / `@earendil-works/pi-coding-agent`)** RPC protocol running directly on your deployment host.

**[English Documentation (README.md)](README.md)** | **[中文说明文档 (README.zh.md)](README.zh.md)**

---

## 🎨 Screenshots & System Architecture

### 1. Cockpit Home Overview (研发驾驶舱主页全貌)
![Cockpit Home](docs/screenshots/01-cockpit-home.png)

### 2. Engineering Info Tree & Multi-Git Repos (工程信息树 / 点项目看需求列表)
![Project View](docs/screenshots/02-project-view.png)

### 3. Requirement Specifications & AI Decomposition (需求规格看板 / 点需求看任务)
![Requirement View](docs/screenshots/03-requirement-view.png)

### 4. Agile Task Tree & Two-Button Driver (敏捷任务树 / 开发与测试)
![Task Tree](docs/screenshots/04-task-tree.png)

### 5. Prompt Editor & 4-Stage Inheritance Pipeline (提示词编辑器 / 四级提示词装配)
![Prompt Editor](docs/screenshots/05-prompt-editor.png)

### 6. Test Tags System & Rectification Tagging (测试标签 / 整改点一键打标)
![Test Tags](docs/screenshots/06-test-tags.png)

### 7. Cockpit Settings & Server-Side Key Masking (设置 / 密钥脱敏与GitLab SSH)
![Settings](docs/screenshots/07-settings.png)

### 8. Historical Audit & Bottom Archive Retention (底部归档记录)
![Archive Tags](docs/screenshots/08-archive-tags.png)

---

## 🌟 Core Features & Architecture

### 1. Multi-Git Architecture per Project
- **Replaces Single `git_url`**: Each project supports multiple Git repositories (e.g. `frontend`, `backend`, `docs`, etc.).
- **Rich Repository Metadata**: Each repo has its own label, remote `git_url`, active `branch`, and host machine `local_dir`.
- **Targeted Task Execution**: Develop and test tasks can be dispatched to specific target repositories. Pi Coding Agent operates directly in the corresponding local directory.

### 2. Pi RPC on Current Deployment Host (Not Cloud)
- **Local Host Execution**: The Pi Coding Agent RPC process (`pi --mode rpc`) **runs directly on the deployment machine (the app host)** where vibecoding-one backend is running, not in an external cloud sandbox.
- **Built-in Toolchain Scheduling**: Automatically manages standard tools via JSONL streaming:
  - `read`: Read source files and context in local repo directories;
  - `write`: Create and overwrite source code files locally;
  - `edit`: Apply precise code modifications using pattern matching without custom diff scripts;
  - `bash`: Run compilation and automated test suites directly in the host directories.
- **Real-Time Streaming**: Server-Sent Events (SSE) stream agent thinking processes, tool call arguments, and command outputs directly to the UI.

### 3. Tags System on Requirement, Task, and Test
- **Anyone Can Tag**: Developers, testers, and reviewers can create tags on any requirement, task, or test (e.g. `#regression`, `#bug:auth`, `#v1.1-release`).
- **Open Tags Rerun**: Open tags are displayed on active cards. Clicking **"🚀 Rerun with Tag"** immediately launches Pi Agent with the tag carried into top-level prompt context.
- **Closed Tags Bottom Records**: Once closed, tags are moved out of the active header and archived **strictly as bottom audit records on that requirement/task page**, keeping the workspace clean while preserving full traceability.

### 4. Strict 4-Stage Prompt Pipeline
Prompts assembled for Pi Coding Agent strictly enforce the 4-stage hierarchy:
1. **User Input (`input`)**: User instructions and carrying tags (`【携带标签重跑】Tag: ...`) at the top level.
2. **Task Details & Prompts (`task`)**: Task type (🌿 `develop` / 🧪 `test`), target repository, title, and description.
3. **Requirement Specifications (`requirement`)**: Business specifications, acceptance criteria, and requirement prompts.
4. **Project Context (`project`)**: Multi-Git repository directory mappings and global engineering standards.

Order assertion:
$$\text{Index}(\text{input}) < \text{Index}(\text{task}) < \text{Index}(\text{requirement}) < \text{Index}(\text{project})$$

### 5. Minimal Two-Button Task Driver
Task cards focus strictly on two primary actions:
- **🌿 Develop (开 发)**: Instructs Pi Agent to write, implement, and refactor code.
- **🧪 Test (测 试)**: Instructs Pi Agent to execute automated test suites and verify quality standards.

### 6. Server-Side Key Masking
- Supports **Google Gemini**, **OpenAI**, and **OpenAI-compatible protocols (DeepSeek, Ollama, vLLM, etc.)**.
- API keys are securely persisted on the server and masked on retrieval (e.g. `sk-proj-****abcd`).
- Updating settings with masked values safely retains existing real keys.

---

## 💻 Installation & Quick Start

> **Step 1 (separate host install): Pi Coding Agent**
>
> Starting this project does **not** install Pi. Backend cargo run and frontend dependency install will not install it either.
> Develop / Test buttons need pi on the host PATH (the backend spawns pi --mode rpc).
> On the VPS / Linux / macOS / Windows host, globally install @earendil-works/pi-coding-agent, then run pi --help.
> Exact commands are in step 1 of each OS section below.
>
> If a task fails with the missing Pi CLI process error, pi is missing from the host PATH.

### Host must install (not auto-installed)

| Dependency | Version | Notes |
|---|---|---|
| **Pi Coding Agent** | global pi | **Separate install**; project start does not install it |
| Node.js | 20 or 22+ | Frontend + global pi |
| Rust | 1.85+ | Backend |
| Git | 2.30+ | This repo and target repos |
| OpenSSH | ssh | GitLab SSH |
| Windows extra | Visual Studio C++ Build Tools | Required to compile Rust |

### Auto-installed by the program

| When | What |
|---|---|---|
| Frontend dependency install in frontend/ | Vue / Vite packages into frontend/node_modules |
| cargo run in backend/ | Rust crates; SQLite is bundled |
| First backend start | Creates devforge.db (relative to backend/ cwd) |

Do not use the repo-root concurrent start script. Use two terminals (backend + frontend).


### System Requirements
- **Rust**: 1.85.0+ (`rustc`, `cargo`)
- **Node.js**: v20.x or v22.x+ (`node`, `npm`)
- **Pi Coding Agent**: `@earendil-works/pi-coding-agent` (global install)
- **Git**: 2.30+ (`git`)

---

### A. Running on Windows (PowerShell / CMD)

#### 1. Install Prerequisites
1. Download and install [Rust for Windows (rustup-init.exe)](https://www.rust-lang.org/tools/install).
2. Download and install [Node.js LTS (v20+ or v22+)](https://nodejs.org/).
3. Install Pi Coding Agent globally:
```powershell
npm install -g @earendil-works/pi-coding-agent
```

#### 2. Clone & Install Dependencies
```powershell
git clone https://github.com/snpyeso/vibecoding-one.git
cd vibecoding-one

# Install frontend dependencies
cd frontend
npm install
cd ..
```

#### 3. Start Backend (Rust Axum)
Open a PowerShell terminal:
```powershell
cd backend
cargo run
```
The backend initializes the SQLite database `devforge.db` and runs on `http://127.0.0.1:3000`.

#### 4. Start Frontend (Vue 3 Vite)
Open a second PowerShell terminal:
```powershell
cd frontend
npm run dev
```
Access the application at `http://localhost:5173`.

---

### B. Running on Linux (Ubuntu / Debian / CentOS)

#### 1. Install Prerequisites
```bash
# Update package list & install build tools
sudo apt update && sudo apt install -y curl build-essential git

# Install Rust toolchain
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source "$HOME/.cargo/env"

# Install Node.js (v20 LTS)
curl -fsSL https://deb.nodesource.com/setup_20.x | sudo -E bash -
sudo apt install -y nodejs

# Install Pi Coding Agent globally
npm install -g @earendil-works/pi-coding-agent
```

#### 2. Clone & Install Dependencies
```bash
git clone https://github.com/snpyeso/vibecoding-one.git
cd vibecoding-one

cd frontend
npm install
cd ..
```

#### 3. Start Backend
```bash
cd backend
cargo run
```
The backend runs on `http://127.0.0.1:3000`.

#### 4. Start Frontend
```bash
cd frontend
npm run dev -- --host
```
Open `http://localhost:5173` in your browser.

---

---

### C. Running on macOS

1. Install Node / Git: brew install node git
2. First globally install @earendil-works/pi-coding-agent (same command as Windows / Linux step 1), then pi --help
3. Install Rust with rustup, then source cargo env
4. Clone, install frontend deps in frontend/, then cargo run in backend/
5. Second terminal: start the frontend dev server
6. Open http://127.0.0.1:5173

---

### D. VPS (same as Linux)

Treat the VPS as a Linux host: install Pi on that VPS, and keep target git repos on its disk.

1. Follow B. Linux for Pi, Rust, Node, Git, OpenSSH.
2. Backend: cargo run in backend/ (port 3000, override with PORT).
3. Frontend: start the dev server with --host in frontend/ so 5173 is reachable.
4. Open firewall / security group for 5173 (and 3000 if exposed). nginx in front is optional.


## 🌐 Ports & Network Configuration

| Service | Port | Protocol / Route | Purpose |
|---|---|---|---|
| **Backend (Rust)** | `3000` | HTTP / SSE (`/api/*`) | REST API & Pi Agent live execution stream |
| **Frontend (Vite)** | `5173` | HTTP | Vue 3 Cockpit UI (proxies `/api` to `3000`) |

---

## 🔑 AI Provider & API Key Configuration

Access **"⚙️ Cockpit Settings"** in the top right corner to configure models:

1. **OpenAI**:
   - Base URL: `https://api.openai.com/v1`
   - Model: `gpt-4o`
   - API Key: `sk-...`
2. **Google Gemini**:
   - Base URL: `https://generativelanguage.googleapis.com`
   - Model: `gemini-2.5-flash`
   - API Key: `AIza...`
3. **DeepSeek / Custom**:
   - Provider Name: `DeepSeek`
   - Base URL: `https://api.deepseek.com/v1`
   - Model: `deepseek-chat`
   - API Key: `sk-...`

Click **"🔌 Test Connection"** to verify connectivity with server-side key masking protection.

---

## 🦊 GitLab SSH Support & Multi-Repository Sync (Windows & Linux)

vibecoding one fully supports GitLab SSH repository URLs (`git@gitlab.com:group/repo.git`, `git@gitlab.example.com:group/repo.git`, `ssh://git@host/group/repo.git`, and HTTPS).

- **SSH Private Key Configuration**: In Cockpit Settings (`⚙️ 驾驶舱设置`), configure your SSH key path (e.g. `~/.ssh/id_ed25519` or `C:\Users\username\.ssh\id_ed25519`). If left blank, it automatically prefers host `ssh-agent`.
- **IdentitiesOnly Isolation**: Uses `GIT_SSH_COMMAND` with `-o IdentitiesOnly=yes` when a private key path is set. Private keys are never logged or returned by APIs.
- **Local Host Execution**: Pi Agent runs in the local repository directories on the host machine, and fetches/clones over GitLab SSH when needed.

---

## 🧪 Testing & Verification

### Backend Test Suite (Rust)
```bash
cargo test --manifest-path backend/Cargo.toml
```
Verifies:
- ✅ Strict 4-stage prompt order (`assert idx_input < idx_tag < idx_task < idx_req < idx_proj`)
- ✅ GitLab SSH URL parsing (`git@gitlab.com:...`, `git@gitlab.example.com:...`, `ssh://...`)
- ✅ `GIT_SSH_COMMAND` generation with `IdentitiesOnly=yes` and ssh-agent fallback
- ✅ SQLite multi-git repo persistence and seed dataset
- ✅ Tags lifecycle (creation, open rerun, closed bottom records, reopening)
- ✅ Server-side API key masking and safe resolution

### Frontend Test Suite & Build (Vue 3 / Vitest / vue-tsc)
```bash
cd frontend
npm test       # Runs Vitest prompt order & integration tests
npm run build  # Runs vue-tsc type checking & production Vite build
```

---

## 🔌 API Endpoints Reference

| Method | Path | Description |
|---|---|---|
| `GET` | `/api/health` | Service health check and host execution status |
| `GET` | `/api/settings` | Get system settings (API keys masked, SSH path) |
| `POST` | `/api/settings` | Update settings (safely retains existing keys) |
| `POST` | `/api/settings/test` | Test provider connectivity |
| `POST` | `/api/settings/test-ssh` | Test GitLab SSH handshake & key validity |
| `GET` | `/api/projects` | List all projects with Multi-Git repositories |
| `POST` | `/api/projects` | Create a project with multi-git repo configuration (GitLab SSH supported) |
| `GET` | `/api/projects/:id` | Get project details |
| `PUT` | `/api/projects/:id` | Update project name, description, and repository URLs |
| `DELETE` | `/api/projects/:id` | Delete project and associated repositories |
| `GET` | `/api/projects/:id/repos` | List repositories for a project |
| `GET` | `/api/projects/:id/git/status` | Get Git status for project |
| `POST` | `/api/projects/:id/git/sync` | Sync all project repositories over SSH/HTTPS |
| `POST` | `/api/projects/:id/git/fetch` | Fetch latest changes for project repositories |
| `POST` | `/api/projects/:id/git/pull` | Pull latest code for project repositories |
| `POST` | `/api/projects/:id/repos/:repo_id/git/sync` | Sync specific repository over SSH/HTTPS |
| `GET` | `/api/requirements` | List requirements (supports filtering) |
| `GET` | `/api/tasks` | List tasks (supports filtering) |
| `POST` | `/api/tasks/:id/compose-prompt` | Compose 4-stage prompt with multi-git context |
| `POST` | `/api/tasks/:id/run` | Launch host Pi Agent in task target repo directory (SSH env enabled) |
| `POST` | `/api/tasks/:id/abort` | Abort active task execution |
| `GET` | `/api/tags` | List tags (supports target_type, target_id, status) |
| `POST` | `/api/tags` | Create a tag on requirement, task, or test |
| `PUT` | `/api/tags/:id/close` | Close tag (archives to bottom record) |
| `PUT` | `/api/tags/:id/reopen` | Reopen a closed tag |
| `POST` | `/api/tags/:id/rerun` | Rerun task/requirement carrying the tag |
| GET | /api/tasks/:id/develop-logs | List AI develop logs for a task |
| GET | /api/tasks/:id/latest-untested-develop-log | Latest untested develop log for a task |
| GET | /api/tasks/:id/test-reports | Test reports (with rectification items) |
| GET | /api/develop-logs/:id | Get one develop log |
| GET | /api/test-reports/:id | Get one test report |
| `GET` | `/api/executions/:id/events` | SSE live stream (tool calls, thinking, logs) |

---

## 📄 License
This project is licensed under the [MIT License](LICENSE).
