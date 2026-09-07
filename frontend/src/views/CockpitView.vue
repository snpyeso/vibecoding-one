<template>
  <div class="min-h-screen flex flex-col paper-grain text-ink-900 selection:bg-wash-sage-bg selection:text-wash-sage-text">
    <!-- Top Cockpit Header / Status Bar (Quieter & Airy) -->
    <header class="border-b-2 border-ink-800 bg-paper-100/90 backdrop-blur-sm px-4 sm:px-6 py-2.5 flex items-center justify-between shadow-sm sticky top-0 z-30">
      <div class="flex items-center space-x-3">
        <!-- Logo Stamp -->
        <div class="w-9 h-9 rounded-xl wash-indigo ink-card-sm flex items-center justify-center text-lg font-serif font-bold text-ink-900">
          🎨
        </div>
        <div>
          <h1 class="text-base font-bold font-serif tracking-tight text-ink-900">
            vibecoding one
          </h1>
          <p class="text-[11px] text-ink-500 font-serif">
            多代码库协同 • 提示词四级继承 • 标签全生命周期管理
          </p>
        </div>
      </div>

      <!-- Cockpit Status & Controls -->
      <div class="flex items-center space-x-3">
        <!-- Git Status Indicator if Project Selected -->
        <div
          v-if="selectedProject"
          class="hidden md:flex items-center space-x-1.5 px-2.5 py-1 rounded-lg bg-paper-50 ink-card-sm text-xs font-mono text-ink-700"
        >
          <span class="text-wash-sage-text">🌱</span>
          <span class="font-bold">{{ (selectedProject.repos || []).length }} 仓库</span>
          <span class="text-ink-400">|</span>
          <span class="text-ink-700 truncate max-w-[140px] font-serif font-bold">{{ selectedProject.name }}</span>
        </div>

        <!-- Cockpit Settings Button -->
        <button
          @click="openSettings = true"
          class="px-3 py-1.5 rounded-xl ink-btn-sm wash-ochre-btn text-xs flex items-center space-x-1.5 font-bold text-ink-900"
          title="驾驶舱设置与 API 密钥"
        >
          <span>⚙️</span>
          <span>驾驶舱设置</span>
        </button>
      </div>
    </header>

    <!-- Main Workspace Two-Pane Cockpit -->
    <div class="flex-1 flex flex-col md:flex-row overflow-hidden max-w-[1600px] w-full mx-auto p-3 sm:p-4 gap-4">
      <!-- Left Pane: Project Tree (Header: 工程信息, ALL collapsed on enter) -->
      <aside class="w-full md:w-80 lg:w-96 flex flex-col bg-paper-50 ink-card p-4 h-[calc(100vh-5.5rem)] overflow-hidden">
          <!-- Tree Header -->
          <div class="flex items-center justify-between pb-3 border-b-2 border-ink-800 mb-3">
            <div class="flex items-center space-x-2">
              <span class="text-base">🌲</span>
              <h2 class="text-sm font-bold font-serif text-ink-900">工程信息</h2>
              <span class="text-xs text-ink-500 font-mono">({{ projects.length }})</span>
            </div>
            <button
              @click="openCreateNewProjectModal"
              class="px-2.5 py-1 text-xs ink-btn-sm wash-indigo-btn font-bold flex items-center space-x-1"
              title="新建多代码库项目"
            >
              <span>+</span>
              <span>新建项目</span>
            </button>
          </div>

          <!-- Project Tree List (Scrollable) -->
          <div class="flex-1 overflow-y-auto space-y-2.5 pr-1">
            <div v-if="loadingProjects" class="text-center py-8 text-xs text-ink-400 font-serif">
              ⏳ 正在读取项目树...
            </div>

            <div v-else-if="projects.length === 0" class="text-center py-10 text-xs text-ink-500 bg-paper-100 rounded-xl p-4 ink-card-sm">
              <p class="font-serif mb-2">暂无工程项目</p>
              <button
                @click="openCreateNewProjectModal"
                class="px-3 py-1 text-xs ink-btn-sm wash-indigo-btn font-serif"
              >
                + 创建第一个项目
              </button>
            </div>

          <!-- Project Nodes -->
          <div
            v-for="project in projects"
            :key="project.id"
            :class="[
              'rounded-xl ink-card-sm bg-paper-100/90 overflow-hidden transition-all duration-150',
              selectedProject?.id === project.id && !selectedRequirement ? 'border-2 border-ink-900 wash-indigo' : ''
            ]"
          >
            <!-- Project Row: Click selects project, expand arrow toggles expand -->
            <div
              @click="selectProject(project)"
              class="p-2.5 flex items-center justify-between cursor-pointer hover:bg-paper-200/80 transition-colors select-none"
            >
              <div class="flex items-center space-x-2 min-w-0">
                <!-- Expand / Collapse Arrow -->
                <button
                  type="button"
                  @click.stop="toggleProject(project.id)"
                  class="text-xs font-mono w-4 text-center font-bold text-ink-600 hover:text-ink-900"
                  title="展开/折叠需求树"
                >
                  {{ isProjectExpanded(project.id) ? '▼' : '▶' }}
                </button>
                <span class="text-sm">📁</span>
                <div class="min-w-0">
                  <div class="text-xs font-bold text-ink-900 truncate font-serif">
                    {{ project.name }}
                  </div>
                  <!-- Multi-Git Repos Labels preview -->
                  <div class="text-[10px] text-ink-500 font-mono truncate flex items-center space-x-1">
                    <span v-for="r in (project.repos || []).slice(0, 2)" :key="r.id" class="px-1 py-0.2 rounded bg-paper-200 text-ink-700">
                      {{ r.label }}
                    </span>
                    <span v-if="(project.repos || []).length > 2" class="text-ink-400">+{{ (project.repos || []).length - 2 }}</span>
                    <span>• {{ (projectRequirementsMap[project.id] || []).length }} 需求</span>
                  </div>
                </div>
              </div>

              <!-- Project Quick Action: Add Requirement -->
              <button
                @click.stop="openAddRequirementFor(project)"
                class="p-1 px-1.5 rounded-md ink-btn-sm wash-indigo-btn text-[11px] font-bold flex-shrink-0"
                title="添加新需求"
              >
                +需求
              </button>
            </div>

            <!-- Expanded Requirements List -->
            <div
              v-if="isProjectExpanded(project.id)"
              class="border-t border-ink-300 bg-paper-50 p-2 space-y-2"
            >
              <div
                v-if="!(projectRequirementsMap[project.id]) || projectRequirementsMap[project.id].length === 0"
                class="py-2.5 px-2 text-center text-[11px] text-ink-400 italic font-serif"
              >
                暂无需求，点击上方「+需求」添加
              </div>

              <!-- Requirement Nodes (with nested task tree) -->
              <div
                v-for="req in projectRequirementsMap[project.id] || []"
                :key="req.id"
                class="rounded-lg bg-paper-100 overflow-hidden ink-card-sm transition-all"
              >
                <!-- Requirement Row -->
                <div
                  @click="selectRequirement(req, project)"
                  :class="[
                    'p-2 text-left cursor-pointer transition-all flex items-center justify-between space-x-1.5 select-none hover:bg-paper-200',
                    selectedRequirement?.id === req.id
                      ? 'wash-indigo border-b border-wash-indigo-border font-bold'
                      : ''
                  ]"
                >
                  <div class="flex items-center space-x-1.5 min-w-0">
                    <!-- Task Tree Expand/Collapse Arrow (collapsed by default) -->
                    <button
                      type="button"
                      @click.stop="toggleRequirementTasks(req.id)"
                      class="text-[10px] font-mono w-3.5 text-center font-bold text-ink-500 hover:text-ink-900"
                      title="展开/收起关联任务树"
                    >
                      {{ isRequirementExpanded(req.id) ? '▼' : '▶' }}
                    </button>
                    <span
                      :class="[
                        'w-2 h-2 rounded-full flex-shrink-0',
                        req.status === 'completed' ? 'bg-wash-sage-border' : (req.status === 'in_progress' ? 'bg-wash-indigo-border animate-pulse' : 'bg-wash-ochre-border')
                      ]"
                    ></span>
                    <div class="text-xs truncate font-serif text-ink-900">
                      {{ req.title }}
                    </div>
                  </div>

                  <div class="flex items-center space-x-1 flex-shrink-0">
                    <span
                      :class="[
                        'text-[9px] px-1 py-0.2 rounded font-mono font-bold',
                        req.priority === 'high' ? 'wash-terracotta text-wash-terracotta-text' : (req.priority === 'medium' ? 'wash-ochre text-wash-ochre-text' : 'wash-sage text-wash-sage-text')
                      ]"
                    >
                      {{ req.priority === 'high' ? '高' : (req.priority === 'medium' ? '中' : '低') }}
                    </span>
                    <button
                      @click.stop="openAddTaskFor(project, req)"
                      class="px-1 py-0.2 rounded ink-btn-sm wash-sage-btn text-[10px] font-bold"
                      title="为当前需求新建任务"
                    >
                      +任务
                    </button>
                  </div>
                </div>

                <!-- LEFT TREE: Nested Task Tree under Requirement (collapsed by default) -->
                <div
                  v-if="isRequirementExpanded(req.id)"
                  class="bg-paper-50/95 border-t border-ink-200 py-1 px-2 space-y-1.5 pl-5 relative"
                >
                  <!-- Vertical Tree Guide Line -->
                  <div class="absolute left-3 top-0 bottom-2 w-px bg-ink-300"></div>

                  <div
                    v-if="!(requirementTasksMap[req.id]) || requirementTasksMap[req.id].length === 0"
                    class="text-[10px] text-ink-400 italic py-1 font-serif"
                  >
                    暂无任务，点击「+任务」创建
                  </div>

                  <!-- Task Nodes in Tree -->
                  <div
                    v-for="task in requirementTasksMap[req.id] || []"
                    :key="task.id"
                    @click="focusTaskFromTree(task, req, project)"
                    :class="[
                      'p-1.5 rounded-lg ink-btn-sm text-[11px] flex items-center justify-between gap-1 transition-all cursor-pointer select-none',
                      focusedTaskId === task.id ? 'wash-sage border-2 border-wash-sage-border' : 'bg-paper-100 hover:bg-paper-200 text-ink-800'
                    ]"
                  >
                    <div class="flex items-center space-x-1.5 min-w-0 flex-1">
                      <span class="text-xs flex-shrink-0">{{ task.task_type === 'test' ? '🧪' : '🌿' }}</span>
                      <span class="truncate font-serif text-[11px] text-ink-900" :title="task.title">
                        {{ task.title }}
                      </span>
                    </div>

                    <!-- Task Tree Quick Action: Execute Buttons (开发 / 测试) -->
                    <div class="flex items-center space-x-1 flex-shrink-0">
                      <button
                        @click.stop="runDevelopAction(task, project)"
                        :disabled="runningTaskId === task.id"
                        class="px-1.5 py-0.5 rounded ink-btn-sm wash-sage-btn text-[9px] font-bold"
                        title="立即执行开发"
                      >
                        {{ runningTaskId === task.id && activeActionType === 'develop' ? '...' : '开发' }}
                      </button>
                      <button
                        @click.stop="runTestAction(task, project)"
                        :disabled="runningTaskId === task.id"
                        class="px-1.5 py-0.5 rounded ink-btn-sm wash-terracotta-btn text-[9px] font-bold"
                        title="立即执行测试"
                      >
                        {{ runningTaskId === task.id && activeActionType === 'test' ? '...' : '测试' }}
                      </button>
                    </div>
                  </div>
                </div>
              </div>

              <div class="pt-1 flex justify-center">
                <button
                  @click="openAddRequirementFor(project)"
                  class="w-full py-1 text-[11px] ink-btn-sm bg-paper-100 text-ink-600 hover:text-ink-900 font-serif"
                >
                  + 添加新需求
                </button>
              </div>
            </div>
          </div>
        </div>

        <!-- Tree Footer / Context Info -->
        <div class="pt-3 border-t border-ink-300 mt-2 text-[11px] text-ink-500 font-mono flex items-center justify-between">
          <span>树目录默认折叠</span>
          <span class="text-wash-sage-text font-bold">● 驾驶舱就绪</span>
        </div>
      </aside>

      <!-- Right Pane: Multi-Mode Workspace Cockpit -->
      <main class="flex-1 flex flex-col bg-paper-50 ink-card p-5 lg:p-6 h-[calc(100vh-5.5rem)] overflow-y-auto">
        <!-- 1. EMPTY STATE: When neither project nor requirement is active -->
        <div
          v-if="!selectedProject && !selectedRequirement"
          class="flex-1 flex flex-col items-center justify-center text-center p-8 space-y-4"
        >
          <div class="w-20 h-20 rounded-3xl wash-ochre ink-card flex items-center justify-center text-4xl shadow-md">
            📜
          </div>
          <div class="max-w-md space-y-2">
            <h3 class="text-lg font-bold font-serif text-ink-900">
              欢迎使用 vibecoding one
            </h3>
            <p class="text-xs text-ink-600 font-serif leading-relaxed">
              请在左侧「工程信息」树中选择工程或需求进入工作台。
              系统支持多 Git 协同、需求/任务/测试标签体系、开放标签重跑与历史记录底部归档。
            </p>
          </div>
          <div class="pt-2">
            <button
              v-if="projects.length > 0"
              @click="selectProject(projects[0])"
              class="px-4 py-2 text-xs ink-btn wash-indigo-btn font-bold font-serif"
            >
              👉 打开首个工程项目
            </button>
            <button
              v-else
              @click="openCreateProject = true"
              class="px-4 py-2 text-xs ink-btn wash-indigo-btn font-bold font-serif"
            >
              + 新建工程项目
            </button>
          </div>
        </div>

        <!-- 2. PROJECT SELECTED VIEW: When Project is clicked (Do NOT jump into a requirement) -->
        <div v-else-if="selectedProject && !selectedRequirement" class="space-y-6">
          <!-- Project Info Card -->
          <div class="p-5 rounded-2xl bg-paper-100 ink-card space-y-4">
            <div class="flex flex-wrap items-start justify-between gap-3 border-b-2 border-ink-800 pb-3">
              <div>
                <div class="flex items-center space-x-2 mb-1">
                  <span class="text-xs px-2 py-0.5 rounded wash-indigo ink-card-sm font-mono font-bold">工程项目</span>
                  <span class="text-xs text-ink-500 font-mono">{{ (selectedProject.repos || []).length }} 个代码库</span>
                </div>
                <h2 class="text-xl font-bold font-serif text-ink-900">
                  {{ selectedProject.name }}
                </h2>
                <p v-if="selectedProject.description" class="text-xs text-ink-600 mt-1 leading-relaxed font-sans">
                  {{ selectedProject.description }}
                </p>
              </div>

              <div class="flex items-center space-x-2">
                <button
                  @click="openEditProject(selectedProject)"
                  class="px-3 py-1.5 text-xs ink-btn-sm wash-ochre-btn font-bold flex items-center space-x-1"
                  title="编辑项目名称与多代码库配置"
                >
                  <span>✏️</span>
                  <span>编辑配置</span>
                </button>
                <button
                  @click="onSyncProjectGit(selectedProject.id)"
                  :disabled="syncingProjectId === selectedProject.id"
                  class="px-3 py-1.5 text-xs ink-btn-sm wash-sage-btn font-bold flex items-center space-x-1"
                  title="通过 GitLab SSH / HTTPS 同步所有代码库"
                >
                  <span>🔄</span>
                  <span>{{ syncingProjectId === selectedProject.id ? '同步中...' : '同步代码库' }}</span>
                </button>
                <button
                  @click="openAddRequirementFor(selectedProject)"
                  class="px-3.5 py-1.5 text-xs ink-btn wash-indigo-btn font-bold flex items-center space-x-1"
                >
                  <span>+</span>
                  <span>新建需求</span>
                </button>
              </div>
            </div>

            <!-- Multi-Git Repos Grid -->
            <div class="space-y-2">
              <div class="flex items-center justify-between text-xs font-bold font-serif text-ink-800">
                <div class="flex items-center space-x-2">
                  <span>🗂️</span>
                  <span>多代码库协同配置 ({{ (selectedProject.repos || []).length }})</span>
                </div>
                <span class="text-[11px] font-mono text-ink-500 font-normal">
                  支持 GitLab SSH 与 HTTPS 远程协议
                </span>
              </div>
              <div class="grid grid-cols-1 md:grid-cols-2 gap-2 font-mono text-xs">
                <div
                  v-for="repo in selectedProject.repos || []"
                  :key="repo.id"
                  class="p-3 rounded-xl bg-paper-50 ink-card-sm space-y-1.5 border border-ink-300"
                >
                  <div class="flex items-center justify-between">
                    <div class="flex items-center space-x-1.5">
                      <span class="font-bold text-ink-900 text-xs">[{{ repo.label }}]</span>
                      <span v-if="repo.is_default" class="px-1.5 py-0.2 rounded bg-paper-300 text-[10px] font-sans font-bold">默认仓库</span>
                      <span
                        v-if="isSshUrl(repo.git_url)"
                        class="px-1.5 py-0.2 rounded wash-ochre text-[10px] font-mono font-bold"
                        title="GitLab SSH 认证"
                      >
                        🦊 GitLab SSH
                      </span>
                      <span
                        v-else
                        class="px-1.5 py-0.2 rounded wash-sage text-[10px] font-mono"
                        title="HTTPS 协议"
                      >
                        🌐 HTTPS
                      </span>
                    </div>

                    <button
                      type="button"
                      @click="onSyncRepoGit(selectedProject.id, repo.id)"
                      :disabled="syncingRepoId === repo.id"
                      class="px-2 py-0.5 text-[10px] ink-btn-sm wash-sage-btn font-mono"
                      title="拉取/同步此仓库最新代码"
                    >
                      {{ syncingRepoId === repo.id ? '同步中...' : '🔄 同步' }}
                    </button>
                  </div>

                  <div class="text-[11px] text-ink-600 truncate" :title="repo.local_dir">
                    目录: {{ repo.local_dir }}
                  </div>
                  <div class="text-[11px] text-ink-700 font-mono truncate select-all bg-paper-100 p-1 rounded" :title="repo.git_url">
                    远程: {{ repo.git_url }} ({{ repo.branch }})
                  </div>
                </div>
              </div>
            </div>

            <!-- Prompts-as-button: Project Prompts (Collapsed by default) -->
            <div class="pt-2 border-t border-ink-300">
              <div class="flex items-center justify-between">
                <button
                  @click="showProjectPrompts = !showProjectPrompts"
                  :class="[
                    'px-3 py-1.5 rounded-xl ink-btn-sm text-xs font-serif font-bold flex items-center space-x-1.5 transition-colors',
                    showProjectPrompts ? 'wash-lavender text-ink-900 border-2 border-wash-lavender-border font-bold' : 'bg-paper-200 text-ink-700 hover:text-ink-900'
                  ]"
                  title="展开/收起项目通用提示词"
                >
                  <span>🏛️</span>
                  <span>项目提示词 ({{ projectPrompts.length }})</span>
                  <span class="text-[10px]">{{ showProjectPrompts ? '▲ 收起' : '▼ 展开' }}</span>
                </button>

                <span class="text-[10px] text-ink-400 font-mono">
                  * 提示词已折叠为按钮，点击展开管理
                </span>
              </div>

              <!-- Project Prompts Sub-panel -->
              <div
                v-if="showProjectPrompts"
                class="mt-3 p-4 rounded-xl bg-paper-50 ink-card-sm space-y-3 border border-wash-lavender-border"
              >
                <div class="flex items-center justify-between border-b border-ink-300 pb-2">
                  <div class="flex items-center space-x-2">
                    <span class="text-sm">🏛️</span>
                    <h4 class="text-xs font-bold font-serif text-ink-900">
                      项目级通用提示词 (第 4 级)
                    </h4>
                  </div>
                  <button
                    @click="openAddPrompt('project', selectedProject.id)"
                    class="px-2.5 py-0.5 text-xs ink-btn-sm wash-lavender font-bold flex items-center space-x-1"
                  >
                    <span>+</span>
                    <span>添加项目提示词</span>
                  </button>
                </div>

                <div class="space-y-2">
                  <div
                    v-if="projectPrompts.length === 0"
                    class="text-center py-3 text-xs text-ink-400 italic font-serif"
                  >
                    暂无项目级通用提示词
                  </div>

                  <div
                    v-for="(pp, pIdx) in projectPrompts"
                    :key="pp.id"
                    class="p-2.5 rounded-lg bg-paper-100 ink-card-sm flex items-start justify-between gap-2 text-xs"
                  >
                    <div class="flex items-start space-x-2 flex-1 min-w-0">
                      <span class="px-1.5 py-0.2 rounded wash-lavender font-mono font-bold text-[10px] flex-shrink-0 mt-0.5">
                        #{{ pIdx + 1 }}
                      </span>
                      <div class="text-ink-800 leading-relaxed font-sans whitespace-pre-wrap flex-1">
                        {{ pp.content }}
                      </div>
                    </div>

                    <div class="flex items-center space-x-1 flex-shrink-0">
                      <button
                        @click="movePrompt(pIdx, -1, projectPrompts, 'project', selectedProject.id)"
                        :disabled="pIdx === 0"
                        class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                        title="上移"
                      >
                        ▲
                      </button>
                      <button
                        @click="movePrompt(pIdx, 1, projectPrompts, 'project', selectedProject.id)"
                        :disabled="pIdx === projectPrompts.length - 1"
                        class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                        title="下移"
                      >
                        ▼
                      </button>
                      <button
                        @click="editPrompt(pp, 'project', selectedProject.id)"
                        class="p-1 px-1.5 rounded ink-btn-sm wash-indigo-btn text-[10px]"
                      >
                        编辑
                      </button>
                      <button
                        @click="deletePrompt(pp.id, 'project', selectedProject.id)"
                        class="p-1 px-1.5 rounded ink-btn-sm wash-terracotta-btn text-[10px]"
                      >
                        删除
                      </button>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <!-- Requirement List under Current Project -->
          <div class="p-5 rounded-2xl bg-paper-100 ink-card space-y-4">
            <div class="flex items-center justify-between border-b-2 border-ink-800 pb-2.5">
              <div class="flex items-center space-x-2">
                <span class="text-lg">📋</span>
                <h3 class="text-sm font-bold font-serif text-ink-900">
                  项目需求列表 ({{ (projectRequirementsMap[selectedProject.id] || []).length }})
                </h3>
              </div>
              <button
                @click="openAddRequirementFor(selectedProject)"
                class="px-3 py-1 text-xs ink-btn wash-indigo-btn font-bold flex items-center space-x-1"
              >
                <span>+</span>
                <span>添加需求</span>
              </button>
            </div>

            <div
              v-if="!(projectRequirementsMap[selectedProject.id]) || projectRequirementsMap[selectedProject.id].length === 0"
              class="text-center py-8 text-xs text-ink-400 italic bg-paper-50 rounded-xl ink-card-sm font-serif"
            >
              当前项目暂无需求，请点击上方「+ 添加需求」创建需求
            </div>

            <div v-else class="space-y-3">
              <div
                v-for="req in projectRequirementsMap[selectedProject.id] || []"
                :key="req.id"
                @click="selectRequirement(req, selectedProject)"
                class="p-4 rounded-xl bg-paper-50 ink-card hover:bg-paper-200/60 transition-all cursor-pointer space-y-2"
              >
                <div class="flex items-center justify-between">
                  <div class="flex items-center space-x-2 min-w-0">
                    <span
                      :class="[
                        'w-2.5 h-2.5 rounded-full flex-shrink-0',
                        req.status === 'completed' ? 'bg-wash-sage-border' : (req.status === 'in_progress' ? 'bg-wash-indigo-border animate-pulse' : 'bg-wash-ochre-border')
                      ]"
                    ></span>
                    <h4 class="text-sm font-bold font-serif text-ink-900 truncate">
                      {{ req.title }}
                    </h4>
                  </div>
                  <div class="flex items-center space-x-2 flex-shrink-0">
                    <span
                      :class="[
                        'text-xs px-2 py-0.5 rounded-full font-mono font-bold ink-card-sm',
                        req.priority === 'high' ? 'wash-terracotta text-wash-terracotta-text' : (req.priority === 'medium' ? 'wash-ochre text-wash-ochre-text' : 'wash-sage text-wash-sage-text')
                      ]"
                    >
                      优先级: {{ req.priority === 'high' ? '高' : (req.priority === 'medium' ? '中' : '低') }}
                    </span>
                    <span
                      :class="[
                        'text-xs px-2 py-0.5 rounded-full font-mono font-bold ink-card-sm',
                        req.status === 'completed' ? 'wash-sage text-wash-sage-text' : (req.status === 'in_progress' ? 'wash-indigo text-wash-indigo-text' : 'wash-parchment text-ink-700')
                      ]"
                    >
                      {{ req.status === 'completed' ? '已完成' : (req.status === 'in_progress' ? '进行中' : (req.status === 'cancelled' ? '已取消' : '待办')) }}
                    </span>
                  </div>
                </div>

                <p v-if="req.content" class="text-xs text-ink-600 line-clamp-2 leading-relaxed font-sans">
                  {{ req.content }}
                </p>

                <div class="flex items-center justify-between pt-1 border-t border-ink-200 text-xs font-mono text-ink-500">
                  <span>{{ (requirementTasksMap[req.id] || []).length }} 个关联任务</span>
                  <span class="text-wash-indigo-text font-bold font-serif flex items-center space-x-1">
                    <span>进入需求工作台</span>
                    <span>➔</span>
                  </span>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 3. REQUIREMENT SELECTED VIEW: Active Requirement Workspace -->
        <div v-else-if="selectedRequirement" class="space-y-6">
          <!-- Requirement Detail Section -->
          <div class="p-5 rounded-2xl bg-paper-100 ink-card space-y-4">
            <div class="flex flex-wrap items-start justify-between gap-3 border-b-2 border-ink-800 pb-3">
              <div class="flex-1 min-w-[260px]">
                <div class="flex flex-wrap items-center gap-1.5 text-xs text-ink-500 font-mono mb-1">
                  <span>所属项目:</span>
                  <button
                    @click="selectedProject && selectProject(selectedProject)"
                    class="font-bold text-ink-800 hover:underline cursor-pointer"
                    title="返回项目视图"
                  >
                    {{ selectedProject?.name }}
                  </button>
                  <span>•</span>
                  <span>多代码库:</span>
                  <span
                    v-for="repo in selectedProject?.repos || []"
                    :key="repo.id"
                    class="px-1.5 py-0.2 rounded bg-paper-200 text-ink-700 font-bold text-[10px]"
                  >
                    {{ repo.label }} ({{ repo.branch }})
                  </span>
                </div>
                <!-- Editable Requirement Title -->
                <input
                  v-model="requirementForm.title"
                  type="text"
                  class="w-full text-base sm:text-lg font-bold font-serif ink-input px-3 py-1.5 text-ink-900"
                  placeholder="需求标题..."
                />
              </div>

              <!-- Controls: AI Actions & Priority & Status & Save -->
              <div class="flex flex-wrap items-center gap-2">
                <!-- AI Button 1: 生成任务 -->
                <button
                  @click="onAiGenerateTasks"
                  :disabled="isGeneratingTasks"
                  class="px-3 py-1.5 text-xs ink-btn wash-indigo-btn font-bold flex items-center space-x-1.5 text-ink-900"
                  title="一键使用 AI 从当前需求生成开发与测试任务"
                >
                  <span>✨</span>
                  <span>{{ isGeneratingTasks ? 'AI 生成中...' : '生成任务' }}</span>
                </button>

                <!-- AI Button 2: 拆解需求 -->
                <button
                  @click="onAiSplitRequirement"
                  :disabled="isSplittingRequirement"
                  class="px-3 py-1.5 text-xs ink-btn wash-ochre-btn font-bold flex items-center space-x-1.5 text-ink-900"
                  title="一键使用 AI 将当前需求拆解为多个子需求"
                >
                  <span>🪄</span>
                  <span>{{ isSplittingRequirement ? 'AI 拆解中...' : '拆解需求' }}</span>
                </button>

                <div>
                  <select
                    v-model="requirementForm.priority"
                    class="px-2 py-1.5 text-xs ink-input bg-white font-bold font-serif"
                  >
                    <option value="high">🔥 优先级: 高</option>
                    <option value="medium">⚡ 优先级: 中</option>
                    <option value="low">🌱 优先级: 低</option>
                  </select>
                </div>
                <div>
                  <select
                    v-model="requirementForm.status"
                    class="px-2 py-1.5 text-xs ink-input bg-white font-bold font-serif"
                  >
                    <option value="pending">⏳ 待办</option>
                    <option value="in_progress">⚡ 进行中</option>
                    <option value="completed">✓ 已完成</option>
                    <option value="cancelled">✕ 已取消</option>
                  </select>
                </div>
                <button
                  @click="saveRequirementChanges"
                  :disabled="savingRequirement"
                  class="px-3.5 py-1.5 text-xs ink-btn wash-sage-btn font-bold flex items-center space-x-1"
                >
                  <span>💾</span>
                  <span>{{ savingRequirement ? '保存中...' : '保存需求' }}</span>
                </button>
              </div>
            </div>

            <!-- Tags on Requirement -->
            <div class="p-3 rounded-xl bg-paper-50 ink-card-sm space-y-2">
              <div class="flex items-center justify-between">
                <div class="flex items-center space-x-2">
                  <span class="text-sm">🏷️</span>
                  <span class="text-xs font-bold font-serif text-ink-800">
                    需求标签
                  </span>
                  <span class="text-[10px] text-ink-500 font-mono">
                    开放标签可携带重跑 • 任何人均可打标
                  </span>
                </div>

                <button
                  @click="showAddReqTag = !showAddReqTag"
                  class="px-2 py-0.5 rounded-lg ink-btn-sm wash-indigo-btn text-[11px] font-bold"
                >
                  {{ showAddReqTag ? '✕ 取消' : '+ 打标签' }}
                </button>
              </div>

              <!-- Tag Creation Form -->
              <div v-if="showAddReqTag" class="p-2.5 rounded-lg bg-paper-200/80 space-y-2 text-xs">
                <div class="flex items-center space-x-2">
                  <input
                    v-model="newReqTagName"
                    type="text"
                    placeholder="标签名称 (例如: regression, bug:auth, v1.2)..."
                    class="flex-1 px-2.5 py-1 ink-input text-xs"
                    @keyup.enter="createRequirementTag"
                  />
                  <select v-model="newReqTagColor" class="px-2 py-1 ink-input text-xs bg-white">
                    <option value="indigo">靛蓝</option>
                    <option value="sage">鼠尾绿</option>
                    <option value="ochre">赭黄</option>
                    <option value="terracotta">赤陶红</option>
                    <option value="lavender">薰衣草紫</option>
                  </select>
                  <button
                    @click="createRequirementTag"
                    :disabled="!newReqTagName.trim()"
                    class="px-3 py-1 ink-btn-sm wash-sage-btn font-bold"
                  >
                    添加
                  </button>
                </div>
              </div>

              <!-- Open Tags List for Requirement -->
              <div class="flex flex-wrap items-center gap-2 pt-1">
                <div
                  v-if="openRequirementTags.length === 0"
                  class="text-[11px] text-ink-400 italic font-serif"
                >
                  暂无开放标签 (点击「+ 打标签」添加)
                </div>

                <div
                  v-for="tag in openRequirementTags"
                  :key="tag.id"
                  :class="[
                    'px-2.5 py-1 rounded-xl ink-card-sm text-xs flex items-center space-x-2',
                    getTagColorClass(tag.color)
                  ]"
                >
                  <span class="font-bold font-mono">#{{ tag.name }}</span>
                  <span class="text-[10px] opacity-75 font-serif">by {{ tag.created_by }}</span>
                  
                  <div class="flex items-center space-x-1 pl-1 border-l border-ink-400">
                    <button
                      @click="rerunRequirementTag(tag)"
                      class="px-1.5 py-0.2 rounded bg-white/70 hover:bg-white text-[10px] font-bold text-ink-900"
                      title="携带此标签重新运行需求验证"
                    >
                      🚀 带标签重跑
                    </button>
                    <button
                      @click="closeTagAction(tag.id)"
                      class="px-1 py-0.2 rounded hover:bg-black/10 text-[10px] font-bold text-ink-700"
                      title="关闭此标签并归档至底部历史记录"
                    >
                      ✕ 关闭
                    </button>
                  </div>
                </div>
              </div>
            </div>

            <!-- Requirement Content / Specifications (Taller min-height ~12rem, rows 10+) -->
            <div>
              <div class="flex items-center justify-between mb-1.5">
                <label class="text-xs font-bold font-serif text-ink-800 flex items-center space-x-1">
                  <span>📝</span>
                  <span>需求详情与验收标准</span>
                </label>
                <span v-if="requirementSavedNotice" class="text-xs text-wash-sage-text font-bold animate-pulse">
                  ✓ 已保存变更
                </span>
              </div>
              <textarea
                v-model="requirementForm.content"
                rows="10"
                class="w-full p-3 text-xs leading-relaxed ink-input font-sans min-h-[12rem] resize-y"
                placeholder="在此编写需求的详细技术规格、验收标准和设计原则..."
              ></textarea>
            </div>

            <!-- Prompts Collapsed as Single Buttons (Default Hidden) -->
            <div class="pt-3 border-t border-ink-300 flex flex-wrap items-center justify-between gap-2">
              <div class="flex items-center space-x-2">
                <!-- Requirement Prompts Button -->
                <button
                  @click="showRequirementPrompts = !showRequirementPrompts"
                  :class="[
                    'px-3 py-1.5 rounded-xl ink-btn-sm text-xs font-serif font-bold flex items-center space-x-1.5 transition-colors',
                    showRequirementPrompts ? 'wash-ochre-btn text-ink-900 border-2 border-wash-ochre-border' : 'bg-paper-200 text-ink-700 hover:text-ink-900'
                  ]"
                  title="展开/收起需求专属固定提示词"
                >
                  <span>📜</span>
                  <span>需求提示词 ({{ requirementPrompts.length }})</span>
                  <span class="text-[10px]">{{ showRequirementPrompts ? '▲ 收起' : '▼ 展开' }}</span>
                </button>

                <!-- Project Prompts Button -->
                <button
                  @click="showProjectPrompts = !showProjectPrompts"
                  :class="[
                    'px-3 py-1.5 rounded-xl ink-btn-sm text-xs font-serif font-bold flex items-center space-x-1.5 transition-colors',
                    showProjectPrompts ? 'wash-lavender text-ink-900 border-2 border-wash-lavender-border font-bold' : 'bg-paper-200 text-ink-700 hover:text-ink-900'
                  ]"
                  title="展开/收起项目通用提示词"
                >
                  <span>🏛️</span>
                  <span>项目提示词 ({{ projectPrompts.length }})</span>
                  <span class="text-[10px]">{{ showProjectPrompts ? '▲ 收起' : '▼ 展开' }}</span>
                </button>
              </div>

              <span class="text-[10px] text-ink-400 font-mono">
                * 提示词已折叠为按钮，点击展开管理
              </span>
            </div>

            <!-- Requirement Prompts Sub-panel (Shown ONLY when clicked) -->
            <div
              v-if="showRequirementPrompts"
              class="p-4 rounded-xl bg-paper-50 ink-card-sm space-y-3 border border-wash-ochre-border"
            >
              <div class="flex items-center justify-between border-b border-ink-300 pb-2">
                <div class="flex items-center space-x-2">
                  <span class="text-sm">📜</span>
                  <h4 class="text-xs font-bold font-serif text-ink-900">
                    需求专属固定提示词 (第 3 级)
                  </h4>
                </div>
                <button
                  @click="openAddPrompt('requirement', selectedRequirement.id)"
                  class="px-2.5 py-0.5 text-xs ink-btn-sm wash-ochre-btn font-bold flex items-center space-x-1"
                >
                  <span>+</span>
                  <span>添加固定提示词</span>
                </button>
              </div>

              <div class="space-y-2">
                <div
                  v-if="requirementPrompts.length === 0"
                  class="text-center py-3 text-xs text-ink-400 italic font-serif"
                >
                  暂无需求专属固定提示词
                </div>

                <div
                  v-for="(prompt, index) in requirementPrompts"
                  :key="prompt.id"
                  class="p-2.5 rounded-lg bg-paper-100 ink-card-sm flex items-start justify-between gap-2 text-xs"
                >
                  <div class="flex items-start space-x-2 flex-1 min-w-0">
                    <span class="px-1.5 py-0.2 rounded wash-ochre font-mono font-bold text-[10px] flex-shrink-0 mt-0.5">
                      #{{ index + 1 }}
                    </span>
                    <div class="text-ink-800 leading-relaxed font-sans whitespace-pre-wrap flex-1">
                      {{ prompt.content }}
                    </div>
                  </div>

                  <div class="flex items-center space-x-1 flex-shrink-0">
                    <button
                      @click="movePrompt(index, -1, requirementPrompts, 'requirement', selectedRequirement.id)"
                      :disabled="index === 0"
                      class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                      title="上移"
                    >
                      ▲
                    </button>
                    <button
                      @click="movePrompt(index, 1, requirementPrompts, 'requirement', selectedRequirement.id)"
                      :disabled="index === requirementPrompts.length - 1"
                      class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                      title="下移"
                    >
                      ▼
                    </button>
                    <button
                      @click="editPrompt(prompt, 'requirement', selectedRequirement.id)"
                      class="p-1 px-1.5 rounded ink-btn-sm wash-indigo-btn text-[10px]"
                    >
                      编辑
                    </button>
                    <button
                      @click="deletePrompt(prompt.id, 'requirement', selectedRequirement.id)"
                      class="p-1 px-1.5 rounded ink-btn-sm wash-terracotta-btn text-[10px]"
                    >
                      删除
                    </button>
                  </div>
                </div>
              </div>
            </div>

            <!-- Project Prompts Sub-panel (Shown ONLY when clicked) -->
            <div
              v-if="showProjectPrompts"
              class="p-4 rounded-xl bg-paper-50 ink-card-sm space-y-3 border border-wash-lavender-border"
            >
              <div class="flex items-center justify-between border-b border-ink-300 pb-2">
                <div class="flex items-center space-x-2">
                  <span class="text-sm">🏛️</span>
                  <h4 class="text-xs font-bold font-serif text-ink-900">
                    项目级通用提示词 (第 4 级)
                  </h4>
                </div>
                <button
                  @click="openAddPrompt('project', selectedProject!.id)"
                  class="px-2.5 py-0.5 text-xs ink-btn-sm wash-lavender font-bold flex items-center space-x-1"
                >
                  <span>+</span>
                  <span>添加项目提示词</span>
                </button>
              </div>

              <!-- Multi-Git Repos List Summary -->
              <div class="p-2.5 rounded-lg bg-paper-200/60 ink-card-sm text-xs space-y-1">
                <div class="font-bold text-ink-800">🗂️ 项目多代码库协同配置:</div>
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-1.5 pt-1 font-mono text-[11px]">
                  <div
                    v-for="r in selectedProject?.repos || []"
                    :key="r.id"
                    class="p-1.5 rounded bg-paper-100 flex items-center justify-between text-ink-700"
                  >
                    <span class="font-bold">[{{ r.label }}]</span>
                    <span class="text-ink-500 truncate max-w-[150px]">{{ r.local_dir }}</span>
                    <span v-if="r.is_default" class="px-1 py-0.2 rounded bg-paper-300 text-[9px]">默认</span>
                  </div>
                </div>
              </div>

              <!-- Project Prompts List -->
              <div class="space-y-2">
                <div
                  v-if="projectPrompts.length === 0"
                  class="text-center py-3 text-xs text-ink-400 italic font-serif"
                >
                  暂无项目级通用提示词
                </div>

                <div
                  v-for="(pp, pIdx) in projectPrompts"
                  :key="pp.id"
                  class="p-2.5 rounded-lg bg-paper-100 ink-card-sm flex items-start justify-between gap-2 text-xs"
                >
                  <div class="flex items-start space-x-2 flex-1 min-w-0">
                    <span class="px-1.5 py-0.2 rounded wash-lavender font-mono font-bold text-[10px] flex-shrink-0 mt-0.5">
                      项目 #{{ pIdx + 1 }}
                    </span>
                    <div class="text-ink-800 leading-relaxed font-sans whitespace-pre-wrap flex-1">
                      {{ pp.content }}
                    </div>
                  </div>

                  <div class="flex items-center space-x-1 flex-shrink-0">
                    <button
                      @click="movePrompt(pIdx, -1, projectPrompts, 'project', selectedProject!.id)"
                      :disabled="pIdx === 0"
                      class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                      title="上移"
                    >
                      ▲
                    </button>
                    <button
                      @click="movePrompt(pIdx, 1, projectPrompts, 'project', selectedProject!.id)"
                      :disabled="pIdx === projectPrompts.length - 1"
                      class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                      title="下移"
                    >
                      ▼
                    </button>
                    <button
                      @click="editPrompt(pp, 'project', selectedProject!.id)"
                      class="p-1 px-1.5 rounded ink-btn-sm wash-indigo-btn text-[10px]"
                    >
                      编辑
                    </button>
                    <button
                      @click="deletePrompt(pp.id, 'project', selectedProject!.id)"
                      class="p-1 px-1.5 rounded ink-btn-sm wash-terracotta-btn text-[10px]"
                    >
                      删除
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <!-- Tasks Section: Dual Buttons (开发 and 测试) with Tags & Multi-Git Checkboxes & Textarea Input -->
          <div class="p-5 rounded-2xl bg-paper-100 ink-card space-y-4">
            <div class="flex items-center justify-between border-b-2 border-ink-800 pb-2.5">
              <div class="flex items-center space-x-2">
                <span class="text-lg">🚀</span>
                <div>
                  <h3 class="text-sm font-bold font-serif text-ink-900">
                    需求关联任务 ({{ tasks.length }})
                  </h3>
                  <p class="text-[11px] text-ink-500 font-mono">
                    双按钮驱动: 【🌿 开发】与【🧪 测试】 • 支持多代码库协同与标签重跑
                  </p>
                </div>
              </div>

              <button
                @click="openCreateTask = true"
                class="px-3.5 py-1 text-xs ink-btn wash-sage-btn font-bold flex items-center space-x-1"
              >
                <span>+</span>
                <span>新建任务</span>
              </button>
            </div>

            <!-- Task Cards -->
            <div class="space-y-4">
              <div
                v-if="tasks.length === 0"
                class="text-center py-8 text-xs text-ink-400 italic bg-paper-50 rounded-xl ink-card-sm font-serif"
              >
                当前需求下暂无任务，请点击右上角「+ 新建任务」或使用上方「✨ 生成任务」
              </div>

              <div
                v-for="task in tasks"
                :key="task.id"
                :id="'task-card-' + task.id"
                :class="[
                  'p-4 rounded-xl bg-paper-50 ink-card space-y-3 transition-all',
                  focusedTaskId === task.id ? 'ring-2 ring-ink-900 wash-indigo shadow-md' : ''
                ]"
              >
                <!-- Task Header & Status & Target Repos Badges -->
                <div class="flex flex-wrap items-start justify-between gap-2">
                  <div class="flex-1 min-w-[220px]">
                    <div class="flex flex-wrap items-center gap-1.5">
                      <span class="text-base">{{ task.task_type === 'test' ? '🧪' : '🌿' }}</span>
                      <h4 class="text-sm font-bold font-serif text-ink-900">
                        {{ task.title }}
                      </h4>
                      <!-- Target Repos Badges (Multi-Git) -->
                      <span
                        v-for="lbl in getTaskRepoLabels(task)"
                        :key="lbl"
                        class="px-2 py-0.5 rounded-full text-[10px] font-mono font-bold wash-lavender ink-card-sm"
                      >
                        📂 {{ lbl }}
                      </span>
                    </div>
                    <p class="text-xs text-ink-600 mt-1 leading-relaxed font-sans">
                      {{ task.description }}
                    </p>
                  </div>

                  <!-- Status Badge -->
                  <div class="flex items-center space-x-2">
                    <span
                      :class="[
                        'px-2.5 py-0.5 rounded-full text-xs font-bold font-mono ink-card-sm',
                        task.status === 'running' ? 'wash-ochre animate-pulse' : '',
                        task.status === 'success' ? 'wash-sage text-wash-sage-text' : '',
                        task.status === 'failed' ? 'wash-terracotta text-wash-terracotta-text' : '',
                        task.status === 'pending' ? 'wash-parchment text-ink-700' : '',
                        task.status === 'cancelled' ? 'bg-ink-100 text-ink-500' : '',
                      ]"
                    >
                      {{ getTaskStatusLabel(task.status) }}
                    </span>
                  </div>
                </div>

                <!-- TAGS ON TASK (Open Tags) -->
                <div class="flex flex-wrap items-center gap-1.5 pt-0.5">
                  <span class="text-[11px] font-bold text-ink-600">🏷️ 任务标签:</span>
                  
                  <div
                    v-for="tTag in getOpenTaskTags(task.id)"
                    :key="tTag.id"
                    :class="[
                      'px-2 py-0.5 rounded-lg ink-card-sm text-[11px] flex items-center space-x-1.5',
                      getTagColorClass(tTag.color)
                    ]"
                  >
                    <span class="font-mono font-bold">#{{ tTag.name }}</span>
                    <button
                      @click="rerunTaskTag(task, tTag)"
                      class="px-1 py-0.1 rounded bg-white/70 hover:bg-white text-[9px] font-bold text-ink-900"
                      title="携带此标签重跑任务"
                    >
                      重跑
                    </button>
                    <button
                      @click="closeTagAction(tTag.id)"
                      class="hover:text-red-700 text-[10px] font-bold"
                      title="关闭标签"
                    >
                      ✕
                    </button>
                  </div>

                  <!-- Inline Quick Add Task Tag -->
                  <button
                    v-if="activeTaskTagInputId !== task.id"
                    @click="activeTaskTagInputId = task.id; newTaskTagName = ''"
                    class="text-[10px] px-1.5 py-0.5 rounded ink-btn-sm wash-indigo-btn font-bold"
                  >
                    + 打标签
                  </button>
                  <div v-else class="flex items-center space-x-1 text-xs">
                    <input
                      v-model="newTaskTagName"
                      type="text"
                      placeholder="标签名..."
                      class="px-1.5 py-0.5 text-[10px] ink-input w-24"
                      @keyup.enter="createTaskTag(task.id)"
                    />
                    <button
                      @click="createTaskTag(task.id)"
                      class="px-1.5 py-0.5 text-[10px] ink-btn-sm wash-sage-btn font-bold"
                    >
                      ✓
                    </button>
                    <button
                      @click="activeTaskTagInputId = null"
                      class="px-1 text-[10px] text-ink-500"
                    >
                      ✕
                    </button>
                  </div>
                </div>

                <!-- TAGS ON TEST (Open Tags) -->
                <div class="flex flex-wrap items-center gap-1.5 pt-0.5">
                  <span class="text-[11px] font-bold text-ink-600">🧪 测试标签:</span>
                  
                  <div
                    v-for="testTag in getOpenTestTags(task.id)"
                    :key="testTag.id"
                    :class="[
                      'px-2 py-0.5 rounded-lg ink-card-sm text-[11px] flex items-center space-x-1.5',
                      getTagColorClass(testTag.color)
                    ]"
                  >
                    <span class="font-mono font-bold">#{{ testTag.name }}</span>
                    <button
                      @click="rerunTestTag(task, testTag)"
                      class="px-1 py-0.1 rounded bg-white/70 hover:bg-white text-[9px] font-bold text-ink-900"
                      title="携带此测试标签重跑测试"
                    >
                      重跑
                    </button>
                    <button
                      @click="closeTagAction(testTag.id)"
                      class="hover:text-red-700 text-[10px] font-bold"
                      title="关闭标签"
                    >
                      ✕
                    </button>
                  </div>

                  <!-- Inline Quick Add Test Tag -->
                  <button
                    v-if="activeTestTagInputId !== task.id"
                    @click="activeTestTagInputId = task.id; newTestTagName = ''"
                    class="text-[10px] px-1.5 py-0.5 rounded ink-btn-sm wash-indigo-btn font-bold"
                  >
                    + 打标签
                  </button>
                  <div v-else class="flex items-center space-x-1 text-xs">
                    <input
                      v-model="newTestTagName"
                      type="text"
                      placeholder="测试标签名..."
                      class="px-1.5 py-0.5 text-[10px] ink-input w-24"
                      @keyup.enter="createTestTag(task.id)"
                    />
                    <button
                      @click="createTestTag(task.id)"
                      class="px-1.5 py-0.5 text-[10px] ink-btn-sm wash-sage-btn font-bold"
                    >
                      ✓
                    </button>
                    <button
                      @click="activeTestTagInputId = null"
                      class="px-1 text-[10px] text-ink-500"
                    >
                      ✕
                    </button>
                  </div>
                </div>

                <!-- Task Sub-panels Toolbar: 🌿 开发记录 | 🧪 测试报告 | 📝 任务提示词 -->
                <div class="pt-1 space-y-2">
                  <div class="flex flex-wrap items-center gap-2">
                    <!-- Tab 1: 🌿 开发记录 -->
                    <button
                      type="button"
                      @click="toggleTaskDevLogs(task.id)"
                      :class="[
                        'px-3 py-1.5 rounded-xl ink-btn-sm text-xs font-serif font-bold flex items-center space-x-1.5 transition-colors',
                        isTaskDevLogsExpanded(task.id)
                          ? 'wash-sage-btn text-ink-900 border-2 border-wash-sage-border'
                          : 'bg-paper-200 text-ink-700 hover:text-ink-900'
                      ]"
                      title="展开/收起 AI 开发记录"
                    >
                      <span>🌿</span>
                      <span>开发记录 ({{ (taskDevelopLogsMap[task.id] || []).length }})</span>
                      <span
                        v-if="taskUntestedDevLogMap[task.id]"
                        class="w-2 h-2 rounded-full bg-wash-ochre-border animate-pulse"
                        title="存在未测试的开发记录"
                      ></span>
                      <span class="text-[10px]">{{ isTaskDevLogsExpanded(task.id) ? '▲ 收起' : '▼ 展开' }}</span>
                    </button>

                    <!-- Tab 2: 🧪 测试报告 -->
                    <button
                      type="button"
                      @click="toggleTaskTestReports(task.id)"
                      :class="[
                        'px-3 py-1.5 rounded-xl ink-btn-sm text-xs font-serif font-bold flex items-center space-x-1.5 transition-colors',
                        isTaskTestReportsExpanded(task.id)
                          ? 'wash-terracotta-btn text-ink-900 border-2 border-wash-terracotta-border'
                          : 'bg-paper-200 text-ink-700 hover:text-ink-900'
                      ]"
                      title="展开/收起 AI 测试报告与整改点"
                    >
                      <span>🧪</span>
                      <span>测试报告 ({{ (taskTestReportsMap[task.id] || []).length }})</span>
                      <span class="text-[10px]">{{ isTaskTestReportsExpanded(task.id) ? '▲ 收起' : '▼ 展开' }}</span>
                    </button>

                    <!-- Tab 3: 📝 任务提示词 -->
                    <button
                      type="button"
                      @click="toggleTaskPrompts(task.id)"
                      :class="[
                        'px-3 py-1.5 rounded-xl ink-btn-sm text-xs font-serif font-bold flex items-center space-x-1.5 transition-colors',
                        isTaskPromptsExpanded(task.id)
                          ? 'wash-indigo-btn text-ink-900 border-2 border-wash-indigo-border'
                          : 'bg-paper-200 text-ink-700 hover:text-ink-900'
                      ]"
                      title="展开/收起任务专属固定提示词"
                    >
                      <span>📝</span>
                      <span>任务提示词 ({{ (taskPromptsMap[task.id] || []).length }})</span>
                      <span class="text-[10px]">{{ isTaskPromptsExpanded(task.id) ? '▲ 收起' : '▼ 展开' }}</span>
                    </button>
                  </div>

                  <!-- 1. AI 开发记录 Panel -->
                  <div
                    v-if="isTaskDevLogsExpanded(task.id)"
                    class="p-3.5 rounded-xl bg-paper-100 ink-card-sm space-y-3 border border-wash-sage-border"
                  >
                    <div class="flex items-center justify-between border-b border-ink-300 pb-2">
                      <div class="flex items-center space-x-2">
                        <span class="text-sm">🌿</span>
                        <h5 class="text-xs font-bold font-serif text-ink-900">
                          AI 开发记录 (最新在前)
                        </h5>
                      </div>
                      <button
                        type="button"
                        @click="fetchTaskDevelopLogs(task.id)"
                        class="text-[11px] text-ink-600 hover:text-ink-900 font-mono"
                      >
                        🔄 刷新
                      </button>
                    </div>

                    <div v-if="!(taskDevelopLogsMap[task.id]) || taskDevelopLogsMap[task.id].length === 0" class="text-center py-3 text-xs text-ink-400 italic font-serif">
                      暂无开发记录。点击下方「🌿 开 发」执行代码编写后将由 AI 自动汇总。
                    </div>

                    <div v-else class="space-y-3">
                      <div
                        v-for="log in taskDevelopLogsMap[task.id]"
                        :key="log.id"
                        class="p-3 rounded-xl bg-paper-50 ink-card-sm space-y-2 border border-ink-200"
                      >
                        <!-- Log Header -->
                        <div class="flex flex-wrap items-center justify-between gap-1 text-xs pb-1.5 border-b border-ink-200">
                          <div class="flex items-center space-x-2">
                            <span class="font-mono text-[11px] font-bold text-ink-800">{{ log.id }}</span>
                            <span
                              :class="[
                                'px-2 py-0.2 rounded text-[10px] font-bold font-mono',
                                log.status === 'success' ? 'wash-sage text-wash-sage-text' : 'wash-terracotta text-wash-terracotta-text'
                              ]"
                            >
                              {{ log.status === 'success' ? '✓ 开发成功' : '✕ 执行失败' }}
                            </span>
                            <!-- Tested Status Badge -->
                            <span
                              v-if="log.tested_by_execution_id"
                              class="px-2 py-0.2 rounded bg-paper-200 text-wash-sage-text text-[10px] font-bold font-serif"
                            >
                              ✓ 已测试验证
                            </span>
                            <span
                              v-else
                              class="px-2 py-0.2 rounded wash-ochre text-wash-ochre-text text-[10px] font-bold font-serif animate-pulse"
                            >
                              ⏳ 待测试验证 (最新)
                            </span>
                          </div>
                          <span class="text-[10px] text-ink-500 font-mono">{{ formatTime(log.created_at) }}</span>
                        </div>

                        <!-- 关键改动信息概要 -->
                        <div class="space-y-1">
                          <div class="text-[11px] font-bold text-ink-900 font-serif flex items-center space-x-1">
                            <span>📋</span>
                            <span>关键改动信息概要:</span>
                          </div>
                          <div class="text-xs text-ink-800 leading-relaxed font-sans whitespace-pre-wrap bg-paper-100/70 p-2 rounded-lg">
                            {{ log.summary }}
                          </div>
                        </div>

                        <!-- 需要验证的要求 (Checklist) -->
                        <div v-if="log.checklist && log.checklist.length > 0" class="space-y-1">
                          <div class="text-[11px] font-bold text-ink-900 font-serif flex items-center space-x-1">
                            <span>🎯</span>
                            <span>需要验证的验收清单:</span>
                          </div>
                          <div class="space-y-1 pl-1">
                            <div
                              v-for="(chk, cIdx) in log.checklist"
                              :key="cIdx"
                              class="flex items-start space-x-1.5 text-xs text-ink-800"
                            >
                              <span class="text-wash-sage-text flex-shrink-0 mt-0.5">☑</span>
                              <span class="font-sans leading-snug">{{ chk }}</span>
                            </div>
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>

                  <!-- 2. AI 测试报告 Panel with 整改点 -->
                  <div
                    v-if="isTaskTestReportsExpanded(task.id)"
                    class="p-3.5 rounded-xl bg-paper-100 ink-card-sm space-y-3 border border-wash-terracotta-border"
                  >
                    <div class="flex items-center justify-between border-b border-ink-300 pb-2">
                      <div class="flex items-center space-x-2">
                        <span class="text-sm">🧪</span>
                        <h5 class="text-xs font-bold font-serif text-ink-900">
                          AI 测试报告与整改点 (最新在前)
                        </h5>
                      </div>
                      <button
                        type="button"
                        @click="fetchTaskTestReports(task.id)"
                        class="text-[11px] text-ink-600 hover:text-ink-900 font-mono"
                      >
                        🔄 刷新
                      </button>
                    </div>

                    <div v-if="!(taskTestReportsMap[task.id]) || taskTestReportsMap[task.id].length === 0" class="text-center py-3 text-xs text-ink-400 italic font-serif">
                      暂无测试报告。对未测试的开发结果点击「🧪 测 试」后将由 AI 自动生成测试报告。
                    </div>

                    <div v-else class="space-y-3">
                      <div
                        v-for="report in taskTestReportsMap[task.id]"
                        :key="report.id"
                        class="p-3 rounded-xl bg-paper-50 ink-card-sm space-y-2.5 border border-ink-200"
                      >
                        <!-- Report Header -->
                        <div class="flex flex-wrap items-center justify-between gap-1 text-xs pb-1.5 border-b border-ink-200">
                          <div class="flex items-center space-x-2">
                            <span class="font-serif font-bold text-ink-900">{{ report.title }}</span>
                            <span
                              :class="[
                                'px-2 py-0.2 rounded text-[10px] font-bold font-mono',
                                report.status === 'success' ? 'wash-sage text-wash-sage-text' : 'wash-terracotta text-wash-terracotta-text'
                              ]"
                            >
                              {{ report.status === 'success' ? '✓ 测试通过' : '✕ 测试失败' }}
                            </span>
                            <span v-if="report.develop_log_id" class="text-[10px] font-mono text-ink-500 bg-paper-200 px-1.5 py-0.2 rounded">
                              测了: {{ report.develop_log_id }}
                            </span>
                          </div>
                          <span class="text-[10px] text-ink-500 font-mono">{{ formatTime(report.created_at) }}</span>
                        </div>

                        <!-- Summary -->
                        <div class="text-xs text-ink-800 leading-relaxed font-sans whitespace-pre-wrap bg-paper-100/70 p-2 rounded-lg">
                          {{ report.summary }}
                        </div>

                        <!-- Passed items -->
                        <div v-if="report.passed_items && report.passed_items.length > 0" class="space-y-1">
                          <div class="text-[11px] font-bold text-wash-sage-text font-serif flex items-center space-x-1">
                            <span>✓ 通过验证项 ({{ report.passed_items.length }}):</span>
                          </div>
                          <div class="space-y-0.5 pl-2 border-l-2 border-wash-sage-border">
                            <div v-for="(p, pIdx) in report.passed_items" :key="pIdx" class="text-xs text-ink-700">
                              • {{ p }}
                            </div>
                          </div>
                        </div>

                        <!-- Failed items -->
                        <div v-if="report.failed_items && report.failed_items.length > 0" class="space-y-1">
                          <div class="text-[11px] font-bold text-wash-terracotta-text font-serif flex items-center space-x-1">
                            <span>✕ 失败/风险项 ({{ report.failed_items.length }}):</span>
                          </div>
                          <div class="space-y-0.5 pl-2 border-l-2 border-wash-terracotta-border">
                            <div v-for="(f, fIdx) in report.failed_items" :key="fIdx" class="text-xs text-wash-terracotta-text">
                              • {{ f }}
                            </div>
                          </div>
                        </div>

                        <!-- 整改点列表 (Rectification Items with One-Click Tagging) -->
                        <div v-if="report.rectification_items && report.rectification_items.length > 0" class="space-y-2 pt-1 border-t border-ink-200">
                          <div class="text-[11px] font-bold text-ink-900 font-serif flex items-center space-x-1">
                            <span>🛠️ 整改点列表 (支持一键打标签):</span>
                          </div>
                          <div class="space-y-2">
                            <div
                              v-for="(rect, rIdx) in report.rectification_items"
                              :key="rIdx"
                              class="p-2.5 rounded-xl bg-paper-100 border-2 border-wash-terracotta-border flex flex-col sm:flex-row sm:items-center justify-between gap-2"
                            >
                              <div class="min-w-0 flex-1 space-y-0.5">
                                <div class="text-xs font-bold font-serif text-ink-900 flex items-center space-x-1">
                                  <span class="text-wash-terracotta-text">⚠️</span>
                                  <span>{{ rect.title }}</span>
                                </div>
                                <div class="text-[11px] text-ink-600 font-sans leading-relaxed">
                                  {{ rect.detail }}
                                </div>
                              </div>

                              <!-- 一键打标签 Button -->
                              <button
                                type="button"
                                @click="createRectificationTag(task, rect)"
                                :disabled="taggingRectificationIds.has(`${task.id}-${rect.title}`) || isRectificationTagged(task, rect.title)"
                                :class="[
                                  'px-3 py-1 text-xs font-bold rounded-lg ink-btn-sm flex-shrink-0 flex items-center space-x-1 transition-all',
                                  isRectificationTagged(task, rect.title)
                                    ? 'bg-paper-200 text-ink-500 cursor-default'
                                    : 'wash-terracotta-btn text-ink-900 shadow-sm'
                                ]"
                                title="一键将整改点创建为测试标签"
                              >
                                <span>{{ isRectificationTagged(task, rect.title) ? '✓ 已打标签' : '🏷️ 一键打标签' }}</span>
                              </button>
                            </div>
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>

                  <!-- 3. Task Prompts Sub-panel (Shown ONLY when expanded) -->
                  <div
                    v-if="isTaskPromptsExpanded(task.id)"
                    class="p-3.5 rounded-xl bg-paper-100 ink-card-sm space-y-2.5 border border-wash-indigo-border"
                  >
                    <div class="flex items-center justify-between border-b border-ink-300 pb-2">
                      <div class="flex items-center space-x-2">
                        <span class="text-sm">📝</span>
                        <h5 class="text-xs font-bold font-serif text-ink-900">
                          任务专属固定提示词 (第 2 级)
                        </h5>
                      </div>
                      <button
                        type="button"
                        @click="openAddPrompt('task', task.id)"
                        class="px-2.5 py-0.5 text-xs ink-btn-sm wash-indigo-btn font-bold flex items-center space-x-1"
                      >
                        <span>+</span>
                        <span>添加任务提示词</span>
                      </button>
                    </div>

                    <div class="space-y-2">
                      <div
                        v-if="!(taskPromptsMap[task.id]) || taskPromptsMap[task.id].length === 0"
                        class="text-center py-2.5 text-xs text-ink-400 italic font-serif"
                      >
                        暂无任务专属固定提示词
                      </div>

                      <div
                        v-for="(prompt, index) in taskPromptsMap[task.id] || []"
                        :key="prompt.id"
                        class="p-2.5 rounded-lg bg-paper-50 ink-card-sm flex items-start justify-between gap-2 text-xs"
                      >
                        <div class="flex items-start space-x-2 flex-1 min-w-0">
                          <span class="px-1.5 py-0.2 rounded wash-indigo font-mono font-bold text-[10px] flex-shrink-0 mt-0.5">
                            #{{ index + 1 }}
                          </span>
                          <div class="text-ink-800 leading-relaxed font-sans whitespace-pre-wrap flex-1">
                            {{ prompt.content }}
                          </div>
                        </div>

                        <div class="flex items-center space-x-1 flex-shrink-0">
                          <button
                            type="button"
                            @click="movePrompt(index, -1, taskPromptsMap[task.id], 'task', task.id)"
                            :disabled="index === 0"
                            class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                            title="上移"
                          >
                            ▲
                          </button>
                          <button
                            type="button"
                            @click="movePrompt(index, 1, taskPromptsMap[task.id], 'task', task.id)"
                            :disabled="index === (taskPromptsMap[task.id] || []).length - 1"
                            class="p-1 rounded ink-btn-sm bg-paper-200 disabled:opacity-30 text-[10px]"
                            title="下移"
                          >
                            ▼
                          </button>
                          <button
                            type="button"
                            @click="editPrompt(prompt, 'task', task.id)"
                            class="p-1 px-1.5 rounded ink-btn-sm wash-indigo-btn text-[10px]"
                          >
                            编辑
                          </button>
                          <button
                            type="button"
                            @click="deletePrompt(prompt.id, 'task', task.id)"
                            class="p-1 px-1.5 rounded ink-btn-sm wash-terracotta-btn text-[10px]"
                          >
                            删除
                          </button>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>

                <!-- Prompt Input for this Task Run (附加输入 Textarea + Multi-Git Checkboxes) -->
                <div class="bg-paper-100 p-3 rounded-lg ink-card-sm space-y-2 text-xs">
                  <div class="flex items-center justify-between text-ink-700 font-bold font-serif">
                    <span class="flex items-center space-x-1">
                      <span>✍️</span>
                      <span>运行附加输入:</span>
                    </span>
                  </div>
                  <!-- Task extra-input as a TEXTAREA not a single-line input -->
                  <textarea
                    v-model="taskInputs[task.id]"
                    rows="4"
                    placeholder="例如：遵循 RPC 规范，完成后在宿主机运行测试验证..."
                    class="w-full p-2.5 ink-input text-xs resize-y font-sans leading-relaxed min-h-[5rem]"
                  ></textarea>

                  <!-- Multi-Git Checkboxes for Target Repositories -->
                  <div class="flex flex-wrap items-center justify-between gap-2 pt-1 border-t border-ink-200">
                    <div class="flex items-center space-x-1.5 text-xs text-ink-700 font-bold font-serif">
                      <span>🗂️ 目标代码库 (勾选多库协同执行):</span>
                    </div>
                    <div class="flex flex-wrap items-center gap-1.5">
                      <label
                        v-for="r in selectedProject?.repos || []"
                        :key="r.id"
                        class="flex items-center space-x-1 px-2 py-0.5 rounded-lg bg-paper-50 border border-ink-300 hover:bg-paper-200 cursor-pointer text-[11px] font-mono select-none"
                      >
                        <input
                          type="checkbox"
                          :checked="isRepoSelectedForTask(task.id, r.id)"
                          @change="toggleRepoForTask(task.id, r.id)"
                          class="rounded border-ink-400 text-ink-800 focus:ring-0"
                        />
                        <span class="font-bold text-ink-900">[{{ r.label }}]</span>
                        <span class="text-ink-500 text-[10px]">({{ r.branch }})</span>
                      </label>
                    </div>
                  </div>

                  <!-- Inheritance preview breadcrumb -->
                  <div class="flex flex-wrap items-center gap-1 text-[10px] font-mono text-ink-500 pt-0.5">
                    <span>提示词链路:</span>
                    <span class="px-1.5 py-0.2 rounded wash-ochre font-bold text-wash-ochre-text">1.附加输入(+标签)</span>
                    <span>➔</span>
                    <span class="px-1.5 py-0.2 rounded wash-sage font-bold text-wash-sage-text">2.任务级提示词</span>
                    <span>➔</span>
                    <span class="px-1.5 py-0.2 rounded wash-indigo font-bold text-wash-indigo-text">3.需求级提示词</span>
                    <span>➔</span>
                    <span class="px-1.5 py-0.2 rounded wash-lavender font-bold text-wash-lavender-text">4.项目通用提示词(多Git)</span>
                  </div>
                </div>

                <!-- Untested Develop Log Status Banner (Before Test Action) -->
                <div
                  v-if="taskUntestedDevLogMap[task.id]"
                  class="p-2.5 rounded-xl bg-paper-200/90 border border-wash-ochre-border flex flex-col sm:flex-row sm:items-center justify-between gap-1 text-xs"
                >
                  <div class="flex items-center space-x-2 min-w-0">
                    <span class="text-wash-ochre-text font-bold flex-shrink-0">⏳ 待测试开发记录:</span>
                    <span class="font-mono text-[11px] font-bold text-ink-900">{{ taskUntestedDevLogMap[task.id]?.id }}</span>
                    <span class="text-ink-500 text-[10px] truncate max-w-xs font-serif">({{ taskUntestedDevLogMap[task.id]?.summary }})</span>
                  </div>
                  <span class="text-[10px] text-wash-ochre-text font-serif flex-shrink-0">点击「测 试」将精准验证此开发结果</span>
                </div>

                <!-- SPEC CORE: ONLY TWO BUTTONS (开发 and 测试) -->
                <div class="flex items-center justify-end space-x-3 pt-1 border-t border-ink-200">
                  <!-- Button 1: 开发 (Develop) -->
                  <button
                    @click="runDevelopAction(task)"
                    :disabled="runningTaskId === task.id"
                    class="px-5 py-2 text-xs ink-btn wash-sage-btn font-bold flex items-center space-x-2 text-ink-900 text-sm"
                  >
                    <span>🌿</span>
                    <span>{{ runningTaskId === task.id && activeActionType === 'develop' ? '开发执行中...' : '开 发' }}</span>
                  </button>

                  <!-- Button 2: 测试 (Test) -->
                  <button
                    @click="runTestAction(task)"
                    :disabled="runningTaskId === task.id"
                    class="px-5 py-2 text-xs ink-btn wash-terracotta-btn font-bold flex items-center space-x-2 text-ink-900 text-sm"
                  >
                    <span>🧪</span>
                    <span>{{ runningTaskId === task.id && activeActionType === 'test' ? '测试执行中...' : '测 试' }}</span>
                  </button>
                </div>
              </div>
            </div>
          </div>

          <!-- Bottom Archived Tags Section -->
          <div class="p-5 rounded-2xl bg-paper-100/80 ink-card space-y-3">
            <div class="flex items-center justify-between border-b-2 border-ink-800 pb-2">
              <div class="flex items-center space-x-2">
                <span class="text-base">🗃️</span>
                <h3 class="text-xs font-bold font-serif text-ink-900">
                  已归档标签记录
                </h3>
                <span class="text-[10px] font-mono text-ink-500">
                  ({{ closedTagsOnPage.length }} 条记录)
                </span>
              </div>
              <span class="text-[10px] text-ink-500 font-mono">
                * 遵循规范：已关闭标签仅于页面底部留存记录
              </span>
            </div>

            <!-- Closed Tags Record List -->
            <div v-if="closedTagsOnPage.length === 0" class="text-center py-4 text-xs text-ink-400 italic font-serif">
              当前页面暂无已关闭的标签记录
            </div>

            <div v-else class="space-y-1.5">
              <div
                v-for="cTag in closedTagsOnPage"
                :key="cTag.id"
                class="p-2 rounded-xl bg-paper-50 ink-card-sm flex items-center justify-between text-xs font-mono"
              >
                <div class="flex items-center space-x-2 min-w-0">
                  <span class="px-2 py-0.5 rounded bg-ink-200 text-ink-600 line-through text-[11px] font-bold">
                    #{{ cTag.name }}
                  </span>
                  <span class="text-[10px] text-ink-500">
                    [{{ cTag.target_type === 'requirement' ? '需求标签' : (cTag.target_type === 'test' ? '测试标签' : '任务标签') }}]
                  </span>
                  <span class="text-[10px] text-ink-500">
                    创建者: {{ cTag.created_by }}
                  </span>
                  <span v-if="cTag.closed_at" class="text-[10px] text-ink-400">
                    关闭于: {{ formatTime(cTag.closed_at) }}
                  </span>
                </div>

                <div class="flex items-center space-x-2 flex-shrink-0">
                  <button
                    @click="reopenTagAction(cTag.id)"
                    class="px-2 py-0.5 rounded ink-btn-sm wash-indigo-btn text-[10px] font-bold"
                    title="重新开启此标签"
                  >
                    ↺ 重新开启
                  </button>
                  <button
                    @click="deleteTagAction(cTag.id)"
                    class="text-ink-400 hover:text-ink-700 text-xs px-1"
                    title="永久删除"
                  >
                    🗑️
                  </button>
                </div>
              </div>
            </div>
          </div>
        </div>
      </main>
    </div>

    <!-- Modals & Drawers -->
    <!-- 1. Settings Cockpit Modal -->
    <SettingsControlModal
      :is-open="openSettings"
      :settings="settings"
      @close="openSettings = false"
      @saved="onSettingsSaved"
    />

    <!-- 2. Task Execution Runner Console Drawer -->
    <TaskExecutionDrawer
      :is-open="openExecutionDrawer"
      :task="currentExecutingTask"
      :execution-id="currentExecutionId"
      :is-test-mode="activeActionType === 'test'"
      @close="openExecutionDrawer = false"
      @task-finished="onTaskExecutionFinished"
    />

    <!-- 3. Fixed Prompt Edit Modal -->
    <PromptEditModal
      :is-open="openPromptModal"
      :prompt="editingPrompt"
      :owner-type="promptModalOwnerType"
      :owner-id="promptModalOwnerId"
      @close="openPromptModal = false"
      @save="onPromptSaved"
    />

    <!-- 4. Project Create/Edit Modal (Multi-Git & GitLab SSH) -->
    <ProjectCreateModal
      :is-open="openCreateProject"
      :project-to-edit="projectToEdit"
      @close="closeProjectModal"
      @create="onCreateProject"
      @update="onUpdateProject"
    />

    <!-- 5. Requirement Create Modal -->
    <RequirementCreateModal
      :is-open="openCreateRequirement"
      :project-id="targetProjectId"
      :project-name="targetProjectName"
      @close="openCreateRequirement = false"
      @create="onCreateRequirement"
    />

    <!-- 6. Task Create Modal (Multi-Git repo selectable) -->
    <TaskCreateModal
      v-if="selectedProject && modalTargetRequirement"
      :is-open="openCreateTask"
      :project-id="selectedProject.id"
      :requirement-id="modalTargetRequirement.id"
      :requirement-title="modalTargetRequirement.title"
      :repos="selectedProject.repos"
      @close="openCreateTask = false"
      @create="onCreateTask"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onMounted, reactive, ref } from 'vue';
