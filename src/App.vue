<template>
  <div class="flex h-screen text-zinc-900 app-shell">
    <!-- Sidebar -->
    <Sidebar :ai-paused="aiPaused" @toggle-ai="handleToggleAi" />

    <!-- Main Content Area -->
    <div class="flex-1 flex flex-col min-w-0">
      <!-- Top Header Bar -->
      <header class="h-14 bg-white/70 backdrop-blur-xl border-b border-zinc-200 flex items-center justify-between px-6 shrink-0">
        <h1 class="text-base font-semibold text-zinc-900">{{ pageTitle }}</h1>
        <div class="flex items-center gap-3 text-sm text-zinc-500">
          <span class="flex items-center gap-1.5">
            <span
              class="w-2 h-2 rounded-full inline-block"
              :class="aiPaused ? 'bg-yellow-400' : 'bg-green-400'"
            ></span>
            {{ aiPaused ? 'AI 已暂停' : 'AI 已启用' }}
          </span>
        </div>
      </header>

      <!-- Page Content -->
      <main class="flex-1 overflow-auto p-6">
        <router-view v-slot="{ Component }">
          <component
            :is="Component"
            :ai-paused="aiPaused"
            @toggle-ai="handleToggleAi"
            @notify="handleNotify"
          />
        </router-view>
      </main>
    </div>

    <!-- Toast Notification -->
    <Transition name="toast">
          <div
        v-if="toast.show"
        class="fixed bottom-6 right-6 z-50 px-5 py-3 rounded-xl shadow-lg text-sm font-medium border"
        :class="toast.type === 'success' ? 'bg-emerald-50 text-emerald-700 border-emerald-200' : toast.type === 'error' ? 'bg-red-50 text-red-700 border-red-200' : 'bg-white text-zinc-800 border-zinc-200'"
      >
        {{ toast.message }}
      </div>
    </Transition>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import Sidebar from './components/Sidebar.vue'
import { getAIPauseStatus, toggleAIPause } from './lib/api.js'

const route = useRoute()

const aiPaused = ref(false)
const toast = ref({ show: false, message: '', type: 'info' })
let toastTimer = null

const pageTitle = computed(() => {
  return route.meta?.title || 'Mex AI Assistant'
})

onMounted(async () => {
  try {
    aiPaused.value = await getAIPauseStatus()
  } catch (err) {
    console.error('Failed to load AI pause status:', err)
  }
})

async function handleToggleAi() {
  const newState = !aiPaused.value
  try {
    await toggleAIPause(newState)
    aiPaused.value = newState
    showToast(newState ? 'AI 已暂停' : 'AI 已恢复', 'success')
  } catch (err) {
    showToast('切换 AI 状态失败: ' + err, 'error')
  }
}

function handleNotify({ message, type = 'info' }) {
  showToast(message, type)
}

function showToast(message, type = 'info') {
  if (toastTimer) clearTimeout(toastTimer)
  toast.value = { show: true, message, type }
  toastTimer = setTimeout(() => {
    toast.value.show = false
  }, 3000)
}

watch(
  () => route.path,
  () => {
    // close toast on navigation
    if (toast.value.show) {
      toast.value.show = false
      if (toastTimer) clearTimeout(toastTimer)
    }
  }
)
</script>

<style scoped>
.app-shell {
  background:
    linear-gradient(90deg, rgba(255, 255, 255, 0.78), rgba(255, 255, 255, 0.55)),
    radial-gradient(circle at 8% 15%, rgba(23, 23, 23, 0.08), transparent 28%),
    radial-gradient(circle at 88% 8%, rgba(34, 197, 94, 0.08), transparent 24%),
    #f4f4f3;
}

.toast-enter-active,
.toast-leave-active {
  transition: all 0.3s ease;
}
.toast-enter-from {
  opacity: 0;
  transform: translateY(20px);
}
.toast-leave-to {
  opacity: 0;
  transform: translateY(20px);
}
</style>
