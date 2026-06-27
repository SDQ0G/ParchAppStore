<template>
  <div class="layout" :class="{ dark: isDark }">
    <aside class="sidebar">
      <h2>Parch Store</h2>
      <ul>
        <li :class="{ active: view === 'home' }" @click="view = 'home'; selectedApp = null">🏠 Home</li>
        <li :class="{ active: view === 'installed' }" @click="view = 'installed'; selectedApp = null">📦 Installed</li>
        <li :class="{ active: view === 'updates' }" @click="view = 'updates'; selectedApp = null">
          🔄 Updates
          <span v-if="updates.length > 0" class="badge">{{ updates.length }}</span>
        </li>
      </ul>
      <button class="theme-btn" @click="toggleDark">
        {{ isDark ? '☀️ Light' : '🌙 Dark' }}
      </button>
    </aside>

    <main class="content">

      <!-- APP DETAILS -->
      <div v-if="selectedApp">
        <button class="back-btn" @click="selectedApp = null">← Back</button>
        <div class="details-card">
          <div class="details-icon-wrap">
            <img v-if="selectedApp.iconPath" :src="selectedApp.iconPath" class="details-img" />
            <span v-else class="details-icon-letter">{{ selectedApp.name[0].toUpperCase() }}</span>
          </div>
          <div class="details-info">
            <h1>{{ selectedApp.name }}</h1>
            <p class="details-version">Version: {{ selectedApp.version || 'unknown' }}</p>
            <p class="details-desc">{{ selectedApp.description || 'No description available.' }}</p>
            <div class="details-actions">
              <button v-if="!selectedApp.installed" @click="installApp(selectedApp)" :disabled="selectedApp.loading">
                {{ selectedApp.loading ? 'Installing...' : 'Install' }}
              </button>
              <button v-else class="remove-btn" @click="removeApp(selectedApp)" :disabled="selectedApp.loading">
                {{ selectedApp.loading ? 'Removing...' : 'Remove' }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- HOME -->
      <div v-else-if="view === 'home'">
        <h1>Welcome to Parch Store</h1>
        <p class="subtitle">Discover and install apps for your system</p>

        <div class="search-row">
          <input v-model="browseSearch" class="search-box" placeholder="Search packages..." @input="doSearch" />
          <div class="sort-wrapper">
            <select v-model="sortBy">
              <option value="name-asc">Name A→Z</option>
              <option value="name-desc">Name Z→A</option>
              <option value="version-asc">Version ↑</option>
              <option value="version-desc">Version ↓</option>
            </select>
          </div>
        </div>

        <div v-if="searching" class="empty">Searching...</div>

        <div v-else-if="searchResults.length > 0">
          <h2 class="section-title">🔍 Search Results</h2>
          <div class="app-grid">
            <div class="app-card" v-for="app in sortedResults" :key="app.name" @click="selectedApp = app">
              <div class="app-icon-wrap">
                <img v-if="app.iconPath" :src="app.iconPath" class="app-img" />
                <span v-else class="app-letter">{{ app.name[0].toUpperCase() }}</span>
              </div>
              <h3>{{ app.name }}</h3>
              <p>{{ app.version }}</p>
              <button @click.stop="installApp(app)" :disabled="app.loading || app.installed">
                {{ app.installed ? '✅ Installed' : app.loading ? 'Installing...' : 'Install' }}
              </button>
            </div>
          </div>
        </div>

        <div v-else>
          <h2 class="section-title">⭐ Featured Apps</h2>
          <div class="app-grid">
            <div class="app-card" v-for="app in featuredApps" :key="app.name" @click="selectedApp = app">
              <div class="app-icon-wrap">
                <img v-if="app.iconPath" :src="app.iconPath" class="app-img" />
                <span v-else class="app-letter">{{ app.name[0].toUpperCase() }}</span>
              </div>
              <h3>{{ app.name }}</h3>
              <p>{{ app.description }}</p>
              <button @click.stop="quickInstall(app)" :disabled="app.loading || app.installed">
                {{ app.installed ? '✅ Installed' : app.loading ? 'Installing...' : 'Install' }}
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- INSTALLED -->
      <div v-else-if="view === 'installed'">
        <h1>Installed Packages</h1>
        <div class="search-row">
          <input v-model="installedSearch" class="search-box" placeholder="Filter installed..." />
          <div class="sort-wrapper">
            <select v-model="sortBy">
              <option value="name-asc">Name A→Z</option>
              <option value="name-desc">Name Z→A</option>
              <option value="version-asc">Version ↑</option>
              <option value="version-desc">Version ↓</option>
            </select>
          </div>
        </div>
        <div class="app-grid">
          <div class="app-card" v-for="app in sortedInstalled" :key="app.name" @click="selectedApp = app">
            <div class="app-icon-wrap">
              <img v-if="app.iconPath" :src="app.iconPath" class="app-img" />
              <span v-else class="app-letter">{{ app.name[0].toUpperCase() }}</span>
            </div>
            <h3>{{ app.name }}</h3>
            <p>{{ app.version }}</p>
            <button class="remove-btn" @click.stop="removeApp(app)" :disabled="app.loading">
              {{ app.loading ? 'Removing...' : 'Remove' }}
            </button>
          </div>
        </div>
      </div>

      <!-- UPDATES -->
      <div v-else-if="view === 'updates'">
        <h1>Available Updates</h1>
        <p class="subtitle">{{ updates.length }} packages can be updated</p>
        <button class="update-all-btn" @click="updateAll" :disabled="updating">
          {{ updating ? 'Updating...' : '⬆️ Update All' }}
        </button>
        <div class="app-grid" style="margin-top: 20px">
          <div class="app-card" v-for="pkg in updates" :key="pkg.name">
            <div class="app-icon-wrap">
              <img v-if="pkg.iconPath" :src="pkg.iconPath" class="app-img" />
              <span v-else class="app-letter">{{ pkg.name[0].toUpperCase() }}</span>
            </div>
            <h3>{{ pkg.name }}</h3>
            <p>{{ pkg.oldVersion }} → {{ pkg.newVersion }}</p>
          </div>
        </div>
        <p v-if="updates.length === 0" class="empty">✅ Everything is up to date!</p>
      </div>

    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const view = ref('home')
const isDark = ref(false)
const installedSearch = ref('')
const browseSearch = ref('')
const sortBy = ref(localStorage.getItem('sortBy') || 'name-asc')
const installedApps = ref<any[]>([])
const searchResults = ref<any[]>([])
const searching = ref(false)
const selectedApp = ref<any>(null)
const updates = ref<any[]>([])
const updating = ref(false)
let searchTimeout: any = null

watch(sortBy, val => localStorage.setItem('sortBy', val))
watch(isDark, val => localStorage.setItem('darkMode', val ? '1' : '0'))

const featuredApps = ref([
  { name: 'firefox', description: 'Fast and privacy-focused web browser', installed: false, loading: false, iconPath: null },
  { name: 'vlc', description: 'Versatile media player', installed: false, loading: false, iconPath: null },
  { name: 'gimp', description: 'Powerful image editor', installed: false, loading: false, iconPath: null },
  { name: 'code', description: 'Visual Studio Code editor', installed: false, loading: false, iconPath: null },
  { name: 'telegram-desktop', description: 'Fast and secure messenger', installed: false, loading: false, iconPath: null },
  { name: 'libreoffice-still', description: 'Free and open office suite', installed: false, loading: false, iconPath: null },
])

async function loadIcon(app: any) {
  const data = await invoke<string | null>('get_app_icon', { name: app.name })
  app.iconPath = data
}

onMounted(async () => {
  const saved = localStorage.getItem('darkMode')
  if (saved !== null) {
    isDark.value = saved === '1'
  } else {
    isDark.value = window.matchMedia('(prefers-color-scheme: dark)').matches
  }
  window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', e => {
    if (localStorage.getItem('darkMode') === null) isDark.value = e.matches
  })

  const packages = await invoke<string[]>('get_installed_packages')
  const installedNames = new Set(packages.map(p => p.split(' ')[0]))

  installedApps.value = packages.map(pkg => {
    const parts = pkg.split(' ')
    return { name: parts[0], version: parts[1] || '', installed: true, loading: false, iconPath: null }
  })

  for (const app of installedApps.value) loadIcon(app)

  featuredApps.value.forEach(app => {
    app.installed = installedNames.has(app.name)
    loadIcon(app)
  })

  await loadUpdates()
})

