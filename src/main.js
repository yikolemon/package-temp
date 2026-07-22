import { createApp } from 'vue'
import { createRouter, createWebHashHistory } from 'vue-router'
import App from './App.vue'
import './style.css'

import Dashboard from './views/Dashboard.vue'
import LogViewer from './views/LogViewer.vue'
import Settings from './views/Settings.vue'

const routes = [
  { path: '/', component: Dashboard, meta: { title: '仪表盘' } },
  { path: '/logs', component: LogViewer, meta: { title: '日志查看' } },
  { path: '/settings', component: Settings, meta: { title: '设置' } },
]

const router = createRouter({
  history: createWebHashHistory(),
  routes,
})

const app = createApp(App)
app.use(router)
app.mount('#app')
