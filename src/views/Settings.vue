<template>
  <div class="settings-page max-w-5xl mx-auto">
    <div class="settings-window">
      <aside class="settings-menu">
        <div class="flex items-center gap-2 px-3 py-2 mb-2">
          <Settings :size="16" class="text-zinc-700" />
          <span class="font-semibold text-zinc-950">设置</span>
        </div>
        <button type="button" @click="scrollToSection('kunpen')" class="settings-menu-item" :class="{ active: activeSection === 'kunpen' }">KunPen</button>
        <button type="button" @click="scrollToSection('dify')" class="settings-menu-item" :class="{ active: activeSection === 'dify' }">Dify</button>
        <button type="button" @click="scrollToSection('log')" class="settings-menu-item" :class="{ active: activeSection === 'log' }">日志</button>
      </aside>

      <main class="settings-content">
    <div class="flex items-center justify-between pb-4 border-b border-zinc-200">
      <div>
        <h2 class="text-xl font-semibold text-zinc-950">客户端配置</h2>
        <p class="text-xs text-zinc-500 mt-1">管理日志拉取、AI 分析与本地存储行为</p>
      </div>
      <button
        @click="saveSettings"
        :disabled="saving"
        class="btn-primary flex items-center gap-2 text-sm"
      >
        <Save :size="15" :class="{ 'animate-spin': saving }" />
        {{ saving ? '保存中...' : '保存设置' }}
      </button>
    </div>

    <!-- KunPen Settings -->
    <section id="kunpen" class="settings-section">
      <div class="flex items-center gap-2 mb-4">
        <Server :size="18" class="text-blue-400" />
        <h3 class="text-sm font-semibold text-zinc-800">KunPen 配置</h3>
        <span class="section-hint">日志平台认证与查询地址</span>
      </div>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            登录 URL <span class="text-red-400">*</span>
          </label>
          <input
            v-model="config.kunpen.login_url"
            type="text"
            placeholder="https://..."
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors"
          />
        </div>
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            查询 URL <span class="text-red-400">*</span>
          </label>
          <input
            v-model="config.kunpen.query_url"
            type="text"
            placeholder="https://..."
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors"
          />
        </div>
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            用户名 <span class="text-red-400">*</span>
          </label>
          <input
            v-model="config.kunpen.username"
            type="text"
            placeholder="用户名"
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors"
          />
        </div>
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            密码 <span class="text-red-400">*</span>
          </label>
          <div class="relative">
            <input
              v-model="config.kunpen.password"
              :type="showKunpenPwd ? 'text' : 'password'"
              placeholder="密码"
              class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 pr-10 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors"
            />
            <button
              @click="showKunpenPwd = !showKunpenPwd"
              class="absolute right-2 top-1/2 -translate-y-1/2 text-zinc-500 hover:text-zinc-700"
            >
              <Eye v-if="!showKunpenPwd" :size="16" />
              <EyeOff v-else :size="16" />
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- Dify Settings -->
    <section id="dify" class="settings-section">
      <div class="flex items-center gap-2 mb-4">
        <Brain :size="18" class="text-purple-400" />
        <h3 class="text-sm font-semibold text-zinc-800">Dify 配置</h3>
        <span class="section-hint">AI 分析与 TIP 聚合推送</span>
      </div>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div class="md:col-span-2">
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            API URL <span class="text-red-400">*</span>
          </label>
          <input
            v-model="config.dify.api_url"
            type="text"
            placeholder="https://..."
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors"
          />
        </div>
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            Main Token <span class="text-red-400">*</span>
          </label>
          <div class="relative">
            <input
              v-model="config.dify.main_token"
              :type="showMainToken ? 'text' : 'password'"
              placeholder="app-xxxxx"
              class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 pr-10 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors font-mono"
            />
            <button
              @click="showMainToken = !showMainToken"
              class="absolute right-2 top-1/2 -translate-y-1/2 text-zinc-500 hover:text-zinc-700"
            >
              <Eye v-if="!showMainToken" :size="16" />
              <EyeOff v-else :size="16" />
            </button>
          </div>
        </div>
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            Tip Token <span class="text-red-400">*</span>
          </label>
          <div class="relative">
            <input
              v-model="config.dify.tip_token"
              :type="showTipToken ? 'text' : 'password'"
              placeholder="app-xxxxx"
              class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 pr-10 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors font-mono"
            />
            <button
              @click="showTipToken = !showTipToken"
              class="absolute right-2 top-1/2 -translate-y-1/2 text-zinc-500 hover:text-zinc-700"
            >
              <Eye v-if="!showTipToken" :size="16" />
              <EyeOff v-else :size="16" />
            </button>
          </div>
        </div>
      </div>
    </section>

    <!-- Log Settings -->
    <section id="log" class="settings-section">
      <div class="flex items-center gap-2 mb-4">
        <ScrollText :size="18" class="text-teal-400" />
        <h3 class="text-sm font-semibold text-zinc-800">日志配置</h3>
        <span class="section-hint">站点范围、过滤规则与轮询间隔</span>
      </div>
      <div class="space-y-4">
        <!-- Sites tag input -->
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">监控站点</label>
          <div class="flex flex-wrap gap-2 mb-2">
            <span
              v-for="(site, idx) in config.log.sites"
              :key="idx"
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg text-xs font-medium bg-blue-500/20 text-blue-300 border border-blue-500/30"
            >
              {{ site }}
              <button @click="removeSite(idx)" class="hover:text-red-400 transition-colors">
                <X :size="12" />
              </button>
            </span>
          </div>
          <div class="flex gap-2">
            <input
              v-model="newSite"
              type="text"
              placeholder="输入站点名称，回车添加"
              class="flex-1 bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors"
              @keyup.enter="addSite"
            />
            <button @click="addSite" class="btn-secondary text-sm" :disabled="!newSite.trim()">添加</button>
          </div>
        </div>

        <!-- Query Filter -->
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">查询过滤条件 (SQL WHERE 子句)</label>
          <textarea
            v-model="config.log.query_filter"
            rows="2"
            placeholder="例如: service_name = 'my-service'"
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors resize-none"
          ></textarea>
        </div>

        <!-- Poll Interval -->
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            轮询间隔: <span class="text-zinc-800 font-mono">{{ config.log.poll_interval_secs }}</span> 秒
          </label>
          <input
            v-model.number="config.log.poll_interval_secs"
            type="range"
            min="5"
            max="300"
            step="5"
            class="w-full h-2 bg-zinc-100 rounded-lg appearance-none cursor-pointer accent-blue-500"
          />
          <div class="flex justify-between text-xs text-zinc-400 mt-1">
            <span>5秒</span>
            <span>300秒</span>
          </div>
        </div>

        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">
            后台拉取范围: <span class="text-zinc-800 font-mono">{{ config.log.background_lookback_minutes }}</span> 分钟
          </label>
          <input
            v-model.number="config.log.background_lookback_minutes"
            type="range"
            min="1"
            max="1440"
            step="1"
            class="w-full h-2 bg-zinc-100 rounded-lg appearance-none cursor-pointer accent-blue-500"
          />
          <div class="flex justify-between text-xs text-zinc-400 mt-1">
            <span>1分钟</span>
            <span>1天</span>
          </div>
          <p class="mt-2 text-xs text-zinc-400">后台轮询时每次回看最近多少分钟日志，默认 30 分钟。</p>
        </div>

        <!-- DB Path -->
        <div>
          <label class="block text-xs font-medium text-zinc-500 mb-1.5">数据库路径</label>
          <input
            v-model="config.log.db_path"
            type="text"
            placeholder="logs.db"
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 outline-none transition-colors font-mono"
          />
        </div>
      </div>
    </section>

    <!-- Bottom save button -->
    <div class="flex justify-end pb-8">
      <button
        @click="saveSettings"
        :disabled="saving"
        class="btn-primary flex items-center gap-2 text-sm px-6 py-2.5"
      >
        <Save :size="15" :class="{ 'animate-spin': saving }" />
        {{ saving ? '保存中...' : '保存设置' }}
      </button>
    </div>
      </main>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, onMounted } from 'vue'