async function loadUpdates() {
  const result = await invoke<string[]>('get_updates')
  updates.value = result.map(line => {
    const parts = line.split(' ')
    return { name: parts[0], oldVersion: parts[1] || '', newVersion: parts[3] || '', iconPath: null }
  })
  for (const pkg of updates.value) loadIcon(pkg)
}

async function updateAll() {
  updating.value = true
  try {
    await invoke('update_all')
    await loadUpdates()
    const packages = await invoke<string[]>('get_installed_packages')
    installedApps.value = packages.map(pkg => {
      const parts = pkg.split(' ')
      return { name: parts[0], version: parts[1] || '', installed: true, loading: false, iconPath: null }
    })
    for (const app of installedApps.value) loadIcon(app)
  } catch (e) {
    alert('Failed: ' + e)
  }
  updating.value = false
}

function toggleDark() {
  isDark.value = !isDark.value
}

function sortList(list: any[]) {
  return [...list].sort((a, b) => {
    if (sortBy.value === 'name-asc') return a.name.localeCompare(b.name)
    if (sortBy.value === 'name-desc') return b.name.localeCompare(a.name)
    if (sortBy.value === 'version-asc') return a.version.localeCompare(b.version)
    if (sortBy.value === 'version-desc') return b.version.localeCompare(a.version)
    return 0
  })
}