import { api } from '../api/client';
import type {
  CreateProjectRequest,
  CreateRequirementRequest,
  CreateTaskRequest,
  DevelopLog,
  MaskedSettings,
  Project,
  Prompt,
  Requirement,
  Tag,
  Task,
  TestRectificationItem,
  TestReport,
  UpdateProjectRequest,
} from '../types';
import { getErrorMessage } from '../utils/errors';

import ProjectCreateModal from '../components/ProjectCreateModal.vue';
import PromptEditModal from '../components/PromptEditModal.vue';
import RequirementCreateModal from '../components/RequirementCreateModal.vue';
import SettingsControlModal from '../components/SettingsControlModal.vue';
import TaskCreateModal from '../components/TaskCreateModal.vue';
import TaskExecutionDrawer from '../components/TaskExecutionDrawer.vue';

// --- State ---
const projects = ref<Project[]>([]);
const loadingProjects = ref(false);
const settings = ref<MaskedSettings | null>(null);

// Project Tree expansion & Requirement tasks tree expansion: ALL collapsed on enter
const expandedProjectIds = ref<Set<string>>(new Set());
const expandedRequirementIds = ref<Set<string>>(new Set());
const projectRequirementsMap = reactive<Record<string, Requirement[]>>({});
const requirementTasksMap = reactive<Record<string, Task[]>>({});

