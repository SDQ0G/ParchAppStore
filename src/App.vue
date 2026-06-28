<template>
  <div class="layout" :class="{ dark: isDark }">

    <!-- TOP BAR -->
    <header class="topbar">
      <span class="topbar-brand">Parch Store</span>

      <!-- Activity button -->
      <button
        class="topbar-activity-btn"
        :class="{ 'has-active': hasActiveDownloads }"
        @click="togglePanel"
        v-if="dlItems.length > 0"
      >
        <span class="activity-icon">⬇</span>
        <span class="activity-label">{{ hasActiveDownloads ? 'Installing...' : 'Activity' }}</span>
        <span class="activity-count">{{ dlItems.length }}</span>
        <span class="activity-chevron">{{ panelOpen ? '▴' : '▾' }}</span>
      </button>

      <!-- Dropdown panel -->
      <Transition name="panel">
        <div v-if="panelOpen && dlItems.length > 0" class="activity-panel">
          <div class="panel-header">
            <span>Downloads & Activity</span>
            <button class="panel-clear" @click="clearDone">Clear done</button>
          </div>
          <div class="panel-list">
            <div class="panel-item" v-for="item in dlItems" :key="item.id">
              <div class="panel-item-row">
                <div class="panel-item-icon" :class="item.status">
                  <span v-if="item.status === 'running'">⬇</span>
                  <span v-else-if="item.status === 'done'">✓</span>
                  <span v-else>✕</span>
                </div>
                <div class="panel-item-info">
                  <div class="panel-item-name">{{ item.name }}</div>
                  <div class="panel-item-meta">
                    <span v-if="item.status === 'running'">
                      <span v-if="item.speed">{{ item.speed }} &nbsp;·&nbsp;</span>
                      <span v-if="item.remaining">{{ item.remaining }} remaining &nbsp;·&nbsp;</span>
                      <span>{{ item.percent }}%</span>
                    </span>
                    <span v-else-if="item.status === 'done'" class="meta-done">Completed</span>
                    <span v-else class="meta-error">Failed</span>
                  </div>
                  <div class="panel-progress-track">
                    <div
                      class="panel-progress-fill"
                      :class="item.status"
                      :style="{ width: item.percent + '%' }"
                    ></div>
                  </div>
                </div>
                <div class="panel-item-pct" :class="item.status">{{ item.percent }}%</div>
              </div>
            </div>
          </div>
        </div>
      </Transition>

      <div class="topbar-right">
        <button class="theme-btn" @click="toggleDark">
          {{ isDark ? '☀️' : '🌙' }}
        </button>
      </div>
    </header>

    <div class="body-row">
      <aside class="sidebar">
        <ul>
          <li :class="{ active: view === 'home' }" @click="view = 'home'; selectedApp = null">🏠 Home</li>
          <li :class="{ active: view === 'installed' }" @click="view = 'installed'; selectedApp = null">📦 Installed</li>
          <li :class="{ active: view === 'updates' }" @click="view = 'updates'; selectedApp = null">
            🔄 Updates
            <span v-if="updates.length > 0" class="badge">{{ updates.length }}</span>
          </li>
        </ul>
        <div class="sidebar-credit">SDQ0G</div>
      </aside>

      <main class="content" @click="panelOpen = false">

        <!-- LOADING OVERLAY -->
        <div v-if="globalLoading" class="overlay">
          <div class="spinner-box">
            <div class="spinner"></div>
            <p class="overlay-title">{{ globalLoadingMsg }}</p>
            <p class="overlay-sub">Please enter your password in the dialog that opened</p>
          </div>
        </div>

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
            <div v-for="group in groupedSearchResults" :key="group.category" class="category-section">
              <h2 class="category-title">{{ group.category }}</h2>
              <div class="app-grid">
                <div class="app-card" v-for="app in group.apps" :key="app.name" @click="openApp(app)">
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
          </div>

          <div v-else>
            <div v-for="group in groupedFeaturedApps" :key="group.category" class="category-section">
              <h2 class="category-title">{{ group.category }}</h2>
              <div class="app-grid">
                <div class="app-card" v-for="app in group.apps" :key="app.name" @click="openApp(app)">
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
            <div class="app-card" v-for="app in sortedInstalled" :key="app.name" @click="openApp(app)">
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
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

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
const globalLoading = ref(false)
const globalLoadingMsg = ref('')
let searchTimeout: any = null

