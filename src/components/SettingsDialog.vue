<template>
  <Dialog
    v-model="visible"
    :title="t('settings.title')"
    :width="780"
    content-class="settings-dialog-content"
    body-class="settings-dialog-body"
  >
    <div class="settings-dialog-layout">
      <!-- 左侧分组导航 -->
      <aside class="settings-dialog-sidebar">
        <div class="relative">
          <svg
            class="pointer-events-none absolute left-2.5 top-1/2 h-4 w-4 -translate-y-1/2 text-content-tertiary"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
            aria-hidden="true"
          >
            <path
              stroke-linecap="round"
              stroke-linejoin="round"
              stroke-width="2"
              d="M21 21l-4.35-4.35m0 0A7.5 7.5 0 1 0 6 6a7.5 7.5 0 0 0 10.65 10.65z"
            />
          </svg>
          <input
            v-model="searchQuery"
            type="search"
            :placeholder="t('settings.searchPlaceholder')"
            :aria-label="t('settings.searchPlaceholder')"
            class="w-full rounded-lg border border-edge bg-surface py-2 pl-8 pr-3 text-sm text-content placeholder:text-content-tertiary focus:outline-none focus:ring-2 focus:ring-indigo-500"
          />
        </div>

        <nav class="mt-3 space-y-1" :aria-label="t('settings.title')">
          <button
            v-for="group in visibleGroups"
            :key="group.id"
            type="button"
            class="flex w-full items-center justify-between rounded-lg px-3 py-2 text-left text-sm transition-colors"
            :class="
              activeGroup === group.id
                ? 'is-active font-medium'
                : 'text-content-secondary hover:bg-surface-dim hover:text-content'
            "
            :aria-current="activeGroup === group.id ? 'true' : undefined"
            @click="selectGroup(group.id)"
          >
            <span>{{ t(group.titleKey) }}</span>
          </button>
        </nav>

        <p v-if="visibleGroups.length === 0" class="mt-4 px-2 text-xs text-content-tertiary">
          {{ t('settings.noResults') }}
        </p>
      </aside>

      <!-- 右侧设置内容 -->
      <div ref="contentRef" class="settings-dialog-content-area">
        <div
          v-if="visibleGroups.length === 0"
          class="flex h-full items-center justify-center text-sm text-content-tertiary"
        >
          {{ t('settings.noResults') }}
        </div>

        <div v-else class="space-y-6">
          <div
            v-for="group in visibleGroups"
            :key="group.id"
            :ref="(el) => setSectionRef(group.id, el)"
            class="scroll-mt-2 space-y-3"
          >
            <h2 class="text-xs font-semibold tracking-wide text-content-tertiary">
              {{ t(group.titleKey) }}
            </h2>

            <!-- 通用：外观 -->
            <template v-if="group.id === 'general'">
              <SettingsSection :title="t('settings.appearance')">
                <SettingsAppearance
                  ref="appearanceRef"
                  v-model:theme="currentTheme"
                  v-model:layout-mode="currentLayoutMode"
                  v-model:editor-font-size="editorFontSize"
                  @save="saveSettings"
                />
              </SettingsSection>

              <SettingsSection>
                <SettingsShortcuts />
              </SettingsSection>
            </template>

            <!-- 数据与备份 -->
            <template v-else-if="group.id === 'data'">
              <SettingsSection
                :title="t('profile.currentProfile')"
                :description="t('profile.manageProfiles')"
              >
                <div class="flex items-center justify-between gap-3">
                  <span class="text-sm text-content-secondary">{{
                    t('profile.manageProfiles')
                  }}</span>
                  <button
                    type="button"
                    @click="switchProfile"
                    class="shrink-0 rounded-lg bg-indigo-600 px-3 py-1.5 text-sm text-white transition-colors hover:bg-indigo-700"
                  >
                    {{ t('profile.switchProfile') }}
                  </button>
                </div>
              </SettingsSection>

              <SettingsSection :title="t('settings.autoBackup')">
                <SettingsBackup
                  ref="backupRef"
                  v-model:enabled="autoBackupEnabled"
                  v-model:interval="autoBackupInterval"
                  v-model:retention="autoBackupRetention"
                  @save="saveSettings"
                  @backup-settings-changed="emit('backupSettingsChanged')"
                />
              </SettingsSection>

              <SettingsSection :title="t('settings.cloudBackup')">
                <SettingsCloudBackup
                  ref="cloudBackupRef"
                  v-model:enabled="cloudBackupEnabled"
                  v-model:retention="cloudBackupRetention"
                  @save="saveSettings"
                  @config-changed="emit('backupSettingsChanged')"
                />
              </SettingsSection>
            </template>

            <!-- 隐私与护眼 -->
            <template v-else-if="group.id === 'privacy'">
              <SettingsSection :title="t('settings.security')">
                <SettingsSecurity
                  ref="securityRef"
                  v-model:lock-mode="currentLockMode"
                  v-model:lock-timeout="lockTimeoutValue"
                  v-model:lock-on-minimize="lockOnMinimizeEnabled"
                  @save="saveSettings"
                />
              </SettingsSection>

              <SettingsSection :title="t('settings.screenSaver')">
                <SettingsScreenSaver
                  v-model:enabled="screenSaverEnabled"
                  v-model:idle-timeout="screenSaverIdleTimeout"
                  v-model:duration="screenSaverDuration"
                  v-model:bg-color="screenSaverBgColor"
                  v-model:bg-image="screenSaverBgImage"
                  v-model:text="screenSaverText"
                  v-model:text-color="screenSaverTextColor"
                  v-model:font-size="screenSaverFontSize"
                  @save="saveSettings"
                />
              </SettingsSection>
            </template>

            <!-- MCP -->
            <template v-else-if="group.id === 'mcp'">
              <SettingsSection :title="t('settings.mcp')">
                <SettingsMcp
                  v-model:enabled="mcpEnabled"
                  v-model:tool-enabled="mcpToolEnabled"
                  @save="saveSettings"
                />
              </SettingsSection>
            </template>

            <!-- 系统维护 -->
            <template v-else>
              <SettingsSection :title="t('log.title')">
                <div class="flex items-center justify-between gap-3">
                  <label class="text-sm text-content-secondary">{{
                    t('log.frontendLogLevel')
                  }}</label>
                  <AppSelect
                    v-model="frontendLogLevel"
                    :options="frontendLogLevelOptions"
                    size="sm"
                    @change="saveSettings"
                  />
                </div>
                <div class="flex items-center justify-between gap-3">
                  <div>
                    <span class="text-sm text-content">{{ t('log.title') }}</span>
                    <p class="mt-0.5 text-xs text-content-tertiary">{{ t('log.description') }}</p>
                  </div>
                  <button
                    type="button"
                    @click="logDialogVisible = true"
                    class="shrink-0 rounded-lg px-3 py-1.5 text-sm text-indigo-600 transition-colors hover:bg-indigo-50"
                  >
                    {{ t('log.openLogManager') }}
                  </button>
                </div>
              </SettingsSection>

              <SettingsSection :title="t('settings.maintenance')">
                <div class="flex items-center justify-between gap-3">
                  <div>
                    <span class="text-sm text-content">{{ t('sync.title') }}</span>
                    <p class="mt-0.5 text-xs text-content-tertiary">
                      {{ t('settings.syncDesc') }}
                    </p>
                  </div>
                  <button
                    type="button"
                    @click="syncDialogVisible = true"
                    class="shrink-0 rounded-lg bg-indigo-600 px-3 py-1.5 text-sm text-white transition-colors hover:bg-indigo-700"
                  >
                    {{ t('sync.startSync') }}
                  </button>
                </div>
                <div class="flex items-center justify-between gap-3">
                  <div>
                    <span class="text-sm text-content">{{ t('sync.history') }}</span>
                    <p class="mt-0.5 text-xs text-content-tertiary">
                      {{ t('settings.syncHistoryDesc') }}
                    </p>
                  </div>
                  <button
                    type="button"
                    @click="syncHistoryDialogVisible = true"
                    class="shrink-0 rounded-lg px-3 py-1.5 text-sm text-indigo-600 transition-colors hover:bg-indigo-50"
                  >
                    {{ t('sync.viewDetails') }}
                  </button>
                </div>
              </SettingsSection>
            </template>
          </div>
        </div>
      </div>
    </div>

    <template #footer>
      <div class="flex items-center justify-between gap-3">
        <div class="flex items-center gap-3">
          <button
            type="button"
            class="settings-help-link text-sm transition-opacity hover:opacity-80"
            :title="t('help.description')"
            @click="openHelpManual"
          >
            {{ t('help.title') }}
          </button>
          <span v-if="savedVisible" class="text-xs text-content-tertiary">
            {{ t('settings.saved') }}
          </span>
        </div>
        <Button type="secondary" @click="visible = false">{{ t('common.close') }}</Button>
      </div>
    </template>
  </Dialog>

  <!-- 跨 Profile 同步对话框 -->
  <SyncDialog v-model="syncDialogVisible" />

  <!-- 同步记录管理对话框 -->
  <SyncHistoryDialog v-model="syncHistoryDialogVisible" />

  <!-- 日志管理对话框 -->
  <LogDialog v-model="logDialogVisible" />
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import { Dialog, Button, AppSelect } from './ui'
import type { AppSelectOption } from './ui'
import SyncDialog from './SyncDialog.vue'
import SyncHistoryDialog from './SyncHistoryDialog.vue'
import LogDialog from './LogDialog.vue'
import SettingsSection from './settings/SettingsSection.vue'
import SettingsAppearance from './settings/SettingsAppearance.vue'
import SettingsShortcuts from './settings/SettingsShortcuts.vue'
import SettingsBackup from './settings/SettingsBackup.vue'
import SettingsCloudBackup from './settings/SettingsCloudBackup.vue'
import SettingsSecurity from './settings/SettingsSecurity.vue'
import SettingsScreenSaver from './settings/SettingsScreenSaver.vue'
import SettingsMcp from './settings/SettingsMcp.vue'
import { settingsApi } from '../api/note'
import { initLogger, setLogLevel } from '../utils/logger'
import { setLocale, type LocaleType } from '../i18n'
import { useAppStore } from '../stores/app'
import { usePlatform, type LayoutMode } from '../composables/usePlatform'
import { showNotification } from './ui/notification'

