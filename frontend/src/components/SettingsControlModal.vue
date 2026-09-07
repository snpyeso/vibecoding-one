<template>
  <div v-if="isOpen" class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-ink-900/60 backdrop-blur-sm">
    <div class="bg-paper-50 ink-card-lg max-w-2xl w-full p-6 text-ink-900 relative max-h-[90vh] overflow-y-auto">
      <!-- Close Button -->
      <button
        @click="close"
        class="absolute top-4 right-4 w-8 h-8 rounded-full ink-btn-sm bg-paper-100 flex items-center justify-center text-ink-700 hover:text-ink-900"
        title="关闭"
      >
        ✕
      </button>

      <!-- Modal Header -->
      <div class="flex items-center space-x-3 mb-6 pb-3 border-b-2 border-ink-800">
        <div class="w-10 h-10 rounded-xl wash-ochre ink-card-sm flex items-center justify-center text-xl">
          ⚙️
        </div>
        <div>
          <h2 class="text-lg font-bold font-serif text-ink-900 flex items-center space-x-2">
            <span>驾驶舱设置与 API 密钥</span>
          </h2>
          <p class="text-xs text-ink-500 font-mono">
            宿主机本地 Pi RPC • 安全密钥脱敏保护 • 服务端持久化
          </p>
        </div>
      </div>

      <!-- Settings Content -->
      <div class="space-y-6 text-sm">
        <!-- Default Provider Selector -->
        <div class="p-4 rounded-xl wash-parchment ink-card-sm">
          <label class="block font-bold mb-2 text-ink-800">
            🎯 默认 AI 服务提供商
          </label>
          <div class="grid grid-cols-3 gap-3">
            <button
              type="button"
              @click="form.default_provider = 'openai'"
              :class="[
                'p-2.5 rounded-lg ink-btn-sm text-center text-xs flex flex-col items-center justify-center space-y-1',
                form.default_provider === 'openai' ? 'wash-indigo-btn font-bold' : 'bg-paper-100 text-ink-600'
              ]"
            >
              <span class="text-base">🟢</span>
              <span>OpenAI 协议</span>
            </button>
            <button
              type="button"
              @click="form.default_provider = 'gemini'"
              :class="[
                'p-2.5 rounded-lg ink-btn-sm text-center text-xs flex flex-col items-center justify-center space-y-1',
                form.default_provider === 'gemini' ? 'wash-sage-btn font-bold' : 'bg-paper-100 text-ink-600'
              ]"
            >
              <span class="text-base">✨</span>
              <span>Google Gemini</span>
            </button>
            <button
              type="button"
              @click="form.default_provider = 'custom'"
              :class="[
                'p-2.5 rounded-lg ink-btn-sm text-center text-xs flex flex-col items-center justify-center space-y-1',
                form.default_provider === 'custom' ? 'wash-ochre-btn font-bold' : 'bg-paper-100 text-ink-600'
              ]"
            >
              <span class="text-base">⚡</span>
              <span>自定义 (DeepSeek等)</span>
            </button>
          </div>
        </div>

        <!-- OpenAI Settings -->
        <div class="p-4 rounded-xl bg-paper-100 ink-card-sm space-y-3">
          <div class="flex items-center justify-between font-bold text-ink-800 border-b border-ink-300 pb-1.5">
            <span class="flex items-center space-x-1.5">
              <span>🟢</span>
              <span>OpenAI API 配置</span>
            </span>
            <span v-if="settings?.openai_has_key" class="text-[11px] font-normal px-2 py-0.5 rounded wash-sage border border-wash-sage-border">
              ✓ 服务端已保存密钥
            </span>
          </div>
          <div>
            <label class="block text-xs font-semibold mb-1 text-ink-700">API Key</label>
            <input
              v-model="form.openai_api_key"
              type="password"
              :placeholder="settings?.openai_api_key_masked || 'sk-...'"
              class="w-full px-3 py-1.5 text-xs ink-input"
            />
          </div>
          <div class="grid grid-cols-2 gap-3">
            <div>
              <label class="block text-xs font-semibold mb-1 text-ink-700">Base URL</label>
              <input
                v-model="form.openai_base_url"
                type="text"
                placeholder="https://api.openai.com/v1"
                class="w-full px-3 py-1.5 text-xs ink-input"
              />
            </div>
            <div>
              <label class="block text-xs font-semibold mb-1 text-ink-700">模型名称 (Model)</label>
              <input
                v-model="form.openai_model"
                type="text"
                placeholder="gpt-4o"
                class="w-full px-3 py-1.5 text-xs ink-input"
              />
            </div>
          </div>
          <div class="flex justify-end pt-1">
            <button
              type="button"
              @click="testConn('openai')"
              :disabled="testingProvider === 'openai'"
              class="px-2.5 py-1 text-xs ink-btn-sm wash-indigo-btn"
            >
              {{ testingProvider === 'openai' ? '测试中...' : '🔌 测试 OpenAI 连通性' }}
            </button>
          </div>
        </div>

        <!-- Gemini Settings -->
        <div class="p-4 rounded-xl bg-paper-100 ink-card-sm space-y-3">
          <div class="flex items-center justify-between font-bold text-ink-800 border-b border-ink-300 pb-1.5">
            <span class="flex items-center space-x-1.5">
              <span>✨</span>
              <span>Google Gemini API 配置</span>
            </span>
            <span v-if="settings?.gemini_has_key" class="text-[11px] font-normal px-2 py-0.5 rounded wash-sage border border-wash-sage-border">
              ✓ 服务端已保存密钥
            </span>
          </div>
          <div>
            <label class="block text-xs font-semibold mb-1 text-ink-700">API Key</label>
            <input
              v-model="form.gemini_api_key"
              type="password"
              :placeholder="settings?.gemini_api_key_masked || 'AIza...'"
              class="w-full px-3 py-1.5 text-xs ink-input"
            />
          </div>
          <div class="grid grid-cols-2 gap-3">
            <div>
              <label class="block text-xs font-semibold mb-1 text-ink-700">Base URL</label>
              <input
                v-model="form.gemini_base_url"
                type="text"
                placeholder="https://generativelanguage.googleapis.com"
                class="w-full px-3 py-1.5 text-xs ink-input"
              />
            </div>
            <div>
              <label class="block text-xs font-semibold mb-1 text-ink-700">模型名称 (Model)</label>
              <input
                v-model="form.gemini_model"
                type="text"
                placeholder="gemini-2.5-flash"
                class="w-full px-3 py-1.5 text-xs ink-input"
              />
            </div>
          </div>
          <div class="flex justify-end pt-1">
            <button
              type="button"
              @click="testConn('gemini')"
              :disabled="testingProvider === 'gemini'"
              class="px-2.5 py-1 text-xs ink-btn-sm wash-sage-btn"
            >
              {{ testingProvider === 'gemini' ? '测试中...' : '🔌 测试 Gemini 连通性' }}
            </button>
          </div>
        </div>

        <!-- Custom Provider Settings -->
        <div class="p-4 rounded-xl bg-paper-100 ink-card-sm space-y-3">
          <div class="flex items-center justify-between font-bold text-ink-800 border-b border-ink-300 pb-1.5">
            <span class="flex items-center space-x-1.5">
              <span>⚡</span>
              <span>自定义提供商 (DeepSeek / 兼容接口)</span>
            </span>
            <span v-if="settings?.custom_has_key" class="text-[11px] font-normal px-2 py-0.5 rounded wash-sage border border-wash-sage-border">
              ✓ 服务端已保存密钥
            </span>
          </div>
          <div class="grid grid-cols-2 gap-3">
            <div>
              <label class="block text-xs font-semibold mb-1 text-ink-700">提供商名称</label>
              <input
                v-model="form.custom_provider_name"
                type="text"
                placeholder="DeepSeek"
                class="w-full px-3 py-1.5 text-xs ink-input"
              />
            </div>
            <div>
              <label class="block text-xs font-semibold mb-1 text-ink-700">模型名称 (Model)</label>
              <input
                v-model="form.custom_model"
                type="text"
                placeholder="deepseek-chat"
                class="w-full px-3 py-1.5 text-xs ink-input"
              />
            </div>
          </div>
          <div>
            <label class="block text-xs font-semibold mb-1 text-ink-700">API Key</label>
            <input
              v-model="form.custom_api_key"
              type="password"
              :placeholder="settings?.custom_api_key_masked || 'sk-...'"
              class="w-full px-3 py-1.5 text-xs ink-input"
            />
          </div>
          <div>
            <label class="block text-xs font-semibold mb-1 text-ink-700">Base URL</label>
            <input
              v-model="form.custom_base_url"
              type="text"
              placeholder="https://api.deepseek.com/v1"
              class="w-full px-3 py-1.5 text-xs ink-input"
            />
          </div>
          <div class="flex justify-end pt-1">
            <button
              type="button"
              @click="testConn('custom')"
              :disabled="testingProvider === 'custom'"
              class="px-2.5 py-1 text-xs ink-btn-sm wash-ochre-btn"
            >
              {{ testingProvider === 'custom' ? '测试中...' : '🔌 测试自定义接口连通性' }}
            </button>
          </div>
        </div>

        <!-- GitLab & Git SSH Settings -->
        <div class="p-4 rounded-xl bg-paper-100 ink-card-sm space-y-3 border-2 border-ink-800">
          <div class="flex items-center justify-between font-bold text-ink-800 border-b border-ink-300 pb-1.5">
            <span class="flex items-center space-x-1.5">
              <span>🦊</span>
              <span>GitLab / Git SSH 认证配置 (GIT_SSH_COMMAND)</span>
            </span>
            <span v-if="settings?.ssh_has_key_path" class="text-[11px] font-normal px-2 py-0.5 rounded wash-sage border border-wash-sage-border">
              ✓ 已配置私钥路径
            </span>
            <span v-else class="text-[11px] font-normal px-2 py-0.5 rounded wash-indigo border border-wash-indigo-border">
              优先使用宿主机 ssh-agent
            </span>
          </div>

          <div>
            <label class="block text-xs font-semibold mb-1 text-ink-700">
              SSH 私钥文件路径 (SSH Private Key PATH)
            </label>
            <input
              v-model="form.ssh_key_path"
              type="text"
              placeholder="~/.ssh/id_ed25519 或 ~/.ssh/id_rsa (留空则优先使用宿主机 ssh-agent)"
              class="w-full px-3 py-1.5 text-xs ink-input font-mono"
            />
            <p class="text-[11px] text-ink-500 font-serif mt-1">
              * 填入宿主机私钥绝对或波浪号路径（如 <code class="font-mono bg-paper-200 px-1 py-0.2 rounded">~/.ssh/id_ed25519</code>），系统将使用 <code class="font-mono bg-paper-200 px-1 py-0.2 rounded">IdentitiesOnly=yes</code> 隔离认证。留空则直接借助宿主机后台运行的 <code class="font-mono bg-paper-200 px-1 py-0.2 rounded">ssh-agent</code>。服务端绝不记录或传输私钥明文。
            </p>
          </div>

          <div>
            <label class="block text-xs font-semibold mb-1 text-ink-700">
              Known Hosts 文件路径 (可选)
            </label>
            <input
              v-model="form.known_hosts_path"
              type="text"
              placeholder="~/.ssh/known_hosts (可选，用于严格主机验证)"
              class="w-full px-3 py-1.5 text-xs ink-input font-mono"
            />
          </div>

          <!-- Test SSH Connection Bar -->
          <div class="p-2.5 rounded-lg bg-paper-50 ink-card-sm flex flex-col sm:flex-row items-center justify-between gap-2 border border-ink-300">
            <div class="flex items-center space-x-2 w-full sm:w-auto flex-1">
              <span class="text-xs font-semibold text-ink-700 whitespace-nowrap">测试目标:</span>
              <input
                v-model="sshTestHost"
                type="text"
                placeholder="git@gitlab.com 或 git@gitlab.example.com"
                class="w-full px-2 py-1 text-xs ink-input font-mono"
              />
            </div>
            <button
              type="button"
              @click="testSshConn"
              :disabled="testingSsh"
              class="px-3 py-1 text-xs ink-btn-sm wash-indigo-btn whitespace-nowrap font-bold"
            >
              {{ testingSsh ? '连接测试中...' : '🔌 测试 GitLab SSH 握手' }}
            </button>
          </div>
        </div>

        <!-- Auto Commit Option -->
        <div class="flex items-center justify-between p-3 rounded-xl bg-paper-100 ink-card-sm">
          <div>
            <span class="font-bold text-ink-800">Git 自动提交代码 (Auto-commit)</span>
            <p class="text-xs text-ink-500">当 Pi Agent 完成代码变更后自动生成 Git Commit</p>
          </div>
          <input
            type="checkbox"
            v-model="form.auto_commit"
            class="w-5 h-5 rounded accent-ink-800 cursor-pointer"
          />
        </div>

        <!-- Connection Test Result Notice -->
        <div
          v-if="testResult"
          :class="[
            'p-3 rounded-xl ink-card-sm text-xs',
            testResult.success ? 'wash-sage text-wash-sage-text' : 'wash-terracotta text-wash-terracotta-text'
          ]"
        >
          <div class="font-bold mb-0.5">
            {{ testResult.success ? '✓ 接口连通性测试通过' : '✗ 接口连通性测试失败' }}
          </div>
          <div>{{ testResult.message }}</div>
        </div>
      </div>

      <!-- Modal Footer -->
      <div class="mt-6 pt-4 border-t-2 border-ink-800 flex items-center justify-between">
        <span class="text-xs text-ink-500">
          * 密钥仅留存后端数据库，传输过程自动加密
        </span>
        <div class="flex items-center space-x-3">
          <button
            type="button"
            @click="close"
            class="px-4 py-1.5 text-xs ink-btn-sm bg-paper-200 text-ink-700"
          >
            取消
          </button>
          <button
            type="button"
            @click="saveSettings"
            :disabled="saving"
            class="px-5 py-1.5 text-xs ink-btn wash-sage-btn font-bold text-ink-900"
          >
            {{ saving ? '保存中...' : '💾 保存设置' }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, watch } from 'vue';