// Activity panel
const panelOpen = ref(false)
const dlItems = ref<{
  id: number
  name: string
  status: 'running' | 'done' | 'error'
  percent: number
  speed: string
  remaining: string
}[]>([])
let dlIdCounter = 0

const hasActiveDownloads = computed(() => dlItems.value.some(i => i.status === 'running'))

function togglePanel(e: MouseEvent) {
  e.stopPropagation()
  panelOpen.value = !panelOpen.value
}

function clearDone() {
  dlItems.value = dlItems.value.filter(i => i.status === 'running')
}

function dlAdd(name: string): number {
  const id = ++dlIdCounter
  dlItems.value.unshift({ id, name, status: 'running', percent: 0, speed: '', remaining: '' })
  panelOpen.value = true
  return id
}

function dlUpdate(name: string, percent: number, speed: string, remaining: string) {
  const item = dlItems.value.find(i => i.name === name && i.status === 'running')
  if (!item) return
  item.percent = Math.min(percent, 99)
  item.speed = speed
  item.remaining = remaining
}

function dlDone(id: number, success: boolean) {
  const item = dlItems.value.find(i => i.id === id)
  if (!item) return
  item.percent = 100
  item.status = success ? 'done' : 'error'
  item.speed = ''
  item.remaining = ''
}

// Listen for progress events from Rust
onMounted(async () => {
  try {
    await listen<any>('install-progress', (event) => {
      const { name, percent, speed, remaining } = event.payload
      if (percent === 100) return // handled by dlDone
      dlUpdate(name, percent, speed, remaining)
    })
  } catch (e) {
    console.error('Failed to set up install-progress listener:', e)
  }

  try {
    const saved = localStorage.getItem('darkMode')
    if (saved !== null) {
      isDark.value = saved === '1'
    } else {
      isDark.value = window.matchMedia('(prefers-color-scheme: dark)').matches
    }
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', e => {
      if (localStorage.getItem('darkMode') === null) isDark.value = e.matches
    })
  } catch (e) {
    console.error('Dark mode init failed:', e)
  }

  try {
    const packages = await invoke<string[]>('get_installed_packages')
    const installedNames = new Set(packages.map(p => p.split(' ')[0]))

    installedApps.value = packages.map(pkg => {
      const parts = pkg.split(' ')
      return { name: parts[0], version: parts[1] || '', installed: true, loading: false, iconPath: null, iconLoaded: false }
    })

    runLimited(installedApps.value, 4, loadIcon)

    featuredApps.value.forEach(app => {
      app.installed = installedNames.has(app.name)
      loadIcon(app)
    })
  } catch (e) {
    console.error('Failed to load installed packages:', e)
  }

  await loadUpdates()

  console.log('[ParchStore] featured app categories:', featuredApps.value.map(a => `${a.name} -> ${a.category}`))
})

watch(sortBy, val => localStorage.setItem('sortBy', val))
watch(isDark, val => localStorage.setItem('darkMode', val ? '1' : '0'))

const featuredApps = ref([
  { name: 'firefox', description: 'Fast and privacy-focused web browser', installed: false, loading: false, iconPath: null, iconLoaded: false, category: 'Suggested', categoryLoaded: true },
  { name: 'vlc', description: 'Versatile media player', installed: false, loading: false, iconPath: null, iconLoaded: false, category: 'Suggested', categoryLoaded: true },
  { name: 'gimp', description: 'Powerful image editor', installed: false, loading: false, iconPath: null, iconLoaded: false, category: 'Suggested', categoryLoaded: true },
  { name: 'code', description: 'Visual Studio Code editor', installed: false, loading: false, iconPath: null, iconLoaded: false, category: 'Suggested', categoryLoaded: true },
  { name: 'telegram-desktop', description: 'Fast and secure messenger', installed: false, loading: false, iconPath: null, iconLoaded: false, category: 'Suggested', categoryLoaded: true },
  { name: 'libreoffice-still', description: 'Free and open office suite', installed: false, loading: false, iconPath: null, iconLoaded: false, category: 'Suggested', categoryLoaded: true },
])