type GroupId = 'general' | 'data' | 'privacy' | 'mcp' | 'maintenance'

interface SettingsGroupMeta {
  id: GroupId
  titleKey: string
}

const { t, locale } = useI18n()
const appStore = useAppStore()
const { setLayoutOverride } = usePlatform()

const emit = defineEmits<{
  (e: 'switchProfile'): void
  (e: 'backupSettingsChanged'): void
}>()

const visible = defineModel<boolean>({ default: false })

// 子组件 refs
const appearanceRef = ref<InstanceType<typeof SettingsAppearance>>()
const backupRef = ref<InstanceType<typeof SettingsBackup>>()
const cloudBackupRef = ref<InstanceType<typeof SettingsCloudBackup>>()
const securityRef = ref<InstanceType<typeof SettingsSecurity>>()

// ============================================================================
// 分组导航与搜索
// ============================================================================

const contentRef = ref<HTMLElement | null>(null)
const searchQuery = ref('')
const activeGroup = ref<GroupId | null>('general')
const sectionRefs = ref<Record<GroupId, HTMLElement | null>>({
  general: null,
  data: null,
  privacy: null,
  mcp: null,
  maintenance: null,
})

const groups = computed<SettingsGroupMeta[]>(() => [
  { id: 'general', titleKey: 'settings.general' },
  { id: 'data', titleKey: 'settings.groupData' },
  { id: 'privacy', titleKey: 'settings.groupPrivacy' },
  { id: 'mcp', titleKey: 'settings.mcp' },
  { id: 'maintenance', titleKey: 'settings.maintenance' },
])