// Active selection
const selectedProject = ref<Project | null>(null);
const selectedRequirement = ref<Requirement | null>(null);
const requirementPrompts = ref<Prompt[]>([]);
const projectPrompts = ref<Prompt[]>([]);
const taskPromptsMap = reactive<Record<string, Prompt[]>>({});
const expandedTaskPromptIds = ref<Set<string>>(new Set());

// Develop Logs & Test Reports State
const taskDevelopLogsMap = reactive<Record<string, DevelopLog[]>>({});
const taskTestReportsMap = reactive<Record<string, TestReport[]>>({});
const expandedTaskDevLogs = ref<Set<string>>(new Set());
const expandedTaskTestReports = ref<Set<string>>(new Set());
const taskUntestedDevLogMap = reactive<Record<string, DevelopLog | null>>({});
const taggingRectificationIds = ref<Set<string>>(new Set());

const tasks = ref<Task[]>([]);
const taskInputs = reactive<Record<string, string>>({});
const taskSelectedReposMap = reactive<Record<string, string[]>>({});
const showRequirementPrompts = ref(false);
const showProjectPrompts = ref(false);
const isGeneratingTasks = ref(false);
const isSplittingRequirement = ref(false);
const focusedTaskId = ref<string | null>(null);

// Git sync & project editing states
const projectToEdit = ref<Project | null>(null);
const syncingProjectId = ref<string | null>(null);
const syncingRepoId = ref<string | null>(null);

