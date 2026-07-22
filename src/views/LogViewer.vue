<template>
  <div class="space-y-4">
    <h2 class="text-xl font-semibold text-zinc-950">日志查看</h2>

    <!-- Search Bar -->
    <div class="card">
      <div class="flex flex-wrap items-end gap-3">
        <div class="flex-1 min-w-[200px]">
          <label class="block text-xs font-medium text-zinc-500 mb-1">关键词</label>
          <input
            v-model="keyword"
            type="text"
            placeholder="搜索关键词..."
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 placeholder-zinc-400 focus:border-blue-500 focus:ring-1 focus:ring-blue-500 outline-none transition-colors"
            @keyup.enter="search"
          />
        </div>
        <div class="w-64">
          <label class="block text-xs font-medium text-zinc-500 mb-1">站点</label>
          <select
            v-model="selectedSite"
            class="w-full bg-zinc-100 border border-zinc-300 rounded-lg px-3 py-2 text-sm text-zinc-950 focus:border-blue-500 focus:ring-1 focus:ring-blue-500 outline-none transition-colors"
          >
            <option value="">全部站点</option>
            <option v-for="site in siteOptions" :key="site" :value="site">{{ site }}</option>
          </select>
        </div>
        <button @click="search" class="btn-primary h-[38px] flex items-center gap-2 text-sm">
          <Search :size="15" />
          搜索
        </button>
        <button @click="resetSearch" class="btn-secondary h-[38px] text-sm">重置</button>

        <!-- Auto-refresh toggle -->
        <div class="ml-auto flex h-[38px] items-center gap-2 self-end rounded-lg border border-zinc-200 bg-zinc-50 px-3">
          <span class="text-xs font-medium text-zinc-500">自动刷新</span>
          <button
            @click="autoRefresh = !autoRefresh"
            class="relative inline-flex h-5 w-9 items-center justify-start rounded-full transition-colors duration-200"
            :class="autoRefresh ? 'bg-blue-500' : 'bg-zinc-200'"
          >
            <span
              class="inline-block h-3.5 w-3.5 transform rounded-full bg-white transition-transform duration-200"
              :class="autoRefresh ? 'translate-x-[18px]' : 'translate-x-0.5'"
            />
          </button>
        </div>
      </div>

      <!-- Time Filter Buttons -->
      <div class="flex items-center gap-2 mt-4">
        <span class="text-xs text-zinc-500 mr-1">时间范围:</span>
        <button
          v-for="opt in timeOptions"
          :key="opt.value"
          @click="setTimeFilter(opt.value)"
          class="px-3 py-1.5 rounded-lg text-xs font-medium transition-colors"
          :class="timeFilter === opt.value ? 'bg-blue-500/20 text-blue-400 border border-blue-500/30' : 'bg-zinc-100 text-zinc-500 border border-zinc-300 hover:bg-zinc-200'"
        >
          {{ opt.label }}
        </button>
      </div>
    </div>

    <!-- Loading State -->
    <div v-if="loading" class="flex items-center justify-center py-16">
      <Loader2 :size="24" class="text-blue-400 animate-spin" />
      <span class="ml-3 text-sm text-zinc-500">加载中...</span>
    </div>

    <!-- Error State -->
    <div v-else-if="error" class="card text-center py-8">
      <p class="text-red-400 text-sm">{{ error }}</p>
      <button @click="search" class="btn-secondary mt-3 text-sm">重试</button>
    </div>

    <!-- Results Table -->
    <div v-else class="card p-0">
      <div class="overflow-x-auto">
        <table class="w-full text-sm" v-if="logPage.logs && logPage.logs.length > 0">
          <thead>
            <tr class="border-b border-zinc-200 text-zinc-500 text-xs uppercase tracking-wider">
              <th class="text-center px-5 py-3 font-medium w-[170px]">时间</th>
              <th class="text-center px-5 py-3 font-medium w-[250px]">服务</th>
              <th class="text-center px-4 py-3 font-medium w-[90px]">环境</th>
              <th class="text-center px-4 py-3 font-medium w-[100px]">等级</th>
              <th class="text-center px-5 py-3 font-medium w-[170px]">操作</th>
            </tr>
          </thead>
          <tbody>
            <template v-for="log in logPage.logs" :key="log.id">
              <tr
                @click="handleRowClick(log.id)"
                class="log-summary-row border-b-0 transition-colors cursor-pointer"
              >
                <td class="px-5 py-3 text-zinc-700 font-mono text-[12px] whitespace-nowrap align-middle">{{ formatTimestamp(log.timestamp) }}</td>
                <td class="px-5 py-3 text-xs align-middle">
                  <span class="service-tag" :class="serviceTagClass(log.service_name)">
                    {{ log.service_name }}
                  </span>
                </td>
                <td class="px-4 py-3 text-center align-middle">
                  <span class="env-chip">{{ log.env || '-' }}</span>
                </td>
                <td class="px-4 py-3 text-center align-middle">
                  <span
                    v-if="log.ai_level"
                    class="inline-flex items-center px-1.5 py-0.5 rounded text-xs font-medium"
                    :class="levelBadgeClass(log.ai_level)"
                  >
                    {{ log.ai_level }}
                  </span>
                  <span v-else class="text-xs text-zinc-400">-</span>
                </td>
                <td class="px-5 py-3 text-zinc-500 text-xs align-middle w-[170px]">
                  <div class="log-row-actions">
                    <button
                      type="button"
                      class="log-detail-trigger"
                      @click.stop="openDetail(log)"
                    >
                      <ScrollText :size="13" />
                      查看详情
                    </button>
                  </div>
                </td>
              </tr>
              <tr class="log-preview-row border-b border-zinc-200/50 last:border-0 transition-colors cursor-pointer" @click="handleRowClick(log.id)">
                <td colspan="5" class="px-5 pb-4 pt-0">
                  <div
                    class="log-preview-panel text-xs text-zinc-600 whitespace-pre-wrap break-all leading-5 font-mono"
                    :class="isExpanded(log.id) ? '' : 'line-clamp-4'"
                  >
                    {{ log.body || '-' }}
                  </div>
                </td>
              </tr>
            </template>
          </tbody>
        </table>

        <!-- Empty State -->
        <div v-else class="py-16 text-center">
          <ScrollText :size="40" class="mx-auto text-zinc-400 mb-3" />
          <p class="text-sm text-zinc-500">暂无日志数据</p>
          <p class="text-xs text-zinc-400 mt-1">尝试调整搜索条件或拉取新日志</p>
        </div>
      </div>

      <!-- Pagination -->
      <div v-if="totalPages > 0" class="flex items-center justify-between px-4 py-3 border-t border-zinc-200">
        <div class="flex items-center gap-2 text-xs text-zinc-500">
          <span>共 {{ logPage.total }} 条</span>
          <span class="text-zinc-400">|</span>
          <span>第 {{ logPage.page }} / {{ totalPages }} 页</span>
        </div>
        <div class="flex items-center gap-2">
          <select
            v-model.number="pageSize"
            @change="changePageSize"
            class="bg-zinc-100 border border-zinc-300 rounded-lg px-2 py-1.5 text-xs text-zinc-800 outline-none"
          >
            <option :value="10">10条/页</option>
            <option :value="20">20条/页</option>
            <option :value="50">50条/页</option>
            <option :value="100">100条/页</option>
          </select>
          <button
            @click="goPage(currentPage - 1)"
            :disabled="currentPage <= 1"
            class="btn-secondary px-2.5 py-1.5 text-xs"
          >
            <ChevronLeft :size="14" />
          </button>
          <button
            @click="goPage(currentPage + 1)"
            :disabled="currentPage >= totalPages"
            class="btn-secondary px-2.5 py-1.5 text-xs"
          >
            <ChevronRight :size="14" />
          </button>
        </div>
      </div>
    </div>

    <!-- Log Detail Modal -->
    <LogDetail :visible="detailVisible" :log="selectedLog" @close="closeDetail" />
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { Search, Loader2, ScrollText, ChevronLeft, ChevronRight } from 'lucide-vue-next'
import { getConfig, getLogs, getLogDetail } from '../lib/api.js'
import LogDetail from '../components/LogDetail.vue'