const groupKeywords = computed<Record<GroupId, string>>(() => ({
  general: [
    t('settings.general'),
    t('settings.appearance'),
    t('settings.theme'),
    t('settings.language'),
    t('settings.layoutMode'),
    t('settings.editorFontSize'),
    t('settings.shortcutsTitle'),
    'theme language layout font shortcut 主题 语言 布局 字号 外观 快捷键',
  ].join(' '),
  data: [
    t('settings.groupData'),
    t('profile.currentProfile'),
    t('profile.manageProfiles'),
    t('settings.autoBackup'),
    t('settings.cloudBackup'),
    'profile backup cloud 配置 备份 云备份',
  ].join(' '),
  privacy: [
    t('settings.groupPrivacy'),
    t('settings.security'),
    t('settings.screenSaver'),
    t('settings.lockMode'),
    t('settings.screenSaverEnabled'),
    'privacy lock password screensaver eye care 隐私 锁屏 密码 屏保 护眼',
  ].join(' '),
  mcp: [t('settings.mcp'), t('settings.mcpEnabled'), 'mcp ai tool permission 工具 权限'].join(' '),
  maintenance: [
    t('settings.maintenance'),
    t('log.title'),
    t('log.frontendLogLevel'),
    t('sync.title'),
    t('sync.history'),
    'log sync 日志 同步',
  ].join(' '),
}))

