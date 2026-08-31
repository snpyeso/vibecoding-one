<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-slate-950/80 backdrop-blur-sm">
    <div class="bg-slate-900 border border-slate-800 rounded-xl shadow-2xl max-w-2xl w-full overflow-hidden flex flex-col max-h-[88vh]">
      <!-- Header -->
      <div class="px-6 py-4 border-b border-slate-800 flex items-center justify-between bg-slate-900/50">
        <div class="flex items-center space-x-2">
          <span class="text-xl">📝</span>
          <div>
            <h3 class="text-base font-semibold text-slate-100 flex items-center space-x-2">
              <span>{{ ownerTypeName }}提示词管理 (Multi-Prompts)</span>
              <span class="text-xs px-2 py-0.5 rounded font-normal font-mono" :class="ownerBadgeClass">
                {{ ownerTypeName }}
              </span>
            </h3>
            <p class="text-xs text-slate-400 mt-0.5 truncate max-w-md" :title="ownerTitle">
              所属目标: <span class="text-slate-200 font-medium">{{ ownerTitle }}</span> (ID: {{ ownerId }})
            </p>
          </div>
        </div>
        <button @click="close" class="text-slate-400 hover:text-slate-200 p-1 rounded-lg hover:bg-slate-800">
          ✕
        </button>
      </div>

      <!-- Body -->
      <div class="p-6 overflow-y-auto space-y-4 flex-1">
        <!-- Action Bar: Add Prompt -->
        <div class="flex items-center justify-between">
          <span class="text-xs text-slate-400">
            共 <strong class="text-emerald-400">{{ prompts.length }}</strong> 条专属提示词（按装配顺序排列）
          </span>
          <button
            v-if="!showAddForm"
            @click="openAddForm"
            class="px-3 py-1.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white text-xs font-medium transition-colors shadow-sm flex items-center space-x-1"
          >
            <span>+ 添加提示词</span>
          </button>
        </div>

        <!-- Add/Edit Form Box -->
        <div v-if="showAddForm || editingPromptId" class="bg-slate-950 p-4 rounded-xl border border-slate-800 space-y-3">
          <div class="flex items-center justify-between">
            <span class="text-xs font-semibold text-slate-200">
              {{ editingPromptId ? '编辑提示词' : '新增提示词' }}
            </span>
            <button @click="cancelForm" class="text-slate-500 hover:text-slate-300 text-xs">取消</button>
          </div>
          <textarea
            v-model="formContent"
            rows="3"
            placeholder="输入具体的工程指令、技术规范、测试准则或约束条件..."
            class="w-full bg-slate-900 border border-slate-800 rounded-lg p-3 text-xs text-slate-200 font-mono focus:outline-none focus:border-emerald-500 resize-none"
          ></textarea>
          <div class="flex justify-end space-x-2">
            <button
              @click="cancelForm"
              class="px-3 py-1.5 rounded-lg text-xs text-slate-400 hover:bg-slate-800"
            >
              取消
            </button>
            <button
              @click="savePrompt"
              :disabled="saving || !formContent.trim()"
              class="px-4 py-1.5 rounded-lg text-xs bg-emerald-600 hover:bg-emerald-500 text-white font-medium disabled:opacity-50"
            >
              {{ saving ? '保存中...' : '保存提示词' }}
            </button>
          </div>
        </div>

        <!-- Loading State -->
        <div v-if="loading" class="text-center py-12 text-slate-500 text-xs">
          正在加载提示词列表...
        </div>

        <!-- Empty State -->
        <div v-else-if="prompts.length === 0 && !showAddForm" class="text-center py-12 bg-slate-950/40 border border-slate-800/60 rounded-xl p-6">
          <span class="text-2xl block mb-2">📋</span>
          <p class="text-slate-300 text-xs font-medium">暂无专属提示词</p>
          <p class="text-slate-500 text-[11px] mt-1 mb-3">您可以添加多条提示词，它们将在流水线中自动组合装配。</p>
          <button @click="openAddForm" class="px-3 py-1.5 rounded-lg bg-emerald-600 text-white text-xs">
            + 立即添加第一条
          </button>
        </div>

        <!-- Prompts List with Reordering -->
        <div v-else class="space-y-3">
          <div
            v-for="(p, index) in prompts"
            :key="p.id"
            class="bg-slate-950/80 border border-slate-800 hover:border-slate-700/80 rounded-xl p-4 transition-all flex flex-col justify-between"
          >
            <div class="flex items-start justify-between gap-2">
              <div class="flex items-center space-x-2">
                <span class="px-2 py-0.5 rounded bg-slate-800 text-slate-300 font-mono text-[11px] font-bold">
                  #{{ index + 1 }}
                </span>
                <span class="text-[11px] text-slate-500 font-mono">ID: {{ p.id }}</span>
              </div>

              <!-- Reorder & Action Buttons -->
              <div class="flex items-center space-x-1">
                <!-- Move Up -->
                <button
                  @click="movePrompt(index, -1)"
                  :disabled="index === 0"
                  class="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-800 disabled:opacity-25"
                  title="上移"
                >
                  ⬆️
                </button>
                <!-- Move Down -->
                <button
                  @click="movePrompt(index, 1)"
                  :disabled="index === prompts.length - 1"
                  class="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-800 disabled:opacity-25"
                  title="下移"
                >
                  ⬇️
                </button>
                <!-- Edit -->
                <button
                  @click="startEditPrompt(p)"
                  class="p-1 rounded text-slate-400 hover:text-slate-200 hover:bg-slate-800"
                  title="编辑"
                >
                  ✏️
                </button>
                <!-- Delete -->
                <button
                  @click="deletePrompt(p.id)"
                  class="p-1 rounded text-slate-400 hover:text-red-400 hover:bg-slate-800"
                  title="删除"
                >
                  🗑️
                </button>
              </div>
            </div>

            <!-- Content -->
            <div class="mt-2.5 text-xs text-slate-200 whitespace-pre-wrap font-mono leading-relaxed bg-slate-900/90 p-3 rounded-lg border border-slate-800/60">
              {{ p.content }}
            </div>

            <div class="mt-2 flex items-center justify-between text-[11px] text-slate-500">
              <span>更新时间: {{ new Date(p.updated_at).toLocaleString() }}</span>
              <button @click="copyText(p.content)" class="hover:text-emerald-400 transition-colors">
                复制内容
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <div class="px-6 py-3.5 border-t border-slate-800 flex items-center justify-between bg-slate-900/50 text-xs">
        <span class="text-slate-500">
          提示词调整后将自动按顺序合并入后续任务装配流水线
        </span>
        <button
          @click="close"
          class="px-4 py-2 rounded-lg bg-slate-800 text-slate-200 hover:bg-slate-700 transition-colors"
        >
          关闭
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { api } from '../api/client';
import type { Prompt } from '../types';

