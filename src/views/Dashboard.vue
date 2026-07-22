<template>
  <div class="space-y-6">
    <h2 class="text-xl font-semibold text-zinc-950">仪表盘</h2>

    <!-- Stat Cards -->
    <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4">
      <!-- Total Logs -->
      <div class="card">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-xs font-medium text-zinc-500 uppercase tracking-wider">总日志数</p>
            <p class="text-2xl font-bold text-zinc-950 mt-1">{{ stats.total_logs?.toLocaleString() ?? '-' }}</p>
          </div>
          <div class="w-10 h-10 rounded-xl bg-zinc-100 border border-zinc-200 flex items-center justify-center">
            <ScrollText :size="20" class="text-zinc-700" />
          </div>
        </div>
      </div>

      <!-- AI Status -->
      <div class="card">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-xs font-medium text-zinc-500 uppercase tracking-wider">AI 开关</p>
            <div class="flex items-center gap-2 mt-1">
              <span
                class="w-3 h-3 rounded-full inline-block"
                :class="aiPaused ? 'bg-yellow-400' : 'bg-green-400'"
              ></span>
              <span class="text-lg font-semibold" :class="aiPaused ? 'text-yellow-400' : 'text-green-400'">
                {{ aiPaused ? '已暂停' : '已启用' }}
              </span>
            </div>
          </div>
          <button
            @click="$emit('toggle-ai')"
            class="relative inline-flex h-6 w-11 items-center justify-start rounded-full transition-colors duration-200"
            :class="aiPaused ? 'bg-yellow-500' : 'bg-green-500'"
            aria-label="切换 AI 开关"
          >
            <span
              class="inline-block h-4 w-4 transform rounded-full bg-white transition-transform duration-200"
              :class="aiPaused ? 'translate-x-1' : 'translate-x-6'"
            />
          </button>
        </div>
      </div>

      <!-- Run Status -->
      <div class="card">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-xs font-medium text-zinc-500 uppercase tracking-wider">运行状态</p>
            <p class="text-lg font-semibold mt-1" :class="runStatusColor">{{ runStatusText }}</p>
          </div>
          <div class="w-10 h-10 rounded-xl bg-zinc-100 border border-zinc-200 flex items-center justify-center">
            <Activity :size="20" class="text-zinc-700" />
          </div>
        </div>
      </div>

      <!-- Services Count -->
      <div class="card">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-xs font-medium text-zinc-500 uppercase tracking-wider">监控站点</p>
            <p class="text-2xl font-bold text-zinc-950 mt-1">{{ stats.monitored_sites_count?.toLocaleString() ?? '-' }}</p>
          </div>
          <div class="w-10 h-10 rounded-xl bg-zinc-100 border border-zinc-200 flex items-center justify-center">
            <Server :size="20" class="text-zinc-700" />
          </div>
        </div>
      </div>
    </div>

    <!-- Service Stats Table -->
    <div class="card p-0">
      <div class="px-5 py-4 border-b border-zinc-200 flex flex-wrap items-center justify-between gap-3">
        <h3 class="text-sm font-semibold text-zinc-800">服务日志统计</h3>
        <div class="flex flex-wrap items-center gap-2">
          <button
            v-for="option in serviceStatsRangeOptions"
            :key="option.value"
            @click="setServiceStatsRange(option.value)"
            class="px-3 py-1.5 rounded-lg text-xs font-medium transition-colors"
            :class="serviceStatsMinutes === option.value ? 'bg-blue-500/20 text-blue-500 border border-blue-500/30' : 'bg-zinc-100 text-zinc-500 border border-zinc-300 hover:bg-zinc-200'"
          >
            {{ option.label }}
          </button>
        </div>
      </div>
      <div class="overflow-x-auto">
        <table class="w-full text-sm" v-if="stats.services && stats.services.length > 0">
          <thead>
            <tr class="border-b border-zinc-200 text-zinc-500 text-xs uppercase tracking-wider">
              <th class="text-left px-5 py-3 font-medium">服务名称</th>
              <th class="text-right px-5 py-3 font-medium">日志数量</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="(svc, idx) in stats.services"
              :key="svc.service_name"
              class="border-b border-zinc-200/50 last:border-0 hover:bg-zinc-100/30 transition-colors"
            >
              <td class="px-5 py-3 text-zinc-800">
                <span class="flex items-center gap-2">
                  <span class="w-1.5 h-1.5 rounded-full bg-blue-400 inline-block"></span>
                  {{ svc.service_name }}
                </span>
              </td>
              <td class="px-5 py-3 text-right text-zinc-950 font-mono">{{ svc.count?.toLocaleString() }}</td>
            </tr>
          </tbody>
        </table>
        <div v-else class="px-5 py-8 text-center text-zinc-500 text-sm">
          暂无服务数据
        </div>
      </div>
    </div>

    <!-- Quick Actions -->
    <div class="card">
      <h3 class="text-sm font-semibold text-zinc-800 mb-3">快捷操作</h3>
      <div class="flex flex-wrap gap-3">
        <button @click="handleFetch(15)" :disabled="fetching" class="btn-primary text-sm flex items-center gap-2">
          <RefreshCw :size="14" :class="{ 'animate-spin': fetching }" />
          拉取最近 15 分钟日志
        </button>
        <button @click="handleFetch(60)" :disabled="fetching" class="btn-secondary text-sm flex items-center gap-2">
          <RefreshCw :size="14" :class="{ 'animate-spin': fetching }" />
          拉取最近 1 小时日志
        </button>
        <button @click="handleFetch(1440)" :disabled="fetching" class="btn-secondary text-sm flex items-center gap-2">
          <RefreshCw :size="14" :class="{ 'animate-spin': fetching }" />
          拉取最近 1 天日志
        </button>
        <router-link to="/logs" class="btn-secondary text-sm flex items-center gap-2 no-underline">
          <ScrollText :size="14" />
          查看所有日志
        </router-link>
      </div>
      <p v-if="fetchResult" class="mt-3 text-xs" :class="fetchResult.includes('失败') ? 'text-red-400' : 'text-green-400'">
        {{ fetchResult }}
      </p>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { ScrollText, Activity, Server, RefreshCw } from 'lucide-vue-next'