const visibleGroups = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  if (!query) return groups.value
  return groups.value.filter((group) => groupKeywords.value[group.id].toLowerCase().includes(query))
})

// 搜索过滤后仅修正左侧选中项，不触发右侧滚动
watch(visibleGroups, (visible) => {
  if (!visible.some((group) => group.id === activeGroup.value)) {
    activeGroup.value = visible[0]?.id ?? null
  }
})

const setSectionRef = (id: GroupId, el: unknown) => {
  sectionRefs.value[id] = el as HTMLElement | null
}

// 只滚动右侧内容容器，避免 scrollIntoView 连带滚动外层与左侧栏
const selectGroup = (id: GroupId) => {
  activeGroup.value = id
  const container = contentRef.value
  const section = sectionRefs.value[id]
  if (!container || !section) return
  const containerRect = container.getBoundingClientRect()
  const sectionRect = section.getBoundingClientRect()
  const top = Math.max(0, container.scrollTop + (sectionRect.top - containerRect.top) - 8)
  container.scrollTo({ top, behavior: 'smooth' })
}

// ============================================================================
// 全局设置状态（由子组件通过 v-model 双向绑定）
// ============================================================================

const currentTheme = ref('light')
const currentLayoutMode = ref<LayoutMode | 'auto'>('auto')
const editorFontSize = ref('14')

// 自动备份
const autoBackupEnabled = ref(false)
const autoBackupInterval = ref('24')
const autoBackupRetention = ref('10')

// 云备份
const cloudBackupEnabled = ref(false)
const cloudBackupRetention = ref('10')

// 安全
const currentLockMode = ref<'none' | 'password' | 'biometric'>('none')
const lockTimeoutValue = ref('0')
const lockOnMinimizeEnabled = ref(false)

// 屏保
const screenSaverEnabled = ref(true)
const screenSaverIdleTimeout = ref('60')
const screenSaverDuration = ref('5')
const screenSaverBgColor = ref('#1a1a2e')
const screenSaverBgImage = ref('')
const screenSaverText = ref(t('screenSaver.defaultText'))
const screenSaverTextColor = ref('#e0e0e0')
const screenSaverFontSize = ref('48')

// MCP
/** 全部内置 MCP 工具（需与后端 DEFAULT_TOOLS 保持一致） */
const ALL_MCP_TOOLS = [
  'search_notes',
  'get_note',
  'create_note',
  'update_note',
  'delete_note',
  'list_notebooks',
  'create_notebook',
  'list_tags',
  'create_tag',
  'note_stats',
  'search_todos',
  'get_todo',
  'create_todo',
  'update_todo',
  'complete_todo',
  'delete_todo',
  'list_todo_lists',
  'create_todo_list',
  'todo_stats',
]
const mcpEnabled = ref(false)
const mcpToolEnabled = ref<Record<string, boolean>>({
  search_notes: true,
  get_note: true,
  create_note: true,
  update_note: true,
  delete_note: true,
  list_notebooks: true,
  create_notebook: true,
  list_tags: true,
  create_tag: true,
  note_stats: true,
  search_todos: true,
  get_todo: true,
  create_todo: true,
  update_todo: true,
  complete_todo: true,
  delete_todo: true,
  list_todo_lists: true,
  create_todo_list: true,
  todo_stats: true,
})

