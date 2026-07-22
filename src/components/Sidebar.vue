<template>
  <aside class="w-60 bg-white/72 backdrop-blur-xl border-r border-zinc-200 flex flex-col h-full shrink-0 shadow-sm">
    <!-- Logo / Title -->
    <div class="flex items-center gap-3 px-5 py-4 border-b border-zinc-200">
      <div class="w-8 h-8 rounded-xl bg-zinc-950 flex items-center justify-center shadow-sm">
        <span class="text-white font-bold text-sm">M</span>
      </div>
      <div>
        <span class="block text-zinc-950 font-semibold text-base leading-tight">Mex AI</span>
        <span class="block text-[11px] text-zinc-500 leading-tight">Assistant Client</span>
      </div>
    </div>

    <!-- Nav Items -->
    <nav class="flex-1 px-3 py-4 space-y-1">
      <router-link
        v-for="item in navItems"
        :key="item.path"
        :to="item.path"
        class="flex items-center gap-3 px-3 py-2.5 rounded-xl text-sm transition-all duration-150"
        :class="isActive(item.path) ? 'bg-zinc-950 text-white shadow-sm' : 'text-zinc-500 hover:text-zinc-950 hover:bg-zinc-100'"
      >
        <component :is="item.icon" :size="18" />
        <span>{{ item.label }}</span>
      </router-link>
    </nav>

    <!-- AI Pause Toggle -->
    <div class="px-3 py-4 border-t border-zinc-200">
      <button
        @click="$emit('toggle-ai')"
        class="flex items-center gap-3 w-full px-3 py-2.5 rounded-xl text-sm transition-all duration-150 border"
        :class="aiPaused ? 'text-amber-700 bg-amber-50 border-amber-200 hover:bg-amber-100' : 'text-emerald-700 bg-emerald-50 border-emerald-200 hover:bg-emerald-100'"
      >
        <component :is="aiPaused ? CirclePause : PauseCircle" :size="18" />
        <span>{{ aiPaused ? 'AI 已暂停' : 'AI 运行中' }}</span>
      </button>
    </div>
  </aside>
</template>

<script setup>
import { useRoute } from 'vue-router'
import { LayoutDashboard, ScrollText, Settings, CirclePause, PauseCircle } from 'lucide-vue-next'

defineProps({
  aiPaused: {
    type: Boolean,
    default: false,
  },
})

defineEmits(['toggle-ai'])

const route = useRoute()

const navItems = [
  { path: '/', label: '仪表盘', icon: LayoutDashboard },
  { path: '/logs', label: '日志查看', icon: ScrollText },
  { path: '/settings', label: '设置', icon: Settings },
]

function isActive(path) {
  if (path === '/') return route.path === '/'
  return route.path.startsWith(path)
}
</script>