import { Save, Server, Brain, ScrollText, Settings, X, Eye, EyeOff } from 'lucide-vue-next'
import { getConfig, saveConfig } from '../lib/api.js'

const emit = defineEmits(['notify'])

const saving = ref(false)
const loading = ref(true)
const newSite = ref('')
const showKunpenPwd = ref(false)
const showMainToken = ref(false)
const showTipToken = ref(false)
const activeSection = ref('kunpen')

const config = reactive({
  kunpen: {
    login_url: '',
    query_url: '',
    username: '',
    password: '',
  },
  dify: {
    api_url: '',
    main_token: '',
    tip_token: '',
  },
  log: {
    sites: [],
    query_filter: '',
    poll_interval_secs: 30,
    background_lookback_minutes: 30,
    db_path: '',
  },
  ai_paused: false,
})

onMounted(async () => {
  try {
    const cfg = await getConfig()
    Object.assign(config, cfg)
    // Ensure nested objects exist
    if (!config.kunpen) config.kunpen = { login_url: '', query_url: '', username: '', password: '' }
    if (!config.dify) config.dify = { api_url: '', main_token: '', tip_token: '' }
    if (!config.log) config.log = { sites: [], query_filter: '', poll_interval_secs: 30, background_lookback_minutes: 30, db_path: '' }
    if (!Array.isArray(config.log.sites)) config.log.sites = []
    if (!config.log.background_lookback_minutes || config.log.background_lookback_minutes < 1) {
      config.log.background_lookback_minutes = 30
    }
  } catch (err) {
    console.error('Failed to load config:', err)
    emit('notify', { message: '加载配置失败: ' + err, type: 'error' })
  } finally {
    loading.value = false
  }
})