// 日志
const frontendLogLevel = ref('info')
const frontendLogLevelOptions = computed<AppSelectOption[]>(() => [
  { value: 'debug', label: 'DEBUG' },
  { value: 'info', label: 'INFO' },
  { value: 'warn', label: 'WARN' },
  { value: 'error', label: 'ERROR' },
  { value: 'none', label: t('settings.lockModeNone') },
])

// 子对话框
const syncDialogVisible = ref(false)
const syncHistoryDialogVisible = ref(false)
const logDialogVisible = ref(false)

// 轻量保存反馈
const savedVisible = ref(false)
let savedTimer: ReturnType<typeof setTimeout> | undefined

// ============================================================================
// 统一保存（所有子组件 @save 事件的处理器）
// ============================================================================

const saveSettings = async () => {
  try {
    const enabledTools = Object.entries(mcpToolEnabled.value)
      .filter(([, v]) => v)
      .map(([k]) => k)
      .join(',')

    await settingsApi.save({
      theme: currentTheme.value,
      locale: locale.value,
      layoutMode: currentLayoutMode.value,
      editorFontSize: editorFontSize.value,
      autoBackupEnabled: autoBackupEnabled.value ? '1' : '0',
      autoBackupInterval: autoBackupInterval.value,
      autoBackupRetention: autoBackupRetention.value,
      cloudBackupEnabled: cloudBackupEnabled.value ? '1' : '0',
      cloudBackupRetention: cloudBackupRetention.value,
      lockMode: currentLockMode.value,
      lockTimeout: lockTimeoutValue.value,
      lockOnMinimize: lockOnMinimizeEnabled.value ? '1' : '0',
      screenSaverEnabled: screenSaverEnabled.value ? '1' : '0',
      screenSaverIdleTimeout: screenSaverIdleTimeout.value,
      screenSaverDuration: screenSaverDuration.value,
      screenSaverBgColor: screenSaverBgColor.value,
      screenSaverBgImage: screenSaverBgImage.value,
      screenSaverText: screenSaverText.value,
      screenSaverTextColor: screenSaverTextColor.value,
      screenSaverFontSize: screenSaverFontSize.value,
      mcpEnabled: mcpEnabled.value ? '1' : '0',
      mcpEnabledTools: enabledTools,
      // 记录本次保存时已知的工具全集，供升级后自动启用新增工具
      mcpKnownTools: ALL_MCP_TOOLS.join(','),
      frontendLogLevel: frontendLogLevel.value,
    })
    setLogLevel(frontendLogLevel.value)
    savedVisible.value = true
    if (savedTimer) clearTimeout(savedTimer)
    savedTimer = setTimeout(() => {
      savedVisible.value = false
    }, 2500)
  } catch {
    showNotification({ type: 'error', message: t('settings.saveFailed') })
  }
}

// ============================================================================
// 操作处理
// ============================================================================

const switchProfile = () => {
  visible.value = false
  emit('switchProfile')
}

const openHelpManual = async () => {
  visible.value = false
  const { openHelpInNewWindow } = await import('../utils/multiWindow')
  await openHelpInNewWindow()
}

// ============================================================================
// 初始化加载
// ============================================================================