import { api } from '../api/client';
import type { MaskedSettings, TestConnectionResponse, UpdateSettingsRequest } from '../types';
import { getErrorMessage } from '../utils/errors';

const props = defineProps<{
  isOpen: boolean;
  settings: MaskedSettings | null;
}>();

const emit = defineEmits<{
  (e: 'close'): void;
  (e: 'saved', updated: MaskedSettings): void;
}>();

const saving = ref(false);
const testingProvider = ref<string | null>(null);
const testingSsh = ref(false);
const testResult = ref<TestConnectionResponse | null>(null);
const sshTestHost = ref('git@gitlab.com');

const form = reactive<UpdateSettingsRequest>({
  default_provider: 'openai',
  auto_commit: false,
  openai_api_key: '',
  openai_base_url: '',
  openai_model: '',
  gemini_api_key: '',
  gemini_base_url: '',
  gemini_model: '',
  custom_provider_name: '',
  custom_api_key: '',
  custom_base_url: '',
  custom_model: '',
  ssh_key_path: '',
  known_hosts_path: '',
});

watch(
  () => props.settings,
  (s) => {
    if (s) {
      form.default_provider = s.default_provider || 'openai';
      form.auto_commit = s.auto_commit || false;
      form.openai_base_url = s.openai_base_url || 'https://api.openai.com/v1';
      form.openai_model = s.openai_model || 'gpt-4o';
      form.gemini_base_url = s.gemini_base_url || 'https://generativelanguage.googleapis.com';
      form.gemini_model = s.gemini_model || 'gemini-2.5-flash';
      form.custom_provider_name = s.custom_provider_name || 'DeepSeek';
      form.custom_base_url = s.custom_base_url || 'https://api.deepseek.com/v1';
      form.custom_model = s.custom_model || 'deepseek-chat';
      form.ssh_key_path = s.ssh_key_path || '';
      form.known_hosts_path = s.known_hosts_path || '';
      form.openai_api_key = '';
      form.gemini_api_key = '';
      form.custom_api_key = '';
    }
  },
  { immediate: true }
);

