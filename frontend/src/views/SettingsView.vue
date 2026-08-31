<template>
  <div class="space-y-6 max-w-4xl">
    <!-- Header -->
    <div>
      <h1 class="text-2xl font-bold text-slate-100 flex items-center space-x-2">
        <span>⚙️</span>
        <span>系统与模型设置 (Settings)</span>
      </h1>
      <p class="text-sm text-slate-400 mt-1">
        配置 Google Gemini、OpenAI 及兼容模型服务商。<strong>所有 API 密钥均在服务端加密与脱敏保护</strong>。
      </p>
    </div>

    <!-- Security Notice -->
    <div class="p-4 rounded-xl bg-slate-900 border border-slate-800 flex items-start space-x-3 text-xs text-slate-300 shadow-sm">
      <span class="text-emerald-400 text-lg">🛡️</span>
      <div class="space-y-1">
        <span class="font-semibold text-slate-100 block">服务端密钥脱敏与安全存储说明</span>
        <p class="text-slate-400 leading-relaxed">
          已保存的 API Key 在返回前端时将被自动脱敏为 <code class="text-emerald-400 bg-slate-950 px-1 py-0.5 rounded font-mono">sk-proj-****abcd</code> 格式。
          保存修改时，若输入框保留脱敏占位符，后端将自动保留原有真实密钥，杜绝密钥泄露。
        </p>
      </div>
    </div>

    <form @submit.prevent="saveSettings" class="space-y-6">
      <!-- Default Provider Selector -->
      <div class="bg-slate-900 border border-slate-800 p-5 rounded-xl space-y-3">
        <div class="flex items-center justify-between">
          <div>
            <h3 class="text-sm font-semibold text-slate-100">默认调用模型服务商 (Default Provider)</h3>
            <p class="text-xs text-slate-400 mt-0.5">Pi Coding Agent 执行任务时默认使用此提供商</p>
          </div>
        </div>

        <div class="grid grid-cols-1 sm:grid-cols-3 gap-3 pt-2">
          <label
            class="flex items-center space-x-3 p-3 rounded-lg border cursor-pointer transition-colors"
            :class="[
              formData.default_provider === 'openai'
                ? 'bg-emerald-500/10 border-emerald-500/50 text-emerald-300'
                : 'bg-slate-950/60 border-slate-800 text-slate-300 hover:border-slate-700'
            ]"
          >
            <input type="radio" v-model="formData.default_provider" value="openai" class="text-emerald-500" />
            <span class="text-xs font-medium">OpenAI (官方 / 代理)</span>
          </label>

          <label
            class="flex items-center space-x-3 p-3 rounded-lg border cursor-pointer transition-colors"
            :class="[
              formData.default_provider === 'gemini'
                ? 'bg-emerald-500/10 border-emerald-500/50 text-emerald-300'
                : 'bg-slate-950/60 border-slate-800 text-slate-300 hover:border-slate-700'
            ]"
          >
            <input type="radio" v-model="formData.default_provider" value="gemini" class="text-emerald-500" />
            <span class="text-xs font-medium">Google Gemini</span>
          </label>

          <label
            class="flex items-center space-x-3 p-3 rounded-lg border cursor-pointer transition-colors"
            :class="[
              formData.default_provider === 'custom'
                ? 'bg-emerald-500/10 border-emerald-500/50 text-emerald-300'
                : 'bg-slate-950/60 border-slate-800 text-slate-300 hover:border-slate-700'
            ]"
          >
            <input type="radio" v-model="formData.default_provider" value="custom" class="text-emerald-500" />
            <span class="text-xs font-medium">兼容协议 / DeepSeek / 本地</span>
          </label>
        </div>
      </div>

      <!-- 1. OpenAI Settings -->
      <div class="bg-slate-900 border border-slate-800 p-5 rounded-xl space-y-4">
        <div class="flex items-center justify-between pb-3 border-b border-slate-800">
          <div class="flex items-center space-x-2">
            <span class="text-lg">🤖</span>
            <h3 class="text-sm font-semibold text-slate-100">OpenAI 配置</h3>
            <span v-if="settings?.openai_has_key" class="px-2 py-0.5 rounded bg-emerald-500/20 text-emerald-400 text-[10px] font-medium">
              已配置密钥
            </span>
          </div>

          <button
            type="button"
            @click="testProvider('openai')"
            :disabled="testingProvider === 'openai'"
            class="px-3 py-1 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 text-xs border border-slate-700 transition-colors disabled:opacity-50"
          >
            {{ testingProvider === 'openai' ? '测试中...' : '测试连接' }}
          </button>
        </div>

        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
          <div class="md:col-span-2">
            <label class="block text-slate-300 font-medium mb-1">API Key (脱敏展示):</label>
            <input
              v-model="formData.openai_api_key"
              type="text"
              placeholder="sk-proj-..."
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-slate-300 font-medium mb-1">Base URL (API 接入点):</label>
            <input
              v-model="formData.openai_base_url"
              placeholder="https://api.openai.com/v1"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-slate-300 font-medium mb-1">默认模型 (Model):</label>
            <input
              v-model="formData.openai_model"
              placeholder="gpt-4o"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>
        </div>

        <div v-if="testResults.openai" class="mt-2 p-3 rounded-lg text-xs" :class="testResults.openai.success ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20' : 'bg-red-500/10 text-red-400 border border-red-500/20'">
          {{ testResults.openai.message }}
        </div>
      </div>

      <!-- 2. Gemini Settings -->
      <div class="bg-slate-900 border border-slate-800 p-5 rounded-xl space-y-4">
        <div class="flex items-center justify-between pb-3 border-b border-slate-800">
          <div class="flex items-center space-x-2">
            <span class="text-lg">✨</span>
            <h3 class="text-sm font-semibold text-slate-100">Google Gemini 配置</h3>
            <span v-if="settings?.gemini_has_key" class="px-2 py-0.5 rounded bg-emerald-500/20 text-emerald-400 text-[10px] font-medium">
              已配置密钥
            </span>
          </div>

          <button
            type="button"
            @click="testProvider('gemini')"
            :disabled="testingProvider === 'gemini'"
            class="px-3 py-1 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 text-xs border border-slate-700 transition-colors disabled:opacity-50"
          >
            {{ testingProvider === 'gemini' ? '测试中...' : '测试连接' }}
          </button>
        </div>

        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
          <div class="md:col-span-2">
            <label class="block text-slate-300 font-medium mb-1">Gemini API Key (脱敏展示):</label>
            <input
              v-model="formData.gemini_api_key"
              type="text"
              placeholder="AIzaSy..."
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-slate-300 font-medium mb-1">Base URL (接入点):</label>
            <input
              v-model="formData.gemini_base_url"
              placeholder="https://generativelanguage.googleapis.com"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-slate-300 font-medium mb-1">默认模型 (Model):</label>
            <input
              v-model="formData.gemini_model"
              placeholder="gemini-2.5-flash"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>
        </div>

        <div v-if="testResults.gemini" class="mt-2 p-3 rounded-lg text-xs" :class="testResults.gemini.success ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20' : 'bg-red-500/10 text-red-400 border border-red-500/20'">
          {{ testResults.gemini.message }}
        </div>
      </div>

      <!-- 3. OpenAI-Compatible / Custom Provider Settings -->
      <div class="bg-slate-900 border border-slate-800 p-5 rounded-xl space-y-4">
        <div class="flex items-center justify-between pb-3 border-b border-slate-800">
          <div class="flex items-center space-x-2">
            <span class="text-lg">⚡</span>
            <h3 class="text-sm font-semibold text-slate-100">OpenAI 兼容协议 / DeepSeek / 本地服务配置</h3>
            <span v-if="settings?.custom_has_key" class="px-2 py-0.5 rounded bg-emerald-500/20 text-emerald-400 text-[10px] font-medium">
              已配置密钥
            </span>
          </div>

          <button
            type="button"
            @click="testProvider('custom')"
            :disabled="testingProvider === 'custom'"
            class="px-3 py-1 rounded-lg bg-slate-800 hover:bg-slate-700 text-slate-200 text-xs border border-slate-700 transition-colors disabled:opacity-50"
          >
            {{ testingProvider === 'custom' ? '测试中...' : '测试连接' }}
          </button>
        </div>

        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 text-xs">
          <div>
            <label class="block text-slate-300 font-medium mb-1">服务商名称 (Provider Name):</label>
            <input
              v-model="formData.custom_provider_name"
              placeholder="DeepSeek / Ollama / vLLM"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-slate-300 font-medium mb-1">API Key (脱敏展示):</label>
            <input
              v-model="formData.custom_api_key"
              type="text"
              placeholder="sk-..."
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-slate-300 font-medium mb-1">Base URL (兼容接入点):</label>
            <input
              v-model="formData.custom_base_url"
              placeholder="https://api.deepseek.com/v1"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>

          <div>
            <label class="block text-slate-300 font-medium mb-1">默认模型 (Model):</label>
            <input
              v-model="formData.custom_model"
              placeholder="deepseek-chat"
              class="w-full bg-slate-950 border border-slate-800 rounded-lg px-3 py-2 text-slate-200 font-mono focus:outline-none focus:border-emerald-500"
            />
          </div>
        </div>

        <div v-if="testResults.custom" class="mt-2 p-3 rounded-lg text-xs" :class="testResults.custom.success ? 'bg-emerald-500/10 text-emerald-400 border border-emerald-500/20' : 'bg-red-500/10 text-red-400 border border-red-500/20'">
          {{ testResults.custom.message }}
        </div>
      </div>

      <!-- Save Button -->
      <div class="flex items-center justify-between pt-2">
        <span class="text-xs text-slate-500">
          更改将立即保存并对后续 Pi Agent 任务生效
        </span>

        <button
          type="submit"
          :disabled="saving"
          class="px-6 py-2.5 rounded-lg bg-emerald-600 hover:bg-emerald-500 text-white font-medium text-sm transition-colors shadow-lg shadow-emerald-600/20 disabled:opacity-50"
        >
          {{ saving ? '正在保存...' : '保存配置 (Save Settings)' }}
        </button>
      </div>
    </form>
  </div>
