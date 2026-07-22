<template>
  <Transition name="modal">
    <div
      v-if="visible"
      class="fixed inset-0 z-50 flex items-center justify-center"
      @click.self="$emit('close')"
    >
      <!-- Backdrop -->
      <div class="absolute inset-0 bg-zinc-900/18 backdrop-blur-md"></div>

      <!-- Modal Content -->
      <div class="relative bg-white/95 border border-zinc-200 rounded-2xl shadow-2xl w-full max-w-3xl max-h-[85vh] flex flex-col mx-4 backdrop-blur-xl">
        <!-- Header -->
        <div class="flex items-center justify-between px-6 py-4 border-b border-zinc-200 shrink-0">
          <div class="flex items-center gap-3">
            <h3 class="text-base font-semibold text-zinc-950">日志详情</h3>
            <span class="text-xs text-zinc-500">#{{ log?.id }}</span>
          </div>
          <button
            @click="$emit('close')"
            class="text-zinc-500 hover:text-zinc-800 transition-colors p-1 rounded hover:bg-zinc-100"
          >
            <X :size="18" />
          </button>
        </div>

        <!-- Body -->
        <div class="flex-1 overflow-y-auto p-6 space-y-4" v-if="log">
          <!-- Meta Fields Grid -->
          <div class="grid grid-cols-2 gap-4">
            <div>
              <label class="block text-xs font-medium text-zinc-500 mb-1">主机 IP</label>
              <p class="text-sm text-zinc-800 font-mono">{{ log.host_ip || '-' }}</p>
            </div>
            <div>
              <label class="block text-xs font-medium text-zinc-500 mb-1">时间戳</label>
              <p class="text-sm text-zinc-800">{{ formatTimestamp(log.timestamp) }}</p>
            </div>
            <div>
              <label class="block text-xs font-medium text-zinc-500 mb-1">服务名称</label>
              <p class="text-sm text-zinc-800">{{ log.service_name || '-' }}</p>
            </div>
            <div>
              <label class="block text-xs font-medium text-zinc-500 mb-1">环境</label>
              <p class="text-sm text-zinc-800">{{ log.env || '-' }}</p>
            </div>
            <div>
              <label class="block text-xs font-medium text-zinc-500 mb-1">唯一键</label>
              <p class="text-sm text-zinc-800 font-mono text-ellipsis overflow-hidden whitespace-nowrap">{{ log.unique_key || '-' }}</p>
            </div>
            <div>
              <label class="block text-xs font-medium text-zinc-500 mb-1">AI 等级</label>
              <span
                v-if="log.ai_level"
                class="inline-flex items-center px-2 py-0.5 rounded text-xs font-medium"
                :class="levelBadgeClass(log.ai_level)"
              >
                {{ log.ai_level }}
              </span>
              <span v-else class="text-sm text-zinc-500">-</span>
            </div>
          </div>

          <!-- Full Body -->
          <div>
            <label class="block text-xs font-medium text-zinc-500 mb-2">日志内容</label>
            <pre class="bg-zinc-50 border border-zinc-200 rounded-lg p-4 text-sm text-zinc-700 font-mono whitespace-pre-wrap break-all max-h-60 overflow-y-auto">{{ log.body || '(空)' }}</pre>
          </div>

          <!-- AI Analysis -->
          <div v-if="log.ai_content || log.ai_desc">
            <label class="block text-xs font-medium text-zinc-500 mb-2">AI 分析</label>
            <div class="bg-zinc-50 border border-zinc-200 rounded-lg p-4 space-y-3">
              <div v-if="log.ai_content">
                <p class="text-xs text-zinc-500 mb-1">分析内容</p>
                <p class="text-sm text-zinc-800 whitespace-pre-wrap">{{ log.ai_content }}</p>
              </div>
              <div v-if="log.ai_desc">
                <p class="text-xs text-zinc-500 mb-1">分析描述</p>
                <p class="text-sm text-zinc-800 whitespace-pre-wrap">{{ log.ai_desc }}</p>
              </div>
            </div>
          </div>
        </div>

        <!-- Empty state -->
        <div v-else class="flex-1 flex items-center justify-center">
          <p class="text-zinc-500">加载中...</p>
        </div>

        <!-- Footer -->
        <div class="px-6 py-4 border-t border-zinc-200 flex justify-end shrink-0">
          <button @click="$emit('close')" class="btn-secondary text-sm">关闭</button>
        </div>
      </div>
    </div>
  </Transition>
</template>

<script setup>
import { X } from 'lucide-vue-next'

defineProps({
  visible: Boolean,
  log: {
    type: Object,
    default: null,
  },
})

defineEmits(['close'])

function formatTimestamp(ts) {
  if (!ts) return '-'
  const d = new Date(ts)
  return d.toLocaleString('zh-CN', {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
    second: '2-digit',
  })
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
.modal-enter-active,
.modal-leave-active {
  transition: all 0.2s ease;
}
.modal-enter-from,
.modal-leave-to {
  opacity: 0;
}
.modal-enter-from .relative,
.modal-leave-to .relative {
  transform: scale(0.95);
}
</style>