async function testSshConn() {
  testingSsh.value = true;
  testResult.value = null;

  try {
    const res = await api.testSshConnection({
      host: sshTestHost.value.trim() || 'git@gitlab.com',
      ssh_key_path: form.ssh_key_path ? form.ssh_key_path.trim() : undefined,
      known_hosts_path: form.known_hosts_path ? form.known_hosts_path.trim() : undefined,
    });
    testResult.value = {
      success: res.success,
      message: `${res.message} [SSH指令: ${res.resolved_ssh_command || 'ssh'}]`,
    };
  } catch (err) {
    testResult.value = {
      success: false,
      message: getErrorMessage(err, 'SSH 握手测试失败'),
    };
  } finally {
    testingSsh.value = false;
  }
}

async function testConn(provider: string) {
  testingProvider.value = provider;
  testResult.value = null;

  try {
    let key: string | undefined = undefined;
    let url: string | undefined = undefined;
    let model: string | undefined = undefined;

    if (provider === 'openai') {
      key = form.openai_api_key || undefined;
      url = form.openai_base_url || undefined;
      model = form.openai_model || undefined;
    } else if (provider === 'gemini') {
      key = form.gemini_api_key || undefined;
      url = form.gemini_base_url || undefined;
      model = form.gemini_model || undefined;
    } else if (provider === 'custom') {
      key = form.custom_api_key || undefined;
      url = form.custom_base_url || undefined;
      model = form.custom_model || undefined;
    }

    const res = await api.testConnection({
      provider,
      api_key: key,
      base_url: url,
      model,
    });
    testResult.value = res;
  } catch (err) {
    testResult.value = {
      success: false,
      message: getErrorMessage(err, '网络连接失败'),
    };
  } finally {
    testingProvider.value = null;
  }
}