function doSearch() {
  if (!browseSearch.value) {
    searchResults.value = []
    return
  }
  clearTimeout(searchTimeout)
  searchTimeout = setTimeout(async () => {
    searching.value = true
    const results = await invoke<string[]>('search_packages', { query: browseSearch.value })
    const installedNames = new Set(installedApps.value.map(a => a.name))
    searchResults.value = results.map(line => {
      const parts = line.split('/')
      const rest = parts[parts.length - 1].split(' ')
      const name = rest[0]
      const version = rest[1] || ''
      return { name, version, installed: installedNames.has(name), loading: false, iconPath: null }
    })
    for (const app of searchResults.value) loadIcon(app)
    searching.value = false
  }, 400)
}

const filteredInstalled = computed(() => {
  return installedApps.value.filter(a =>
    a.name.toLowerCase().includes(installedSearch.value.toLowerCase())
  )
})

const sortedInstalled = computed(() => sortList(filteredInstalled.value))
const sortedResults = computed(() => sortList(searchResults.value))

async function installApp(app: any) {
  app.loading = true
  try {
    await invoke('install_package', { name: app.name })
    app.installed = true
    const newApp = { name: app.name, version: app.version, installed: true, loading: false, iconPath: null }
    installedApps.value.push(newApp)
    loadIcon(newApp)
  } catch (e) {
    alert('Failed: ' + e)
  }
  app.loading = false
}

async function quickInstall(app: any) {
  app.loading = true
  try {
    await invoke('install_package', { name: app.name })
    app.installed = true
    const newApp = { name: app.name, version: '', installed: true, loading: false, iconPath: null }
    installedApps.value.push(newApp)
    loadIcon(newApp)
  } catch (e) {
    alert('Failed: ' + e)
  }
  app.loading = false
}

async function removeApp(app: any) {
  app.loading = true
  try {
    await invoke('remove_package', { name: app.name })
    installedApps.value = installedApps.value.filter(a => a.name !== app.name)
    if (selectedApp.value?.name === app.name) selectedApp.value = null
  } catch (e) {
    alert('Failed: ' + e)
  }
  app.loading = false
}
</script>

<style>
* { margin: 0; padding: 0; box-sizing: border-box; }