const keyword = ref('')
const selectedSite = ref('')
const siteOptions = ref([])
const timeFilter = ref(0)
const autoRefresh = ref(false)
const loading = ref(false)
const error = ref('')

const logPage = ref({ logs: [], total: 0, page: 1, size: 20 })
const currentPage = ref(1)
const pageSize = ref(20)
const expandedLogIds = ref([])

const detailVisible = ref(false)
const selectedLog = ref(null)

let refreshTimer = null

const timeOptions = [
  { label: '最近 15 分钟', value: 15 },
  { label: '最近 1 小时', value: 60 },
  { label: '最近 6 小时', value: 360 },
  { label: '最近 12 小时', value: 720 },
  { label: '全部', value: 0 },
]

const totalPages = computed(() => {
  const total = logPage.value.total || 0
  const size = logPage.value.size || 20
  return Math.max(1, Math.ceil(total / size))
})

onMounted(async () => {
  await loadSiteOptions()
  search()
})

onUnmounted(() => {
  stopAutoRefresh()
})

watch(autoRefresh, (val) => {
  if (val) startAutoRefresh()
  else stopAutoRefresh()
})

function startAutoRefresh() {
  stopAutoRefresh()
  refreshTimer = setInterval(() => {
    loadData(currentPage.value, pageSize.value)
  }, 5000)
}