</template>

<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue';
import { api } from '../api/client';
import type { MaskedSettings } from '../types';

const settings = ref<MaskedSettings | null>(null);
const saving = ref(false);
const testingProvider = ref<string | null>(null);
const testResults = reactive<Record<string, { success: boolean; message: string }>>({});

const formData = reactive({
  default_provider: 'openai',
  openai_api_key: '',
  openai_base_url: 'https://api.openai.com/v1',
  openai_model: 'gpt-4o',

  gemini_api_key: '',
  gemini_base_url: 'https://generativelanguage.googleapis.com',
  gemini_model: 'gemini-2.5-flash',

  custom_provider_name: 'DeepSeek',
  custom_api_key: '',
  custom_base_url: 'https://api.deepseek.com/v1',
  custom_model: 'deepseek-chat',
});

onMounted(async () => {
  await loadSettings();
});

async function loadSettings() {
  try {
    const data = await api.getSettings();
    settings.value = data;

    formData.default_provider = data.default_provider || 'openai';
    formData.openai_api_key = data.openai_api_key_masked || '';
    formData.openai_base_url = data.openai_base_url || 'https://api.openai.com/v1';
    formData.openai_model = data.openai_model || 'gpt-4o';

    formData.gemini_api_key = data.gemini_api_key_masked || '';
    formData.gemini_base_url = data.gemini_base_url || 'https://generativelanguage.googleapis.com';
    formData.gemini_model = data.gemini_model || 'gemini-2.5-flash';

    formData.custom_provider_name = data.custom_provider_name || 'DeepSeek';
    formData.custom_api_key = data.custom_api_key_masked || '';
    formData.custom_base_url = data.custom_base_url || 'https://api.deepseek.com/v1';
    formData.custom_model = data.custom_model || 'deepseek-chat';
  } catch (err) {
    console.error('Failed to load settings:', err);
  }
}