async function saveSettings() {
  saving.value = true;
  testResult.value = null;
  try {
    const payload: UpdateSettingsRequest = {
      default_provider: form.default_provider,
      auto_commit: form.auto_commit,
      openai_base_url: form.openai_base_url,
      openai_model: form.openai_model,
      gemini_base_url: form.gemini_base_url,
      gemini_model: form.gemini_model,
      custom_provider_name: form.custom_provider_name,
      custom_base_url: form.custom_base_url,
      custom_model: form.custom_model,
      ssh_key_path: form.ssh_key_path !== undefined ? form.ssh_key_path.trim() : undefined,
      known_hosts_path: form.known_hosts_path !== undefined ? form.known_hosts_path.trim() : undefined,
    };

    if (form.openai_api_key && form.openai_api_key.trim() !== '') {
      payload.openai_api_key = form.openai_api_key.trim();
    }
    if (form.gemini_api_key && form.gemini_api_key.trim() !== '') {
      payload.gemini_api_key = form.gemini_api_key.trim();
    }
    if (form.custom_api_key && form.custom_api_key.trim() !== '') {
      payload.custom_api_key = form.custom_api_key.trim();
    }

    const updated = await api.updateSettings(payload);
    emit('saved', updated);
    close();
  } catch (err) {
    alert('保存设置失败: ' + getErrorMessage(err));
  } finally {
    saving.value = false;
  }
}

function close() {
  emit('close');
}
</script>