import { getStats, fetchLogsManual } from '../lib/api.js'

const props = defineProps({
  aiPaused: Boolean,
})
defineEmits(['toggle-ai', 'notify'])

const stats = ref({ total_logs: 0, monitored_sites_count: 0, services: [], ai_paused: false, run_status: '' })
const fetching = ref(false)
const fetchResult = ref('')
const serviceStatsMinutes = ref(720)

let refreshTimer = null

const serviceStatsRangeOptions = [
  { label: '6小时', value: 360 },
  { label: '12小时', value: 720 },
  { label: '1天', value: 1440 },
  { label: '2天', value: 2880 },
]

const runStatusText = computed(() => {
  const s = stats.value.run_status
  if (!s) return '未知'
  if (s === 'idle') return '空闲中'
  if (s === 'running') return '后台监控中'
  if (s === 'fetching (manual)') return '手动拉取中'
  if (s.startsWith('fetching')) return '拉取中'
  if (s === 'stopped') return '已停止'
  if (s === 'error') return '运行异常'
  return '处理中'
})

const runStatusColor = computed(() => {
  const s = stats.value.run_status
  if (s === 'running') return 'text-green-400'
  if (s === 'fetching (manual)' || s.startsWith('fetching')) return 'text-blue-400'
  if (s === 'stopped') return 'text-zinc-500'
  if (s === 'error') return 'text-red-400'
  return 'text-yellow-400'
})

onMounted(async () => {
  await loadStats()
  refreshTimer = setInterval(loadStats, 5000)
})

onUnmounted(() => {
  if (refreshTimer) clearInterval(refreshTimer)
})

async function loadStats() {
  try {
    stats.value = await getStats({ service_stats_minutes: serviceStatsMinutes.value })
  } catch (err) {
    console.error('Failed to load stats:', err)
  }
}

function setServiceStatsRange(minutes) {
  if (serviceStatsMinutes.value === minutes) return
  serviceStatsMinutes.value = minutes
  loadStats()
}

async function handleFetch(minutes) {
  fetching.value = true
  fetchResult.value = ''
  try {
    const result = await fetchLogsManual(minutes)
    fetchResult.value = result
  } catch (err) {
    fetchResult.value = '拉取失败: ' + err
  } finally {
    fetching.value = false
    setTimeout(() => {
      loadStats()
    }, 1000)
  }
}
</script>