function stopAutoRefresh() {
  if (refreshTimer) {
    clearInterval(refreshTimer)
    refreshTimer = null
  }
}

function setTimeFilter(minutes) {
  timeFilter.value = minutes
  search()
}

function buildKeyword() {
  const parts = []
  if (keyword.value.trim()) parts.push(keyword.value.trim())
  return parts.join(' ')
}

function getStartTimestamp() {
  if (timeFilter.value <= 0) return null
  return Date.now() - timeFilter.value * 60 * 1000
}

async function search() {
  currentPage.value = 1
  await loadData(1, pageSize.value)
}

function resetSearch() {
  keyword.value = ''
  selectedSite.value = ''
  timeFilter.value = 0
  search()
}

function isExpanded(logId) {
  return expandedLogIds.value.includes(logId)
}

function toggleExpanded(logId) {
  if (isExpanded(logId)) {
    expandedLogIds.value = expandedLogIds.value.filter((id) => id !== logId)
  } else {
    expandedLogIds.value = [...expandedLogIds.value, logId]
  }
}

function handleRowClick(logId) {
  const selection = window.getSelection?.()
  if (selection && selection.toString().trim()) return
  toggleExpanded(logId)
}

async function loadSiteOptions() {
  try {
    const config = await getConfig()
    siteOptions.value = Array.isArray(config?.log?.sites) ? config.log.sites : []
  } catch (err) {
    console.error('Failed to load site options:', err)
    siteOptions.value = []
  }
}

async function loadData(page, size) {
  loading.value = true
  error.value = ''
  try {
    const result = await getLogs({
      keyword: buildKeyword(),
      service_name: selectedSite.value,
      start_timestamp: getStartTimestamp(),
      page,
      size,
    })
    logPage.value = result
    expandedLogIds.value = []
    currentPage.value = result.page || page
    pageSize.value = result.size || size
  } catch (err) {
    console.error('Failed to load logs:', err)
    error.value = '加载日志失败: ' + (err.message || err)
  } finally {
    loading.value = false
  }
}

function goPage(page) {
  if (page < 1 || page > totalPages.value) return
  loadData(page, pageSize.value)
}

function changePageSize() {
  currentPage.value = 1
  loadData(1, pageSize.value)
}

async function openDetail(log) {
  try {
    const detail = await getLogDetail(log.id)
    selectedLog.value = detail
    detailVisible.value = true
  } catch (err) {
    console.error('Failed to load log detail:', err)
  }
}

function closeDetail() {
  detailVisible.value = false
  selectedLog.value = null
}