function isSshUrl(url?: string): boolean {
  if (!url) return false;
  const u = url.trim();
  return u.startsWith('git@') || u.startsWith('ssh://') || (u.includes('@') && u.includes(':') && !u.startsWith('http'));
}

// Tags state
const allTags = ref<Tag[]>([]);
const showAddReqTag = ref(false);
const newReqTagName = ref('');
const newReqTagColor = ref('indigo');
const activeTaskTagInputId = ref<string | null>(null);
const newTaskTagName = ref('');
const activeTestTagInputId = ref<string | null>(null);
const newTestTagName = ref('');

// Requirement edit form
const requirementForm = reactive<{
  title: string;
  content: string;
  priority: 'high' | 'medium' | 'low';
  status: 'pending' | 'in_progress' | 'completed' | 'cancelled';
}>({
  title: '',
  content: '',
  priority: 'medium',
  status: 'pending',
});
const savingRequirement = ref(false);
const requirementSavedNotice = ref(false);

// Modals
const openSettings = ref(false);
const openCreateProject = ref(false);
const openCreateRequirement = ref(false);
const openCreateTask = ref(false);
const targetProjectId = ref('');
const targetProjectName = ref('');
const modalRequirementOverride = ref<Requirement | null>(null);

const modalTargetRequirement = computed(() => {
  return modalRequirementOverride.value || selectedRequirement.value;
});

