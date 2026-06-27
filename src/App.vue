<template>
  <div class="layout">
    <aside class="sidebar">
      <h2>Parch Store</h2>
      <ul>
        <li>🏠 خانه</li>
        <li>🔍 جستجو</li>
        <li>📦 نصب‌شده‌ها</li>
      </ul>
    </aside>
    <main class="content">
      <input v-model="search" class="search-box" placeholder="جستجو کن..." />
      <h1>برنامه‌های پیشنهادی</h1>
      <div class="app-grid">
        <div class="app-card" v-for="app in filteredApps" :key="app.name">
          <span class="app-icon">{{ app.icon }}</span>
          <h3>{{ app.name }}</h3>
          <p>{{ app.description }}</p>
          <button @click="install(app)">
            {{ app.installed ? '✅ نصب شد' : 'نصب' }}
          </button>
        </div>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const search = ref('')
const apps = ref<any[]>([])

onMounted(async () => {
  try {
    const packages = await invoke<string[]>('get_installed_packages')
    apps.value = packages.map(pkg => {
      const [name] = pkg.split(' ')
      return { name, icon: '📦', description: 'پکیج نصب‌شده', installed: true }
    })
  } catch (e) {
    apps.value = [
      { name: 'Firefox', icon: '🦊', description: 'مرورگر وب', installed: false },
      { name: 'VLC', icon: '🎬', description: 'پخش‌کننده رسانه', installed: false },
      { name: 'GIMP', icon: '🎨', description: 'ویرایش تصویر', installed: false },
      { name: 'VSCode', icon: '💻', description: 'ویرایشگر کد', installed: false },
    ]
  }
})

const filteredApps = computed(() => {
  return apps.value.filter(app =>
    app.name.toLowerCase().includes(search.value.toLowerCase())
  )
})

function install(app: any) {
  app.installed = true
}
</script>

<style>
* { margin: 0; padding: 0; box-sizing: border-box; }
body { background: #f0f0f0; }
.layout { display: flex; height: 100vh; }
.sidebar { width: 220px; background: #1e1e2e; color: white; padding: 20px; flex-shrink: 0; }
.sidebar h2 { margin-bottom: 20px; font-size: 18px; }
.sidebar ul { list-style: none; }
.sidebar li { padding: 10px; cursor: pointer; border-radius: 8px; }
.sidebar li:hover { background: #313244; }
.content { flex: 1; padding: 30px; overflow-y: auto; }
.search-box { width: 100%; padding: 10px 16px; border-radius: 10px; border: 1px solid #ddd; font-size: 15px; margin-bottom: 20px; outline: none; }
.content h1 { margin-bottom: 20px; }
.app-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 16px; }
.app-card { background: white; border-radius: 12px; padding: 16px; text-align: center; box-shadow: 0 2px 8px rgba(0,0,0,0.1); }
.app-icon { font-size: 40px; }
.app-card h3 { margin: 8px 0 4px; }
.app-card p { font-size: 12px; color: #666; margin-bottom: 12px; }
button { background: #6c63ff; color: white; border: none; padding: 6px 16px; border-radius: 8px; cursor: pointer; }
button:hover { background: #574fd6; }
</style>