function formatTimestamp(ts) {
  if (!ts) return '-'
  const d = new Date(ts)
  const pad = (n) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`
}

const serviceTagPalettes = [
  'service-tag-slate',
  'service-tag-sky',
  'service-tag-emerald',
  'service-tag-amber',
  'service-tag-rose',
  'service-tag-violet',
  'service-tag-cyan',
  'service-tag-stone',
]

function hashString(value) {
  return Array.from(value || '').reduce((acc, char) => acc + char.charCodeAt(0), 0)
}

function serviceTagClass(serviceName) {
  const index = hashString(serviceName) % serviceTagPalettes.length
  return serviceTagPalettes[index]
}

function levelBadgeClass(level) {
  if (!level) return 'bg-zinc-100 text-zinc-500'
  const upper = level.toUpperCase()
  if (upper === 'TIP' || upper === 'INFO') return 'bg-green-500/20 text-green-400'
  if (upper === 'WARNING' || upper === 'WARN') return 'bg-yellow-500/20 text-yellow-400'
  if (upper === 'CRITICAL' || upper === 'ERROR') return 'bg-red-500/20 text-red-400'
  return 'bg-zinc-100 text-zinc-500'
}
</script>

<style scoped>
.log-summary-row:hover,
.log-summary-row:hover + .log-preview-row,
.log-preview-row:hover,
.log-preview-row:hover:has(+ .log-summary-row) {
  background-color: rgba(23, 23, 23, 0.03);
}

.log-row-actions {
  display: flex;
  align-items: center;
  justify-content: flex-start;
}

.env-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 44px;
  padding: 5px 10px;
  border-radius: 999px;
  background: rgba(24, 24, 27, 0.05);
  color: #52525b;
  font-size: 11px;
  font-weight: 600;
  text-transform: lowercase;
}

.log-detail-trigger {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 7px 12px;
  border-radius: 999px;
  border: 1px solid rgba(212, 212, 216, 0.95);
  background: rgba(250, 250, 249, 0.96);
  color: #3f3f46;
  font-size: 12px;
  font-weight: 600;
  white-space: nowrap;
  box-shadow: 0 1px 2px rgba(24, 24, 27, 0.04);
}

.log-detail-trigger:hover {
  background: rgba(244, 244, 245, 0.98);
  border-color: rgba(161, 161, 170, 0.34);
  color: #27272a;
}

.service-tag {
  display: inline-flex;
  align-items: center;
  max-width: 100%;
  padding: 6px 10px;
  border-radius: 999px;
  border: 1px solid transparent;
  font-size: 11px;
  font-weight: 600;
  line-height: 1.35;
  word-break: break-all;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.45);
}

.service-tag-slate {
  color: #334155;
  background: rgba(226, 232, 240, 0.7);
  border-color: rgba(148, 163, 184, 0.28);
}

.service-tag-sky {
  color: #075985;
  background: rgba(224, 242, 254, 0.86);
  border-color: rgba(125, 211, 252, 0.4);
}

.service-tag-emerald {
  color: #065f46;
  background: rgba(209, 250, 229, 0.82);
  border-color: rgba(110, 231, 183, 0.42);
}

.service-tag-amber {
  color: #92400e;
  background: rgba(254, 243, 199, 0.86);
  border-color: rgba(252, 211, 77, 0.45);
}

.service-tag-rose {
  color: #9f1239;
  background: rgba(255, 228, 230, 0.86);
  border-color: rgba(253, 164, 175, 0.42);
}

.service-tag-violet {
  color: #5b21b6;
  background: rgba(237, 233, 254, 0.88);
  border-color: rgba(196, 181, 253, 0.42);
}

.service-tag-cyan {
  color: #155e75;
  background: rgba(207, 250, 254, 0.86);
  border-color: rgba(103, 232, 249, 0.42);
}

.service-tag-stone {
  color: #44403c;
  background: rgba(245, 245, 244, 0.95);
  border-color: rgba(214, 211, 209, 0.7);
}

.log-preview-panel {
  border: 1px solid rgba(212, 212, 216, 0.8);
  border-radius: 12px;
  background: linear-gradient(180deg, rgba(250, 250, 249, 0.96) 0%, rgba(244, 244, 245, 0.92) 100%);
  padding: 12px 14px;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.65);
}
</style>