// Prompt Modal
const openPromptModal = ref(false);
const editingPrompt = ref<Prompt | null>(null);
const promptModalOwnerType = ref<'project' | 'requirement' | 'task'>('requirement');
const promptModalOwnerId = ref('');

// Execution Drawer
const openExecutionDrawer = ref(false);
const currentExecutingTask = ref<Task | null>(null);
const currentExecutionId = ref<string | null>(null);
const runningTaskId = ref<string | null>(null);
const activeActionType = ref<'develop' | 'test'>('develop');

// Computed Tags Filtered for Current Active View
const openRequirementTags = computed(() => {
  if (!selectedRequirement.value) return [];
  return allTags.value.filter(
    (t) => t.target_type === 'requirement' && t.target_id === selectedRequirement.value?.id && t.status === 'open'
  );
});

const closedTagsOnPage = computed(() => {
  if (!selectedRequirement.value) return [];
  const reqId = selectedRequirement.value.id;
  const taskIds = new Set(tasks.value.map((t) => t.id));
  return allTags.value.filter(
    (t) =>
      t.status === 'closed' &&
      ((t.target_type === 'requirement' && t.target_id === reqId) ||
        ((t.target_type === 'task' || t.target_type === 'test') && taskIds.has(t.target_id)))
  );
});