const props = defineProps<{
  isOpen: boolean;
  ownerType: 'project' | 'requirement' | 'task';
  ownerId: string;
  ownerTitle?: string;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'updated'): void;
}>();

const prompts = ref<Prompt[]>([]);
const loading = ref(false);
const saving = ref(false);

const showAddForm = ref(false);
const editingPromptId = ref<string | null>(null);
const formContent = ref('');

const ownerTypeName = computed(() => {
  switch (props.ownerType) {
    case 'project':
      return '项目级';
    case 'requirement':
      return '需求级';
    case 'task':
      return '任务级';
    default:
      return '';
  }
});

const ownerBadgeClass = computed(() => {
  switch (props.ownerType) {
    case 'project':
      return 'bg-blue-500/10 text-blue-400 border border-blue-500/20';
    case 'requirement':
      return 'bg-purple-500/10 text-purple-400 border border-purple-500/20';
    case 'task':
      return 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20';
    default:
      return 'bg-slate-800 text-slate-300';
  }
});

watch(
  () => [props.isOpen, props.ownerId, props.ownerType],
  async ([open, id]) => {
    if (open && id) {
      showAddForm.value = false;
      editingPromptId.value = null;
      formContent.value = '';
      await fetchPrompts();
    }
  }
);

async function fetchPrompts() {
  if (!props.ownerId) return;
  loading.value = true;
  try {
    prompts.value = await api.listPrompts(props.ownerType, props.ownerId);
  } catch (err) {
    console.error('获取提示词失败:', err);
  } finally {
    loading.value = false;
  }
}

function openAddForm() {
  editingPromptId.value = null;
  formContent.value = '';
  showAddForm.value = true;
}

function startEditPrompt(p: Prompt) {
  showAddForm.value = false;
  editingPromptId.value = p.id;
  formContent.value = p.content;
}

function cancelForm() {
  showAddForm.value = false;
  editingPromptId.value = null;
  formContent.value = '';
}

async function savePrompt() {
  if (!formContent.value.trim()) return;
  saving.value = true;
  try {
    if (editingPromptId.value) {
      await api.updatePrompt(editingPromptId.value, {
        content: formContent.value.trim(),
      });
    } else {
      await api.createPrompt({
        owner_type: props.ownerType,
        owner_id: props.ownerId,
        content: formContent.value.trim(),
        sort_order: prompts.value.length,
      });
    }
    cancelForm();
    await fetchPrompts();
    emit('updated');
  } catch (err: any) {
    alert('保存失败: ' + (err.message || err));
  } finally {
    saving.value = false;
  }
}

async function deletePrompt(id: string) {
  if (!confirm('确定要删除该提示词吗？')) return;
  try {
    await api.deletePrompt(id);
    await fetchPrompts();
    emit('updated');
  } catch (err: any) {
    alert('删除失败: ' + (err.message || err));
  }
}

async function movePrompt(index: number, delta: number) {
  const newIndex = index + delta;
  if (newIndex < 0 || newIndex >= prompts.value.length) return;

  const list = [...prompts.value];
  const [removed] = list.splice(index, 1);
  list.splice(newIndex, 0, removed);

  const promptIds = list.map((p) => p.id);
  try {
    await api.reorderPrompts({
      owner_type: props.ownerType,
      owner_id: props.ownerId,
      prompt_ids: promptIds,
    });
    await fetchPrompts();
    emit('updated');
  } catch (err: any) {
    alert('调整顺序失败: ' + (err.message || err));
  }
}

async function copyText(text: string) {
  await navigator.clipboard.writeText(text);
  alert('提示词内容已复制！');
}

function close() {
  emit('close');
}
</script>