async function loadIcon(app: any) {
  try {
    const data = await invoke<string | null>('get_app_icon', { name: app.name })
    app.iconPath = data
  } catch {
    app.iconPath = null
  }
  app.iconLoaded = true
}

// Runs async jobs with a max number in flight at once, so we never spawn
// dozens of concurrent `pacman` subprocesses (which makes pacman's own
// DB-lock contention slow enough to look like the whole app froze).
async function runLimited<T>(items: T[], limit: number, worker: (item: T) => Promise<void>) {
  let cursor = 0
  async function next(): Promise<void> {
    const i = cursor++
    if (i >= items.length) return
    await worker(items[i])
    return next()
  }
  const lanes = Array.from({ length: Math.min(limit, items.length) }, () => next())
  await Promise.all(lanes)
}

// The five categories we sort apps into, in display order.
const CATEGORY_ORDER = ['Suggested', 'Internet', 'Multimedia', 'Productivity', 'Development']

// Keyword signals pulled from real pacman package descriptions/groups.
// Checked in order; first match wins.
const CATEGORY_RULES: { category: string; keywords: string[] }[] = [
  {
    category: 'Development',
    keywords: ['ide', 'editor', 'compiler', 'debugger', 'programming', 'developer', 'sdk',
      'git', 'version control', 'build system', 'interpreter', 'language', 'toolchain',
      'code editor', 'devel']
  },
  {
    category: 'Internet',
    keywords: ['browser', 'web browser', 'messenger', 'messaging', 'chat client', 'email client',
      'mail client', 'ftp', 'torrent', 'irc', 'voip', 'video calling', 'social', 'rss',
      'instant messaging', '网络']
  },
  {
    category: 'Multimedia',
    keywords: ['media player', 'video player', 'audio player', 'music player', 'image viewer',
      'image editor', 'photo', 'video editor', 'audio editor', 'recording', 'codec',
      'streaming', 'graphics', 'animation', '3d', 'sound', 'mixer', 'media', 'player']
  },
  {
    category: 'Productivity',
    keywords: ['office suite', 'word processor', 'spreadsheet', 'presentation', 'note taking',
      'notes', 'pdf', 'document', 'calendar', 'task manager', 'productivity', 'office']
  },
]

// Zero-cost guess for results we haven't fetched real pacman info for yet —
// just matches the package name itself against the same keyword lists.
function guessCategoryFromName(name: string): string {
  return categorize(name.replace(/-/g, ' '), [], 'Productivity')
}

function categorize(description: string, groups: string[], fallback?: string): string {
  const text = description.toLowerCase()

  for (const rule of CATEGORY_RULES) {
    if (rule.keywords.some(k => text.includes(k))) return rule.category
  }

  // Secondary signal: pacman group names occasionally hint at purpose
  const groupText = groups.join(' ').toLowerCase()
  if (groupText.includes('gnome') || groupText.includes('kde') || groupText.includes('xfce')) {
    return 'Productivity'
  }

  return fallback || 'Productivity'
}

async function loadCategory(app: any) {
  try {
    const info = await invoke<{ description: string; groups: string[] } | null>('get_package_info', { name: app.name })
    if (info) {
      if (!app.description) app.description = info.description
      app.category = categorize(info.description, info.groups, app.category)
    } else if (!app.category) {
      app.category = 'Productivity'
    }
  } catch {
    if (!app.category) app.category = 'Productivity'
  }
  app.categoryLoaded = true
}

function groupByCategory(apps: any[]) {
  const buckets = new Map<string, any[]>()
  for (const app of apps) {
    const cat = app.category || 'Productivity'
    if (!buckets.has(cat)) buckets.set(cat, [])
    buckets.get(cat)!.push(app)
  }
  return CATEGORY_ORDER
    .filter(cat => buckets.has(cat))
    .map(cat => ({ category: cat, apps: sortList(buckets.get(cat)!) }))
}