function getOpenTaskTags(taskId: string): Tag[] {
  return allTags.value.filter(
    (t) => t.target_type === 'task' && t.target_id === taskId && t.status === 'open'
  );
}

function getOpenTestTags(taskId: string): Tag[] {
  return allTags.value.filter(
    (t) => t.target_type === 'test' && t.target_id === taskId && t.status === 'open'
  );
}

function getTagColorClass(color: string): string {
  switch (color) {
    case 'sage':
      return 'wash-sage text-wash-sage-text';
    case 'ochre':
      return 'wash-ochre text-wash-ochre-text';
    case 'terracotta':
      return 'wash-terracotta text-wash-terracotta-text';
    case 'lavender':
      return 'wash-lavender text-wash-lavender-text';
    case 'indigo':
    default:
      return 'wash-indigo text-wash-indigo-text';
  }
}

function getTaskRepoLabels(task: Task): string[] {
  if (!selectedProject.value?.repos) return [];
  const selectedIds = taskSelectedReposMap[task.id] || task.repo_ids || (task.repo_id ? [task.repo_id] : []);
  if (selectedIds.length === 0) {
    return selectedProject.value.repos.map((r) => r.label);
  }
  return selectedProject.value.repos
    .filter((r) => selectedIds.includes(r.id))
    .map((r) => r.label);
}

function isRepoSelectedForTask(taskId: string, repoId: string): boolean {
  const list = taskSelectedReposMap[taskId] || [];
  return list.includes(repoId);
}

function toggleRepoForTask(taskId: string, repoId: string) {
  if (!taskSelectedReposMap[taskId]) {
    taskSelectedReposMap[taskId] = [];
  }
  const list = taskSelectedReposMap[taskId];
  const idx = list.indexOf(repoId);
  if (idx >= 0) {
    list.splice(idx, 1);
  } else {
    list.push(repoId);
  }
}