const loadSettings = async () => {
  try {
    const settings = await settingsApi.getAll()
    if (settings.theme) {
      currentTheme.value = settings.theme
      appearanceRef.value?.applyTheme(settings.theme)
    }
    if (settings.locale) {
      setLocale(settings.locale as LocaleType)
      appStore.updateDefaultItems()
    }
    if (settings.layoutMode) {
      const mode = settings.layoutMode as LayoutMode | 'auto'
      currentLayoutMode.value = mode
      setLayoutOverride(mode)
    }
    if (settings.editorFontSize) {
      editorFontSize.value = settings.editorFontSize
      document.documentElement.style.setProperty(
        '--editor-font-size',
        `${settings.editorFontSize}px`,
      )
    }

    autoBackupEnabled.value = settings.autoBackupEnabled === '1'
    if (settings.autoBackupInterval) autoBackupInterval.value = settings.autoBackupInterval
    if (settings.autoBackupRetention) autoBackupRetention.value = settings.autoBackupRetention

    cloudBackupEnabled.value = settings.cloudBackupEnabled === '1'
    if (settings.cloudBackupRetention) cloudBackupRetention.value = settings.cloudBackupRetention
    cloudBackupRef.value?.loadSavedConfig(settings)
    if (cloudBackupEnabled.value) {
      cloudBackupRef.value?.loadLastCloudBackup()
    }

    currentLockMode.value = (settings.lockMode as 'none' | 'password' | 'biometric') || 'none'
    lockTimeoutValue.value = settings.lockTimeout || '0'
    lockOnMinimizeEnabled.value = settings.lockOnMinimize === '1'
    securityRef.value?.initHasPassword(!!settings.lockPasswordHash)

    screenSaverEnabled.value = settings.screenSaverEnabled !== '0'
    screenSaverIdleTimeout.value = settings.screenSaverIdleTimeout || '60'
    screenSaverDuration.value = settings.screenSaverDuration || '5'
    screenSaverBgColor.value = settings.screenSaverBgColor || '#1a1a2e'
    screenSaverBgImage.value = settings.screenSaverBgImage || ''
    screenSaverText.value = settings.screenSaverText ?? t('screenSaver.defaultText')
    screenSaverTextColor.value = settings.screenSaverTextColor || '#e0e0e0'
    screenSaverFontSize.value = settings.screenSaverFontSize || '48'

    if (settings.frontendLogLevel) {
      frontendLogLevel.value = settings.frontendLogLevel
      setLogLevel(settings.frontendLogLevel)
    }
    initLogger(frontendLogLevel.value)

    mcpEnabled.value = settings.mcpEnabled === '1'
    if (settings.mcpEnabledTools !== undefined) {
      const enabledSet = new Set(settings.mcpEnabledTools.split(',').filter(Boolean))
      for (const key of Object.keys(mcpToolEnabled.value)) {
        mcpToolEnabled.value[key] = enabledSet.has(key)
      }
    }

    backupRef.value?.loadLastBackup()
  } catch {
    // 使用默认设置
  }
}

onMounted(loadSettings)
onBeforeUnmount(() => {
  if (savedTimer) clearTimeout(savedTimer)
})
</script>

<style scoped>
:deep(.dialog-content.settings-dialog-content) {
  max-width: min(94vw, 780px);
}

:deep(.dialog-body.settings-dialog-body) {
  padding: 0;
  max-height: 70vh;
  overflow: hidden;
}

.settings-dialog-layout {
  display: flex;
  min-height: min(66vh, 560px);
  max-height: 70vh;
}

.settings-dialog-sidebar {
  width: 180px;
  flex-shrink: 0;
  border-right: 1px solid var(--color-border);
  background: var(--color-bg-secondary);
  padding: 1rem 0.75rem;
  overflow-y: auto;
}

.settings-dialog-sidebar nav button.is-active {
  position: relative;
  background: var(--color-bg-primary);
  color: var(--color-primary);
  box-shadow: var(--shadow-xs);
}

.settings-dialog-sidebar nav button.is-active::before {
  content: '';
  position: absolute;
  left: 0;
  top: 50%;
  width: 3px;
  height: 18px;
  border-radius: 0 3px 3px 0;
  background: var(--color-primary);
  transform: translateY(-50%);
}

.settings-help-link {
  color: var(--color-primary);
}

.settings-dialog-content-area {
  flex: 1;
  min-width: 0;
  overflow-y: auto;
  padding: 1.25rem 1.5rem;
}

@media (max-width: 639px) {
  :deep(.dialog-body.settings-dialog-body) {
    max-height: 76vh;
  }

  .settings-dialog-layout {
    flex-direction: column;
    min-height: 0;
    max-height: 76vh;
  }

  .settings-dialog-sidebar {
    width: 100%;
    border-right: none;
    border-bottom: 1px solid var(--color-border);
    padding: 0.75rem;
  }

  .settings-dialog-sidebar nav {
    display: flex;
    gap: 0.25rem;
    overflow-x: auto;
  }

  .settings-dialog-sidebar nav button {
    width: auto;
    flex-shrink: 0;
  }

  .settings-dialog-content-area {
    padding: 1rem;
  }
}
</style>