const groupedFeaturedApps = computed(() => groupByCategory(featuredApps.value))
const groupedSearchResults = computed(() => groupByCategory(searchResults.value))

// Opens an app's detail view, lazily fetching real icon/category for apps
// that only got the cheap name-based guess (i.e. results past the first
// screenful in search) instead of eagerly loading every result up front.
function openApp(app: any) {
  selectedApp.value = app
  if (!app.iconLoaded) loadIcon(app)
  if (!app.categoryLoaded) loadCategory(app)
}


async function loadUpdates() {
  try {
    const result = await invoke<string[]>('get_updates')
    updates.value = result.map(line => {
      const parts = line.split(' ')
      return { name: parts[0], oldVersion: parts[1] || '', newVersion: parts[3] || '', iconPath: null, iconLoaded: false }
    })
    runLimited(updates.value, 4, loadIcon)
  } catch (e) {
    console.error('Failed to load updates:', e)
    updates.value = []
  }
}

async function updateAll() {
  updating.value = true
  globalLoading.value = true
  globalLoadingMsg.value = 'Updating all packages...'
  const dlId = dlAdd('System Update')
  try {
    await invoke('update_all')
    await loadUpdates()
    const packages = await invoke<string[]>('get_installed_packages')
    installedApps.value = packages.map(pkg => {
      const parts = pkg.split(' ')
      return { name: parts[0], version: parts[1] || '', installed: true, loading: false, iconPath: null, iconLoaded: false }
    })
    runLimited(installedApps.value, 4, loadIcon)
    dlDone(dlId, true)
  } catch (e) {
    dlDone(dlId, false)
    alert('Update failed: ' + e)
  }
  updating.value = false
  globalLoading.value = false
}

function toggleDark() {
  isDark.value = !isDark.value
}