// --- AI Actions on Requirement Detail ---
async function onAiGenerateTasks() {
  if (!selectedRequirement.value || !selectedProject.value) return;
  isGeneratingTasks.value = true;
  try {
    const createdTasks = await api.generateTasksAi({
      project_id: selectedProject.value.id,
      requirement_id: selectedRequirement.value.id,
    });
    await fetchTasksForRequirement(selectedRequirement.value.id);
    if (createdTasks && createdTasks.length > 0) {
      alert(`✨ AI 成功为当前需求生成 ${createdTasks.length} 个任务！`);
    }
  } catch (err) {
    alert('AI 生成任务失败: ' + getErrorMessage(err));
  } finally {
    isGeneratingTasks.value = false;
  }
}

async function onAiSplitRequirement() {
  if (!selectedRequirement.value || !selectedProject.value) return;
  if (!confirm('确定使用 AI 拆解当前需求？拆解后的子需求将直接加入当前项目需求列表。')) return;
  isSplittingRequirement.value = true;
  try {
    const subReqs = await api.splitRequirementAi({
      project_id: selectedProject.value.id,
      requirement_id: selectedRequirement.value.id,
    });
    await loadRequirementsForProject(selectedProject.value.id);
    if (subReqs && subReqs.length > 0) {
      selectRequirement(subReqs[0], selectedProject.value);
      alert(`🪄 AI 成功将需求拆解为 ${subReqs.length} 个子需求！`);
    }
  } catch (err) {
    alert('AI 拆解需求失败: ' + getErrorMessage(err));
  } finally {
    isSplittingRequirement.value = false;
  }
}

// --- Lifecycle ---
onMounted(async () => {
  await loadInitialData();
});

async function loadInitialData() {
  try {
    loadingProjects.value = true;
    const [projs, sett, tagsData] = await Promise.all([
      api.listProjects(),
      api.getSettings().catch(() => null),
      api.listTags().catch(() => []),
    ]);
    projects.value = projs;
    settings.value = sett;
    allTags.value = tagsData;

    // Load all requirements mapping in background
    for (const p of projs) {
      loadRequirementsForProject(p.id);
    }
  } catch (err) {
    console.error('Failed to load initial data:', err);
  } finally {
    loadingProjects.value = false;
  }
}

async function loadRequirementsForProject(projectId: string) {
  try {
    const reqs = await api.listRequirements(projectId);
    projectRequirementsMap[projectId] = reqs;
    // Load tasks for each requirement in background for task count & left tree
    for (const req of reqs) {
      loadTasksForRequirement(req.id);
    }
  } catch (err) {
    console.error(`Failed to load reqs for project ${projectId}:`, err);
  }
}

async function loadTasksForRequirement(reqId: string) {
  try {
    const t = await api.listTasks(undefined, reqId);
    requirementTasksMap[reqId] = t;
  } catch (err) {
    console.error(`Failed to load tasks for requirement ${reqId}:`, err);
  }
}

async function refreshTags() {
  try {
    const tagsData = await api.listTags();
    allTags.value = tagsData;
  } catch (err) {
    console.error('Failed to refresh tags:', err);
  }
}

// --- Left Tree Expansions ---
function isProjectExpanded(projectId: string): boolean {
  return expandedProjectIds.value.has(projectId);
}

function toggleProject(projectId: string) {
  if (expandedProjectIds.value.has(projectId)) {
    expandedProjectIds.value.delete(projectId);
  } else {
    expandedProjectIds.value.add(projectId);
    loadRequirementsForProject(projectId);
  }
}

function isRequirementExpanded(reqId: string): boolean {
  return expandedRequirementIds.value.has(reqId);
}

function toggleRequirementTasks(reqId: string) {
  if (expandedRequirementIds.value.has(reqId)) {
    expandedRequirementIds.value.delete(reqId);
  } else {
    expandedRequirementIds.value.add(reqId);
    loadTasksForRequirement(reqId);
  }
}

// --- Selections ---
// 1. Click Project node: select that project. Right pane = project info + requirement list. (Do not jump into a requirement).
async function selectProject(proj: Project) {
  selectedProject.value = proj;
  selectedRequirement.value = null;
  showRequirementPrompts.value = false;
  showProjectPrompts.value = false;

  await Promise.all([
    fetchProjectPrompts(proj.id),
    loadRequirementsForProject(proj.id),
    refreshTags(),
  ]);
}

// 2. Click Requirement node: select that requirement. Right pane = requirement info + task list.
async function selectRequirement(req: Requirement, proj: Project) {
  selectedProject.value = proj;
  selectedRequirement.value = req;
  showRequirementPrompts.value = false;
  showProjectPrompts.value = false;

  requirementForm.title = req.title;
  requirementForm.content = req.content;
  requirementForm.priority = req.priority;
  requirementForm.status = req.status;

  await Promise.all([
    fetchRequirementPrompts(req.id),
    fetchProjectPrompts(proj.id),
    fetchTasksForRequirement(req.id),
    refreshTags(),
  ]);
}

// 3. Click Task node from Tree: focus task in right pane
async function focusTaskFromTree(task: Task, req: Requirement, proj: Project) {
  if (selectedRequirement.value?.id !== req.id || selectedProject.value?.id !== proj.id) {
    await selectRequirement(req, proj);
  }
  focusedTaskId.value = task.id;
  await nextTick();
  const el = document.getElementById('task-card-' + task.id);
  if (el) {
    el.scrollIntoView({ behavior: 'smooth', block: 'center' });
  }
  setTimeout(() => {
    if (focusedTaskId.value === task.id) {
      focusedTaskId.value = null;
    }
  }, 2500);
}

async function fetchRequirementPrompts(reqId: string) {
  try {
    const p = await api.listPrompts('requirement', reqId);
    requirementPrompts.value = p;
  } catch (err) {
    console.error('Failed to fetch requirement prompts:', err);
  }
}

async function fetchProjectPrompts(projId: string) {
  try {
    const p = await api.listPrompts('project', projId);
    projectPrompts.value = p;
  } catch (err) {
    console.error('Failed to fetch project prompts:', err);
  }
}

function isTaskPromptsExpanded(taskId: string): boolean {
  return expandedTaskPromptIds.value.has(taskId);
}

function toggleTaskPrompts(taskId: string) {
  if (expandedTaskPromptIds.value.has(taskId)) {
    expandedTaskPromptIds.value.delete(taskId);
  } else {
    expandedTaskPromptIds.value.add(taskId);
    fetchTaskPrompts(taskId);
  }
}

async function fetchTaskPrompts(taskId: string) {
  try {
    const p = await api.listPrompts('task', taskId);
    taskPromptsMap[taskId] = p;
  } catch (err) {
    console.error('Failed to fetch task prompts:', err);
  }
}

async function fetchTasksForRequirement(reqId: string) {
  try {
    const t = await api.listTasks(undefined, reqId);
    tasks.value = t;
    requirementTasksMap[reqId] = t;
    for (const item of t) {
      if (taskInputs[item.id] === undefined) {
        taskInputs[item.id] = item.user_input || '';
      }
      if (!taskSelectedReposMap[item.id]) {
        if (item.repo_ids && item.repo_ids.length > 0) {
          taskSelectedReposMap[item.id] = [...item.repo_ids];
        } else if (item.repo_id) {
          taskSelectedReposMap[item.id] = [item.repo_id];
        } else if (selectedProject.value?.repos) {
          taskSelectedReposMap[item.id] = selectedProject.value.repos.map((r) => r.id);
        } else {
          taskSelectedReposMap[item.id] = [];
        }
      }
      fetchTaskPrompts(item.id);
      fetchAllTaskLogsAndReports(item.id);
    }
  } catch (err) {
    console.error('Failed to fetch tasks:', err);
  }
}

function isTaskDevLogsExpanded(taskId: string): boolean {
  return expandedTaskDevLogs.value.has(taskId);
}

function toggleTaskDevLogs(taskId: string) {
  if (expandedTaskDevLogs.value.has(taskId)) {
    expandedTaskDevLogs.value.delete(taskId);
  } else {
    expandedTaskDevLogs.value.add(taskId);
    fetchTaskDevelopLogs(taskId);
  }
}

function isTaskTestReportsExpanded(taskId: string): boolean {
  return expandedTaskTestReports.value.has(taskId);
}

function toggleTaskTestReports(taskId: string) {
  if (expandedTaskTestReports.value.has(taskId)) {
    expandedTaskTestReports.value.delete(taskId);
  } else {
    expandedTaskTestReports.value.add(taskId);
    fetchTaskTestReports(taskId);
  }
}

async function fetchTaskDevelopLogs(taskId: string) {
  try {
    const logs = await api.listDevelopLogs(taskId);
    taskDevelopLogsMap[taskId] = logs;
    const latestUntested = await api.getLatestUntestedDevelopLog(taskId);
    taskUntestedDevLogMap[taskId] = latestUntested;
  } catch (err) {
    console.error('Failed to fetch develop logs for task:', taskId, err);
  }
}

async function fetchTaskTestReports(taskId: string) {
  try {
    const reports = await api.listTestReports(taskId);
    taskTestReportsMap[taskId] = reports;
  } catch (err) {
    console.error('Failed to fetch test reports for task:', taskId, err);
  }
}

async function fetchAllTaskLogsAndReports(taskId: string) {
  await Promise.all([
    fetchTaskDevelopLogs(taskId),
    fetchTaskTestReports(taskId),
  ]);
}

async function createRectificationTag(task: Task, item: TestRectificationItem) {
  const tagKey = `${task.id}-${item.title}`;
  taggingRectificationIds.value.add(tagKey);
  try {
    await api.createTag({
      target_type: 'test',
      target_id: task.id,
      name: item.title,
      color: 'terracotta',
      created_by: 'TestReportAI',
    });
    item.tag_created = true;
    await refreshTags();
  } catch (err) {
    alert('整改点一键打标签失败: ' + getErrorMessage(err));
  } finally {
    taggingRectificationIds.value.delete(tagKey);
  }
}

function isRectificationTagged(task: Task, title: string): boolean {
  const existingTags = allTags.value.filter(
    (t) => (t.target_id === task.id || t.target_id === task.requirement_id) && t.name === title && t.status === 'open'
  );
  return existingTags.length > 0;
}

// Save Requirement
async function saveRequirementChanges() {
  if (!selectedRequirement.value) return;
  savingRequirement.value = true;
  try {
    const updated = await api.updateRequirement(selectedRequirement.value.id, {
      title: requirementForm.title,
      content: requirementForm.content,
      priority: requirementForm.priority,
      status: requirementForm.status,
    });
    selectedRequirement.value = updated;
    requirementSavedNotice.value = true;
    setTimeout(() => {
      requirementSavedNotice.value = false;
    }, 2500);

    if (selectedProject.value) {
      loadRequirementsForProject(selectedProject.value.id);
    }
  } catch (err) {
    alert('保存需求失败: ' + getErrorMessage(err));
  } finally {
    savingRequirement.value = false;
  }
}

// --- Tag Actions ---
async function createRequirementTag() {
  if (!selectedRequirement.value || !newReqTagName.value.trim()) return;
  try {
    await api.createTag({
      target_type: 'requirement',
      target_id: selectedRequirement.value.id,
      name: newReqTagName.value.trim(),
      color: newReqTagColor.value,
      created_by: 'User',
    });
    newReqTagName.value = '';
    showAddReqTag.value = false;
    await refreshTags();
  } catch (err) {
    alert('创建标签失败: ' + getErrorMessage(err));
  }
}

async function createTaskTag(taskId: string) {
  if (!newTaskTagName.value.trim()) return;
  try {
    await api.createTag({
      target_type: 'task',
      target_id: taskId,
      name: newTaskTagName.value.trim(),
      color: 'sage',
      created_by: 'User',
    });
    newTaskTagName.value = '';
    activeTaskTagInputId.value = null;
    await refreshTags();
  } catch (err) {
    alert('创建任务标签失败: ' + getErrorMessage(err));
  }
}

async function createTestTag(taskId: string) {
  if (!newTestTagName.value.trim()) return;
  try {
    await api.createTag({
      target_type: 'test',
      target_id: taskId,
      name: newTestTagName.value.trim(),
      color: 'lavender',
      created_by: 'User',
    });
    newTestTagName.value = '';
    activeTestTagInputId.value = null;
    await refreshTags();
  } catch (err) {
    alert('创建测试标签失败: ' + getErrorMessage(err));
  }
}

async function closeTagAction(tagId: string) {
  try {
    await api.closeTag(tagId);
    await refreshTags();
  } catch (err) {
    alert('关闭标签失败: ' + getErrorMessage(err));
  }
}

async function reopenTagAction(tagId: string) {
  try {
    await api.reopenTag(tagId);
    await refreshTags();
  } catch (err) {
    alert('重新开启标签失败: ' + getErrorMessage(err));
  }
}

async function deleteTagAction(tagId: string) {
  if (!confirm('确定彻底删除该标签记录？')) return;
  try {
    await api.deleteTag(tagId);
    await refreshTags();
  } catch (err) {
    alert('删除标签失败: ' + getErrorMessage(err));
  }
}

async function rerunRequirementTag(tag: Tag) {
  try {
    const res = await api.rerunWithTag(tag.id, {
      tag_name: tag.name,
      user_input: `【携带需求标签重跑】Tag: ${tag.name}`,
    });
    if (res.success) {
      currentExecutionId.value = res.execution_id;
      activeActionType.value = 'develop';
      const targetTask = tasks.value.find((t) => t.id === res.task_id) || tasks.value[0] || null;
      currentExecutingTask.value = targetTask;
      openExecutionDrawer.value = true;
    }
  } catch (err) {
    alert('重跑标签失败: ' + getErrorMessage(err));
  }
}