async function saveSettings() {
  saving.value = true;
  try {
    const updated = await api.updateSettings({
      default_provider: formData.default_provider,
      openai_api_key: formData.openai_api_key,
      openai_base_url: formData.openai_base_url,
      openai_model: formData.openai_model,

      gemini_api_key: formData.gemini_api_key,
      gemini_base_url: formData.gemini_base_url,
      gemini_model: formData.gemini_model,

      custom_provider_name: formData.custom_provider_name,
      custom_api_key: formData.custom_api_key,
      custom_base_url: formData.custom_base_url,
      custom_model: formData.custom_model,
    });
    settings.value = updated;
    formData.openai_api_key = updated.openai_api_key_masked || '';
    formData.gemini_api_key = updated.gemini_api_key_masked || '';
    formData.custom_api_key = updated.custom_api_key_masked || '';
    alert('配置已成功保存！密钥已在服务端完成脱敏。');
  } catch (err: any) {
    alert('保存失败: ' + (err.message || err));
  } finally {
    saving.value = false;
  }
}

async function testProvider(provider: string) {
  testingProvider.value = provider;
  try {
    const key = provider === 'openai'
      ? formData.openai_api_key
      : provider === 'gemini'
      ? formData.gemini_api_key
      : formData.custom_api_key;

    const base = provider === 'openai'
      ? formData.openai_base_url
      : provider === 'gemini'
      ? formData.gemini_base_url
      : formData.custom_base_url;

    const model = provider === 'openai'
      ? formData.openai_model
      : provider === 'gemini'
      ? formData.gemini_model
      : formData.custom_model;

    const res = await api.testConnection({
      provider,
      api_key: key,
      base_url: base,
      model,
    });
    testResults[provider] = res;
  } catch (err: any) {
    testResults[provider] = {
      success: false,
      message: '测试异常: ' + (err.message || err),
    };
  } finally {
    testingProvider.value = null;
  }
}
</script>