function sortList(list: any[]) {
  return [...list].sort((a, b) => {
    if (sortBy.value === 'name-asc') return a.name.localeCompare(b.name)
    if (sortBy.value === 'name-desc') return b.name.localeCompare(a.name)
    if (sortBy.value === 'version-asc') return (a.version || '').localeCompare(b.version || '')
    if (sortBy.value === 'version-desc') return (b.version || '').localeCompare(a.version || '')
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
    try {
      const results = await invoke<string[]>('search_packages', { query: browseSearch.value })
      const installedNames = new Set(installedApps.value.map(a => a.name))
      searchResults.value = results.map(line => {
        const parts = line.split('/')
        const rest = parts[parts.length - 1].split(' ')
        const name = rest[0]
        const version = rest[1] || ''
        return { name, version, installed: installedNames.has(name), loading: false, iconPath: null, category: null }
      })
      searching.value = false

      // Load icons/categories for the first screenful eagerly, the rest lazily,
      // and never more than a few `pacman` subprocesses in flight at once —
      // firing one per result simultaneously is what froze the app.
      const EAGER_COUNT = 24
      const CONCURRENCY = 4
      const eager = searchResults.value.slice(0, EAGER_COUNT)
      const rest = searchResults.value.slice(EAGER_COUNT)

      runLimited(eager, CONCURRENCY, async (app) => {
        await Promise.all([loadIcon(app), loadCategory(app)])
      })

      // Apps outside the first screenful just get a quick guess from their
      // search-result text (no extra subprocess) so they still land in a
      // sensible category; real icon/category load in when actually opened.
      for (const app of rest) {
        app.category = guessCategoryFromName(app.name)
      }
    } catch (e) {
      console.error('Search failed:', e)
      searchResults.value = []
      searching.value = false
    }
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
  globalLoading.value = true
  globalLoadingMsg.value = `Installing ${app.name}...`
  const dlId = dlAdd(app.name)
  try {
    await invoke('install_package', { name: app.name })
    app.installed = true
    const newApp = { name: app.name, version: app.version || '', installed: true, loading: false, iconPath: null, iconLoaded: false }
    installedApps.value.push(newApp)
    loadIcon(newApp)
    dlDone(dlId, true)
  } catch (e) {
    dlDone(dlId, false)
    alert('Install failed: ' + e)
  }
  app.loading = false
  globalLoading.value = false
}

async function quickInstall(app: any) {
  app.loading = true
  globalLoading.value = true
  globalLoadingMsg.value = `Installing ${app.name}...`
  const dlId = dlAdd(app.name)
  try {
    await invoke('install_package', { name: app.name })
    app.installed = true
    const newApp = { name: app.name, version: '', installed: true, loading: false, iconPath: null, iconLoaded: false }
    installedApps.value.push(newApp)
    loadIcon(newApp)
    dlDone(dlId, true)
  } catch (e) {
    dlDone(dlId, false)
    alert('Install failed: ' + e)
  }
  app.loading = false
  globalLoading.value = false
}

async function removeApp(app: any) {
  app.loading = true
  globalLoading.value = true
  globalLoadingMsg.value = `Removing ${app.name}...`
  const dlId = dlAdd(app.name)
  try {
    await invoke('remove_package', { name: app.name })
    installedApps.value = installedApps.value.filter(a => a.name !== app.name)
    if (selectedApp.value?.name === app.name) selectedApp.value = null
    dlDone(dlId, true)
  } catch (e) {
    dlDone(dlId, false)
    alert('Remove failed: ' + e)
  }
  app.loading = false
  globalLoading.value = false
}
</script>

<style>
* { margin: 0; padding: 0; box-sizing: border-box; }

:root {
  --bg: #eef0f4;
  --surface: #ffffff;
  --surface-2: #f4f5f8;
  --border: rgba(17, 17, 17, 0.08);
  --text: #14141a;
  --text-dim: #6b6f7a;
  --accent: #6c63ff;
  --accent-soft: rgba(108, 99, 255, 0.12);
  --radius-lg: 16px;
  --radius-md: 12px;
  --radius-sm: 9px;
  --shadow-soft: 0 1px 2px rgba(20, 20, 26, 0.04), 0 8px 24px rgba(20, 20, 26, 0.06);
}

.layout.dark {
  --bg: #11111b;
  --surface: #1c1c28;
  --surface-2: #1c1c28;
  --border: rgba(205, 214, 244, 0.08);
  --text: #e3e5f0;
  --text-dim: #8a8da6;
  --accent: #8b81ff;
  --accent-soft: rgba(139, 129, 255, 0.16);
  --shadow-soft: 0 1px 2px rgba(0, 0, 0, 0.3), 0 12px 32px rgba(0, 0, 0, 0.35);
}

body, .layout {
  font-family: -apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", system-ui, sans-serif;
  -webkit-font-smoothing: antialiased;
}

.layout {
  display: flex; flex-direction: column; height: 100vh;
  background: var(--bg); color: var(--text);
  transition: background 0.25s ease, color 0.25s ease;
  letter-spacing: -0.1px;
}

/* TOP BAR */
.topbar {
  height: 56px;
  background: var(--surface);
  color: var(--text);
  display: flex;
  align-items: center;
  padding: 0 16px;
  gap: 10px;
  flex-shrink: 0;
  position: relative;
  z-index: 200;
  border-bottom: 1px solid var(--border);
}
.topbar-brand {
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: -0.1px;
  color: var(--text);
  margin-right: 4px;
  padding: 6px 14px;
  border-radius: var(--radius-sm);
  background: var(--surface-2);
  border: 1px solid var(--border);
  display: flex;
  align-items: center;
  gap: 6px;
}
.topbar-brand::before {
  content: '';
  width: 7px; height: 7px;
  border-radius: 50%;
  background: var(--accent);
  flex-shrink: 0;
}
.topbar-right { margin-left: auto; display: flex; align-items: center; gap: 6px; }
.theme-btn {
  background: var(--surface-2);
  border: 1px solid var(--border);
  color: var(--text);
  width: 34px; height: 34px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: transform 0.25s cubic-bezier(0.34, 1.56, 0.64, 1), border-color 0.2s ease;
}
.theme-btn:hover {
  border-color: var(--accent);
  transform: rotate(20deg);
}

/* Activity button */
.topbar-activity-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  background: var(--surface-2);
  color: var(--text-dim);
  border: 1px solid var(--border);
  padding: 6px 12px;
  border-radius: 999px;
  cursor: pointer;
  font-size: 12px;
  transition: border-color 0.2s ease, background 0.2s ease, color 0.2s ease;
}
.topbar-activity-btn:hover { border-color: var(--accent); color: var(--text); }
.topbar-activity-btn.has-active { background: var(--accent); border-color: var(--accent); color: white; }
.activity-icon { font-size: 12px; }
.activity-label { font-weight: 600; }
.activity-count {
  background: rgba(0,0,0,0.12);
  border-radius: 999px;
  padding: 1px 7px;
  font-size: 11px;
  font-weight: 600;
}
.topbar-activity-btn.has-active .activity-count { background: rgba(255,255,255,0.25); }
.activity-chevron { font-size: 9px; opacity: 0.6; }

/* Dropdown panel */
.activity-panel {
  position: absolute;
  top: 64px;
  left: 130px;
  width: 360px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-soft);
  overflow: hidden;
  z-index: 500;
}
.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border);
  font-size: 13px;
  font-weight: 600;
  color: var(--text);
}
.panel-clear {
  background: none;
  border: none;
  color: var(--accent);
  font-size: 12px;
  font-weight: 600;
  cursor: pointer;
  padding: 0;
}
.panel-clear:hover { opacity: 0.7; background: none; }
.panel-list {
  max-height: 280px;
  overflow-y: auto;
  padding: 6px;
}
.panel-item { padding: 9px 10px; border-radius: var(--radius-sm); }
.panel-item:hover { background: var(--surface-2); }
.panel-item-row { display: flex; align-items: center; gap: 10px; }
.panel-item-icon {
  width: 30px; height: 30px;
  border-radius: 50%;
  display: flex; align-items: center; justify-content: center;
  font-size: 13px;
  flex-shrink: 0;
}
.panel-item-icon.running { background: rgba(89, 194, 255, 0.15); color: #59c2ff; }
.panel-item-icon.done    { background: rgba(125, 212, 152, 0.15); color: #7dd498; }
.panel-item-icon.error   { background: rgba(240, 113, 120, 0.15); color: #f07178; }

.panel-item-info { flex: 1; min-width: 0; }
.panel-item-name { font-size: 13px; font-weight: 600; color: var(--text); margin-bottom: 3px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.panel-item-meta { font-size: 11px; color: var(--text-dim); margin-bottom: 5px; }
.meta-done { color: #7dd498; }
.meta-error { color: #f07178; }

.panel-progress-track { height: 3px; background: var(--border); border-radius: 3px; overflow: hidden; }
.panel-progress-fill { height: 100%; border-radius: 3px; transition: width 0.4s ease; }
.panel-progress-fill.running { background: #59c2ff; }
.panel-progress-fill.done    { background: #7dd498; }
.panel-progress-fill.error   { background: #f07178; }

.panel-item-pct { font-size: 12px; font-weight: 700; flex-shrink: 0; }
.panel-item-pct.running { color: #59c2ff; }
.panel-item-pct.done    { color: #7dd498; }
.panel-item-pct.error   { color: #f07178; }

/* panel transition */
.panel-enter-active, .panel-leave-active { transition: opacity 0.15s, transform 0.15s; }
.panel-enter-from, .panel-leave-to { opacity: 0; transform: translateY(-6px); }

/* BODY */
.body-row { display: flex; flex: 1; overflow: hidden; gap: 16px; padding: 16px 16px 16px 0; }

.sidebar {
  width: 196px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  color: var(--text);
  padding: 14px 10px;
  margin-left: 16px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  box-shadow: var(--shadow-soft);
}
.sidebar ul { list-style: none; }
.sidebar li {
  position: relative;
  padding: 9px 12px 9px 18px;
  cursor: pointer;
  border-radius: var(--radius-sm);
  margin-bottom: 2px;
  display: flex;
  align-items: center;
  gap: 9px;
  font-size: 13.5px;
  font-weight: 500;
  color: var(--text-dim);
  transition: background 0.15s ease, color 0.15s ease;
  overflow: hidden;
}
.sidebar li::before {
  content: '';
  position: absolute;
  left: 0; top: 50%;
  width: 3px;
  height: 0;
  border-radius: 0 4px 4px 0;
  background: var(--nav-accent, var(--accent));
  transform: translateY(-50%);
  transition: height 0.2s ease;
}
.sidebar li:hover { background: var(--surface-2); color: var(--text); }
.sidebar li.active {
  background: color-mix(in srgb, var(--nav-accent, var(--accent)) 12%, var(--surface));
  color: var(--text);
  font-weight: 600;
}
.sidebar li.active::before { height: 56%; }
.sidebar li:nth-child(1) { --nav-accent: #f9b14f; }
.sidebar li:nth-child(2) { --nav-accent: #59c2ff; }
.sidebar li:nth-child(3) { --nav-accent: #a78bfa; }
.sidebar-credit {
  margin-top: auto;
  text-align: center;
  font-size: 10.5px;
  font-weight: 600;
  letter-spacing: 0.2px;
  color: var(--text-dim);
  padding: 8px;
}
.badge {
  background: #f07178;
  color: white;
  border-radius: 999px;
  padding: 1px 7px;
  font-size: 10.5px;
  font-weight: 600;
  margin-left: auto;
}

.content {
  flex: 1; overflow-y: auto; position: relative;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-soft);
  padding: 28px 32px;
  margin-right: 16px;
}
.content h1 { margin-bottom: 6px; font-size: 22px; font-weight: 700; letter-spacing: -0.3px; }
.subtitle { color: var(--text-dim); margin-bottom: 24px; font-size: 13.5px; }
.section-title { margin-bottom: 16px; font-size: 18px; }

.category-section { margin-bottom: 30px; }
.category-section:last-child { margin-bottom: 0; }
.category-title {
  font-weight: 700;
  font-size: 13px;
  letter-spacing: 0.2px;
  margin-bottom: 14px;
  color: var(--text-dim);
  display: flex;
  align-items: center;
  gap: 8px;
}
.category-title::before {
  content: '';
  width: 10px; height: 2px;
  border-radius: 2px;
  background: var(--cat-accent, var(--accent));
}
.category-section:nth-of-type(1) .category-title { --cat-accent: #f9b14f; }
.category-section:nth-of-type(2) .category-title { --cat-accent: #59c2ff; }
.category-section:nth-of-type(3) .category-title { --cat-accent: #7dd498; }
.category-section:nth-of-type(4) .category-title { --cat-accent: #a78bfa; }
.category-section:nth-of-type(5) .category-title { --cat-accent: #f07178; }

.back-btn {
  background: none; color: var(--text-dim); border: none;
  font-size: 13.5px; font-weight: 600; cursor: pointer;
  margin-bottom: 20px; padding: 0;
  display: flex; align-items: center; gap: 4px;
  transition: color 0.15s ease;
}
.back-btn:hover { color: var(--accent); }

.details-card {
  display: flex; gap: 24px;
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  padding: 28px;
}
.details-icon-wrap { width: 72px; height: 72px; flex-shrink: 0; display: flex; align-items: center; justify-content: center; }
.details-img { width: 72px; height: 72px; object-fit: contain; }
.details-icon-letter { width: 72px; height: 72px; background: var(--accent); color: white; border-radius: var(--radius-md); display: flex; align-items: center; justify-content: center; font-size: 30px; font-weight: 600; }
.details-info { flex: 1; }
.details-info h1 { margin-bottom: 6px; }
.details-version { color: var(--text-dim); margin-bottom: 10px; font-size: 13px; font-weight: 500; }
.details-desc { margin-bottom: 22px; line-height: 1.6; color: var(--text-dim); font-size: 14px; }
.details-actions button { padding: 9px 22px; font-size: 13.5px; }

.search-row { display: flex; gap: 10px; margin-bottom: 24px; align-items: center; }
.search-box {
  flex: 1; padding: 10px 14px; border-radius: var(--radius-sm);
  border: 1px solid var(--border); font-size: 14px; outline: none;
  background: var(--surface-2); color: var(--text);
  transition: border-color 0.15s ease, box-shadow 0.15s ease;
}
.search-box:focus { border-color: var(--accent); box-shadow: 0 0 0 3px var(--accent-soft); }
.search-box::placeholder { color: var(--text-dim); }

.sort-wrapper { position: relative; }
.sort-wrapper select {
  appearance: none; -webkit-appearance: none;
  padding: 10px 30px 10px 14px; border-radius: var(--radius-sm);
  border: 1px solid var(--border); outline: none;
  background: var(--surface-2); color: var(--text);
  font-size: 13px; font-weight: 500; cursor: pointer;
}
.sort-wrapper::after { content: '▾'; position: absolute; right: 11px; top: 50%; transform: translateY(-50%); pointer-events: none; color: var(--text-dim); font-size: 11px; }

.update-all-btn { background: var(--accent); color: white; border: none; padding: 10px 22px; border-radius: var(--radius-sm); cursor: pointer; font-size: 13.5px; font-weight: 600; transition: opacity 0.15s ease; }
.update-all-btn:hover { opacity: 0.88; }
.update-all-btn:disabled { background: var(--border); color: var(--text-dim); cursor: not-allowed; }

.app-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 12px; }
.app-card {
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  padding: 18px 14px;
  text-align: center;
  cursor: pointer;
  transition: transform 0.18s cubic-bezier(0.2, 0.8, 0.2, 1), border-color 0.18s ease, box-shadow 0.18s ease;
}
.app-card:hover {
  transform: translateY(-3px);
  border-color: color-mix(in srgb, var(--accent) 40%, var(--border));
  box-shadow: var(--shadow-soft);
}
.app-card:hover .app-img, .app-card:hover .app-letter { transform: scale(1.06); }

.app-icon-wrap { width: 44px; height: 44px; margin: 0 auto 10px; display: flex; align-items: center; justify-content: center; }
.app-img { width: 44px; height: 44px; object-fit: contain; transition: transform 0.18s ease; }
.app-letter { width: 44px; height: 44px; background: var(--accent); color: white; border-radius: var(--radius-sm); display: flex; align-items: center; justify-content: center; font-size: 19px; font-weight: 600; transition: transform 0.18s ease; }

.app-card h3 { margin-bottom: 3px; font-size: 12.5px; font-weight: 600; word-break: break-all; }
.app-card p { font-size: 11px; color: var(--text-dim); margin-bottom: 14px; line-height: 1.4; min-height: 14px; }

button { background: var(--accent); color: white; border: none; padding: 6px 14px; border-radius: var(--radius-sm); cursor: pointer; font-size: 12px; font-weight: 600; transition: opacity 0.15s ease; }
button:hover { opacity: 0.88; }
button:disabled { background: var(--border); color: var(--text-dim); cursor: not-allowed; opacity: 1; }
.remove-btn { background: #f07178; }
.empty { color: var(--text-dim); margin-top: 20px; font-size: 13.5px; }

/* Loading Overlay */
.overlay {
  position: fixed; inset: 0;
  background: rgba(10, 10, 14, 0.45);
  display: flex; align-items: center; justify-content: center;
  z-index: 9999;
  backdrop-filter: blur(6px);
}
.spinner-box {
  background: var(--surface); color: var(--text);
  border: 1px solid var(--border);
  padding: 32px 48px; border-radius: var(--radius-lg);
  text-align: center; box-shadow: var(--shadow-soft);
  min-width: 260px;
}
.spinner {
  width: 40px; height: 40px;
  border: 3px solid var(--border); border-top-color: var(--accent);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
  margin: 0 auto 16px;
}
.overlay-title { font-size: 14px; font-weight: 600; margin-bottom: 6px; }
.overlay-sub { font-size: 12px; color: var(--text-dim); line-height: 1.5; }
@keyframes spin { to { transform: rotate(360deg); } }
</style>