async function rerunTaskTag(task: Task, tag: Tag) {
  try {
    const repoIds = taskSelectedReposMap[task.id] && taskSelectedReposMap[task.id].length > 0
      ? taskSelectedReposMap[task.id]
      : (task.repo_ids && task.repo_ids.length > 0 ? task.repo_ids : (task.repo_id ? [task.repo_id] : undefined));

    const res = await api.rerunWithTag(tag.id, {
      tag_name: tag.name,
      repo_ids: repoIds,
      user_input: taskInputs[task.id] || undefined,
    });
    if (res.success) {
      currentExecutionId.value = res.execution_id;
      activeActionType.value = task.task_type === 'test' ? 'test' : 'develop';
      currentExecutingTask.value = task;
      openExecutionDrawer.value = true;
      task.status = 'running';
    }
  } catch (err) {
    alert('重跑标签任务失败: ' + getErrorMessage(err));
  }
}

async function rerunTestTag(task: Task, tag: Tag) {
  try {
    const repoIds = taskSelectedReposMap[task.id] && taskSelectedReposMap[task.id].length > 0
      ? taskSelectedReposMap[task.id]
      : (task.repo_ids && task.repo_ids.length > 0 ? task.repo_ids : (task.repo_id ? [task.repo_id] : undefined));

    const input = taskInputs[task.id] || task.user_input || '请执行当前工程自动化测试套件与规范验证。';
    const testDirectives = `【自动化测试模式】针对代码改动在宿主机工作目录运行测试套件与规范验证:\n${input}`;

    const res = await api.rerunWithTag(tag.id, {
      tag_name: tag.name,
      repo_ids: repoIds,
      user_input: testDirectives,
    });
    if (res.success) {
      currentExecutionId.value = res.execution_id;
      activeActionType.value = 'test';
      currentExecutingTask.value = task;
      openExecutionDrawer.value = true;
      task.status = 'running';
    }
  } catch (err) {
    alert('重跑测试标签失败: ' + getErrorMessage(err));
  }
}

// --- SPEC TASK ACTION 1: 开发 (Develop) ---
async function runDevelopAction(task: Task, proj?: Project) {
  if (proj && (!selectedProject.value || selectedProject.value.id !== proj.id)) {
    selectedProject.value = proj;
  }
  runningTaskId.value = task.id;
  activeActionType.value = 'develop';
  currentExecutingTask.value = task;

  try {
    const input = taskInputs[task.id] || task.user_input || undefined;
    const repoIds = taskSelectedReposMap[task.id] && taskSelectedReposMap[task.id].length > 0
      ? taskSelectedReposMap[task.id]
      : (task.repo_ids && task.repo_ids.length > 0 ? task.repo_ids : (task.repo_id ? [task.repo_id] : undefined));

    // Compose prompt adhering strictly to 4-stage hierarchy + multi git
    await api.composePrompt(task.id, input, repoIds, undefined, true);

    // Run task with Pi Agent harness on local host across all selected repos
    const res = await api.runTask(task.id, input, undefined, undefined, repoIds, undefined, {
      task_type: 'develop',
    });
    if (res.success) {
      currentExecutionId.value = res.execution_id;
      openExecutionDrawer.value = true;
      task.status = 'running';
    }
  } catch (err) {
    alert('启动开发任务失败: ' + getErrorMessage(err));
  } finally {
    runningTaskId.value = null;
  }
}

// --- SPEC TASK ACTION 2: 测试 (Test) ---
async function runTestAction(task: Task, proj?: Project) {
  if (proj && (!selectedProject.value || selectedProject.value.id !== proj.id)) {
    selectedProject.value = proj;
  }

  // Check for latest untested develop log
  try {
    const latestUntested = await api.getLatestUntestedDevelopLog(task.id);
    taskUntestedDevLogMap[task.id] = latestUntested;

    if (!latestUntested) {
      alert(
        '⚠️ 当前任务暂无未测试的开发记录！\n\n测试必须针对最新未测试的开发结果。\n请先点击「🌿 开发」完成代码修改并生成开发记录，然后再执行测试。'
      );
      return;
    }

    runningTaskId.value = task.id;
    activeActionType.value = 'test';
    currentExecutingTask.value = task;

    const input = taskInputs[task.id] || task.user_input || '请针对最新开发记录执行自动化测试套件与规范验证。';
    const checklistText = latestUntested.checklist && latestUntested.checklist.length > 0
      ? latestUntested.checklist.map((c) => `- [ ] ${c}`).join('\n')
      : '- [ ] 验证代码改动与核心功能正常运行\n- [ ] 运行自动化测试套件确保无回归';

    const testDirectives = `【自动化测试模式 - 针对最新开发记录验证】\n关联开发记录: ${latestUntested.id} (执行于: ${formatTime(latestUntested.created_at)})\n关键改动信息概要:\n${latestUntested.summary}\n\n需要验证的验收清单:\n${checklistText}\n\n附加测试指令:\n${input}`;

    const repoIds = taskSelectedReposMap[task.id] && taskSelectedReposMap[task.id].length > 0
      ? taskSelectedReposMap[task.id]
      : (task.repo_ids && task.repo_ids.length > 0 ? task.repo_ids : (task.repo_id ? [task.repo_id] : undefined));

    // Compose prompt with test instructions adhering to prompt inheritance
    await api.composePrompt(task.id, testDirectives, repoIds, undefined, true);

    // Run task with Pi Agent across all selected repos
    const res = await api.runTask(task.id, testDirectives, undefined, undefined, repoIds, undefined, {
      task_type: 'test',
      tested_develop_log_id: latestUntested.id,
    });
    if (res.success) {
      currentExecutionId.value = res.execution_id;
      openExecutionDrawer.value = true;
      task.status = 'running';
    }
  } catch (err) {
    alert('启动测试任务失败: ' + getErrorMessage(err));
  } finally {
    runningTaskId.value = null;
  }
}

function onTaskExecutionFinished(status: Task['status']) {
  if (currentExecutingTask.value) {
    currentExecutingTask.value.status = status;
  }
  if (selectedRequirement.value) {
    fetchTasksForRequirement(selectedRequirement.value.id);
    refreshTags();
  }
  if (currentExecutingTask.value) {
    fetchAllTaskLogsAndReports(currentExecutingTask.value.id);
  }
}

function getTaskStatusLabel(status: string): string {
  switch (status) {
    case 'running':
      return '⚡ 运行中';
    case 'success':
      return '✓ 成功';
    case 'failed':
      return '✕ 失败';
    case 'cancelled':
      return '⏹ 已取消';
    default:
      return '待执行';
  }
}

function formatTime(iso: string) {
  if (!iso) return '';
  const d = new Date(iso);
  return d.toLocaleString();
}

// --- Prompt CRUD ---
function openAddPrompt(ownerType: 'project' | 'requirement' | 'task', ownerId: string) {
  editingPrompt.value = null;
  promptModalOwnerType.value = ownerType;
  promptModalOwnerId.value = ownerId;
  openPromptModal.value = true;
}

function editPrompt(p: Prompt, ownerType: 'project' | 'requirement' | 'task', ownerId: string) {
  editingPrompt.value = p;
  promptModalOwnerType.value = ownerType;
  promptModalOwnerId.value = ownerId;
  openPromptModal.value = true;
}

async function onPromptSaved(content: string) {
  openPromptModal.value = false;
  try {
    if (editingPrompt.value) {
      await api.updatePrompt(editingPrompt.value.id, { content });
    } else {
      await api.createPrompt({
        owner_type: promptModalOwnerType.value,
        owner_id: promptModalOwnerId.value,
        content,
      });
    }

    if (promptModalOwnerType.value === 'requirement' && selectedRequirement.value) {
      await fetchRequirementPrompts(selectedRequirement.value.id);
    } else if (promptModalOwnerType.value === 'project' && selectedProject.value) {
      await fetchProjectPrompts(selectedProject.value.id);
    } else if (promptModalOwnerType.value === 'task') {
      await fetchTaskPrompts(promptModalOwnerId.value);
    }
  } catch (err) {
    alert('保存提示词失败: ' + getErrorMessage(err));
  }
}

async function deletePrompt(id: string, ownerType: string, ownerId: string) {
  if (!confirm('确定删除此条固定提示词？')) return;
  try {
    await api.deletePrompt(id);
    if (ownerType === 'requirement') {
      await fetchRequirementPrompts(ownerId);
    } else if (ownerType === 'project') {
      await fetchProjectPrompts(ownerId);
    } else if (ownerType === 'task') {
      await fetchTaskPrompts(ownerId);
    }
  } catch (err) {
    alert('删除失败: ' + getErrorMessage(err));
  }
}

async function movePrompt(index: number, delta: number, list: Prompt[], ownerType: 'project' | 'requirement' | 'task', ownerId: string) {
  const newIndex = index + delta;
  if (newIndex < 0 || newIndex >= list.length) return;

  const copy = [...list];
  const [removed] = copy.splice(index, 1);
  copy.splice(newIndex, 0, removed);

  try {
    await api.reorderPrompts({
      owner_type: ownerType,
      owner_id: ownerId,
      prompt_ids: copy.map((p) => p.id),
    });

    if (ownerType === 'requirement') {
      await fetchRequirementPrompts(ownerId);
    } else if (ownerType === 'project') {
      await fetchProjectPrompts(ownerId);
    } else if (ownerType === 'task') {
      await fetchTaskPrompts(ownerId);
    }
  } catch (err) {
    alert('排序调整失败: ' + getErrorMessage(err));
  }
}

// --- Project & Requirement & Task Creation ---
function openCreateNewProjectModal() {
  projectToEdit.value = null;
  openCreateProject.value = true;
}

function openEditProject(project: Project) {
  projectToEdit.value = project;
  openCreateProject.value = true;
}

function closeProjectModal() {
  openCreateProject.value = false;
  projectToEdit.value = null;
}

async function onUpdateProject(projectId: string, payload: UpdateProjectRequest) {
  closeProjectModal();
  try {
    const updated = await api.updateProject(projectId, payload);
    const idx = projects.value.findIndex((p) => p.id === projectId);
    if (idx >= 0) {
      projects.value[idx] = updated;
    }
    if (selectedProject.value?.id === projectId) {
      selectedProject.value = updated;
    }
    await loadRequirementsForProject(projectId);
  } catch (err) {
    alert('更新项目配置失败: ' + getErrorMessage(err));
  }
}

async function onSyncProjectGit(projectId: string) {
  syncingProjectId.value = projectId;
  try {
    const results = await api.syncProjectGit(projectId);
    const summary = results.map((r) => `[${r.label}] ${r.message}`).join('\n');
    alert(`🌿 项目代码库同步完成:\n${summary}`);
    if (selectedProject.value) {
      selectedProject.value = await api.getProject(projectId);
    }
  } catch (err) {
    alert('同步项目代码库失败: ' + getErrorMessage(err));
  } finally {
    syncingProjectId.value = null;
  }
}

async function onSyncRepoGit(projectId: string, repoId: string) {
  syncingRepoId.value = repoId;
  try {
    const res = await api.syncProjectRepoGit(projectId, repoId);
    alert(`🌿 代码库 [${res.label}] 同步结果: ${res.message}`);
    if (selectedProject.value) {
      selectedProject.value = await api.getProject(projectId);
    }
  } catch (err) {
    alert('同步代码库失败: ' + getErrorMessage(err));
  } finally {
    syncingRepoId.value = null;
  }
}

async function onCreateProject(payload: CreateProjectRequest) {
  openCreateProject.value = false;
  projectToEdit.value = null;
  try {
    const created = await api.createProject(payload);
    projects.value.unshift(created);
    expandedProjectIds.value.add(created.id);
    await loadRequirementsForProject(created.id);
    selectProject(created);
  } catch (err) {
    alert('创建项目失败: ' + getErrorMessage(err));
  }
}

function openAddRequirementFor(project: Project) {
  targetProjectId.value = project.id;
  targetProjectName.value = project.name;
  openCreateRequirement.value = true;
}

function openAddTaskFor(project: Project, req: Requirement) {
  selectedProject.value = project;
  modalRequirementOverride.value = req;
  openCreateTask.value = true;
}

async function onCreateRequirement(payload: CreateRequirementRequest & { initial_prompts?: string[] }) {
  openCreateRequirement.value = false;
  try {
    const created = await api.createRequirement({
      project_id: payload.project_id,
      title: payload.title,
      content: payload.content,
      priority: payload.priority,
      status: payload.status,
    });

    if (payload.initial_prompts && payload.initial_prompts.length > 0) {
      for (const [idx, sp] of payload.initial_prompts.entries()) {
        try {
          await api.createPrompt({
            owner_type: 'requirement',
            owner_id: created.id,
            sort_order: idx,
            content: sp,
          });
        } catch (err) {
          console.warn('Failed to insert initial prompt:', err);
        }
      }
    }

    await loadRequirementsForProject(payload.project_id);
    expandedProjectIds.value.add(payload.project_id);

    const proj = projects.value.find((p) => p.id === payload.project_id);
    if (proj) {
      selectRequirement(created, proj);
    }
  } catch (err) {
    alert('添加需求失败: ' + getErrorMessage(err));
  }
}

async function onCreateTask(payload: CreateTaskRequest) {
  openCreateTask.value = false;
  try {
    await api.createTask(payload);
    modalRequirementOverride.value = null;
    if (payload.requirement_id) {
      await loadTasksForRequirement(payload.requirement_id);
    }
    if (selectedRequirement.value && selectedRequirement.value.id === payload.requirement_id) {
      await fetchTasksForRequirement(selectedRequirement.value.id);
    }
  } catch (err) {
    alert('新建任务失败: ' + getErrorMessage(err));
  }
}

function onSettingsSaved(updated: MaskedSettings) {
  settings.value = updated;
}
</script>