.layout { display: flex; height: 100vh; background: #f0f0f0; color: #111; transition: all 0.3s; }
.layout.dark { background: #11111b; color: #cdd6f4; }

.sidebar { width: 220px; background: #1e1e2e; color: white; padding: 20px; flex-shrink: 0; display: flex; flex-direction: column; }
.sidebar h2 { margin-bottom: 20px; font-size: 18px; }
.sidebar ul { list-style: none; flex: 1; }
.sidebar li { padding: 10px; cursor: pointer; border-radius: 8px; margin-bottom: 4px; display: flex; align-items: center; }
.sidebar li:hover, .sidebar li.active { background: #313244; }
.badge { background: #e74c3c; color: white; border-radius: 10px; padding: 1px 7px; font-size: 11px; margin-left: auto; }
.theme-btn { background: #313244; color: white; border: none; padding: 10px; border-radius: 8px; cursor: pointer; width: 100%; }
.theme-btn:hover { background: #45475a; }

.content { flex: 1; padding: 30px; overflow-y: auto; }
.content h1 { margin-bottom: 8px; }
.subtitle { color: #888; margin-bottom: 24px; }
.section-title { margin-bottom: 16px; font-size: 18px; }

.back-btn { background: none; color: #6c63ff; border: none; font-size: 16px; cursor: pointer; margin-bottom: 20px; padding: 0; }
.back-btn:hover { text-decoration: underline; }

.details-card { display: flex; gap: 24px; background: white; border-radius: 16px; padding: 24px; box-shadow: 0 2px 12px rgba(0,0,0,0.1); }
.dark .details-card { background: #1e1e2e; }
.details-icon-wrap { width: 80px; height: 80px; flex-shrink: 0; display: flex; align-items: center; justify-content: center; }
.details-img { width: 80px; height: 80px; object-fit: contain; }
.details-icon-letter { width: 80px; height: 80px; background: #6c63ff; color: white; border-radius: 16px; display: flex; align-items: center; justify-content: center; font-size: 36px; font-weight: bold; }
.details-info { flex: 1; }
.details-info h1 { margin-bottom: 8px; }
.details-version { color: #888; margin-bottom: 8px; font-size: 14px; }
.details-desc { margin-bottom: 20px; line-height: 1.6; }
.details-actions button { padding: 10px 24px; font-size: 14px; }

.search-row { display: flex; gap: 10px; margin-bottom: 20px; align-items: center; }
.search-box { flex: 1; padding: 10px 16px; border-radius: 10px; border: 1px solid #ddd; font-size: 15px; outline: none; background: white; color: #111; }
.dark .search-box { background: #1e1e2e; border-color: #45475a; color: #cdd6f4; }

.sort-wrapper { position: relative; }
.sort-wrapper select { appearance: none; -webkit-appearance: none; padding: 10px 32px 10px 14px; border-radius: 10px; border: 1px solid #ddd; outline: none; background: white; color: #111; font-size: 14px; cursor: pointer; color-scheme: light; }
.dark .sort-wrapper select { background: #313244; border-color: #45475a; color: #cdd6f4; color-scheme: dark; }
.sort-wrapper::after { content: '▾'; position: absolute; right: 10px; top: 50%; transform: translateY(-50%); pointer-events: none; color: #888; }

.update-all-btn { background: #6c63ff; color: white; border: none; padding: 10px 24px; border-radius: 10px; cursor: pointer; font-size: 14px; }
.update-all-btn:disabled { background: #aaa; cursor: not-allowed; }

.app-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(160px, 1fr)); gap: 16px; }
.app-card { background: white; border-radius: 12px; padding: 16px; text-align: center; box-shadow: 0 2px 8px rgba(0,0,0,0.1); cursor: pointer; transition: transform 0.1s; }
.app-card:hover { transform: translateY(-2px); }
.dark .app-card { background: #1e1e2e; }

.app-icon-wrap { width: 48px; height: 48px; margin: 0 auto 8px; display: flex; align-items: center; justify-content: center; }
.app-img { width: 48px; height: 48px; object-fit: contain; }
.app-letter { width: 48px; height: 48px; background: #6c63ff; color: white; border-radius: 12px; display: flex; align-items: center; justify-content: center; font-size: 22px; font-weight: bold; }

.app-card h3 { margin-bottom: 4px; font-size: 13px; word-break: break-all; }
.app-card p { font-size: 11px; color: #888; margin-bottom: 12px; }

button { background: #6c63ff; color: white; border: none; padding: 6px 14px; border-radius: 8px; cursor: pointer; font-size: 12px; }
button:hover { background: #574fd6; }
button:disabled { background: #aaa; cursor: not-allowed; }
.remove-btn { background: #e74c3c; }
.remove-btn:hover { background: #c0392b; }
.empty { color: #888; margin-top: 20px; }
</style>