function addSite() {
  const site = newSite.value.trim()
  if (!site) return
  if (!config.log.sites.includes(site)) {
    config.log.sites.push(site)
  }
  newSite.value = ''
}

function removeSite(index) {
  config.log.sites.splice(index, 1)
}

function scrollToSection(sectionId) {
  activeSection.value = sectionId
  const section = document.getElementById(sectionId)
  if (section) {
    section.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }
}

async function saveSettings() {
  // Validate required fields
  const errors = []
  if (!config.kunpen.login_url) errors.push('KunPen 登录 URL')
  if (!config.kunpen.query_url) errors.push('KunPen 查询 URL')
  if (!config.kunpen.username) errors.push('KunPen 用户名')
  if (!config.kunpen.password) errors.push('KunPen 密码')
  if (!config.dify.api_url) errors.push('Dify API URL')
  if (!config.dify.main_token) errors.push('Dify Main Token')
  if (!config.dify.tip_token) errors.push('Dify Tip Token')

  if (errors.length > 0) {
    emit('notify', { message: '请填写必填字段: ' + errors.join(', '), type: 'error' })
    return
  }

  saving.value = true
  try {
    await saveConfig(JSON.parse(JSON.stringify(config)))
    emit('notify', { message: '设置已保存', type: 'success' })
  } catch (err) {
    console.error('Failed to save config:', err)
    emit('notify', { message: '保存设置失败: ' + err, type: 'error' })
  } finally {
    saving.value = false
  }
}
</script>

<style scoped>
.settings-page {
  padding: 10px 0 32px;
}

.settings-window {
  min-height: 620px;
  display: grid;
  grid-template-columns: 160px 1fr;
  overflow: hidden;
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid rgba(212, 212, 216, 0.9);
  border-radius: 18px;
  box-shadow: var(--shadow-panel);
  backdrop-filter: blur(22px);
}

.settings-menu {
  padding: 14px 10px;
  background: rgba(250, 250, 249, 0.78);
  border-right: 1px solid var(--border);
}

.settings-menu-item {
  display: block;
  margin: 3px 0;
  padding: 8px 12px;
  border-radius: 9px;
  color: #71717a;
  font-size: 13px;
  text-decoration: none;
  transition: background 0.15s, color 0.15s;
}

.settings-menu-item:hover {
  background: #f0f0ef;
  color: #18181b;
}

.settings-menu-item.active {
  background: #171717;
  color: #fff;
}

.settings-content {
  max-height: calc(100vh - 112px);
  overflow: auto;
  padding: 22px 26px 18px;
}

.settings-section {
  padding: 18px 0;
  border-bottom: 1px solid var(--border);
}

.settings-section:last-of-type {
  border-bottom: 0;
}

.section-hint {
  margin-left: auto;
  color: #a1a1aa;
  font-size: 12px;
  font-weight: 400;
}

@media (max-width: 820px) {
  .settings-window {
    grid-template-columns: 1fr;
  }

  .settings-menu {
    display: flex;
    overflow-x: auto;
    border-right: 0;
    border-bottom: 1px solid var(--border);
  }

  .settings-menu > div {
    display: none;
  }

  .settings-menu-item {
    white-space: nowrap;
  }
}
</style>
