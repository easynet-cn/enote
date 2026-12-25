<template>
  <!-- 屏保独立窗口模式 -->
  <!-- 辅助显示器：仅显示纯色背景，无 UI 元素 -->
  <div v-if="isScreenSaverWindow && isSecondaryMonitor" class="screensaver-secondary-bg" />

  <!-- 主显示器屏保窗口：完整屏保 UI -->
  <ScreenSaver v-else-if="isScreenSaverWindow" />

  <!-- 正常应用模式 -->
  <template v-else>
    <!-- 加载中 -->
    <Transition name="fade">
      <div v-if="appMode === 'loading'" class="loading-screen">
        <NotebookPen class="loading-icon" :stroke-width="1.5" />
        <div class="loading-spinner" />
        <span class="loading-text">{{ t('common.loading') }}</span>
      </div>
    </Transition>

    <!-- 设置向导模式 -->
    <SetupWizard
      v-if="appMode === 'setup'"
      :show-back="hasExistingProfiles"
      :edit-profile="editProfileData"
      @complete="onSetupComplete"
      @back="onSetupBack"
    />

    <!-- Profile 选择模式 -->
    <ProfileSelector
      v-else-if="appMode === 'select'"
      :show-close="canCloseSelector"
      @create="onCreateProfile"
      @edit="onEditProfile"
      @connected="onSetupComplete"
      @close="returnToMain"
    />

    <!-- 主应用 -->
    <div v-else class="flex app-shell bg-surface-alt relative overflow-hidden">
      <!-- 侧边栏遮罩（手机/平板覆盖层模式） -->
      <Transition name="sidebar-overlay">
        <div v-if="sidebarOverlayVisible" class="sidebar-overlay" @click="closeSidebar" />
      </Transition>

      <!-- 侧边栏组件 -->
      <div :class="sidebarContainerClass">
        <AppSidebar
          :mobile="isMobileLayout"
          :overlay="!isDesktopLayout"
          :notebooks="notebooks"
          :tags="tags"
          :active-notebook="activeNotebook"
          :active-tag="activeTag"
          :active-note="activeNote"
          :collapsed="isDesktopLayout ? sidebarCollapsed : false"
          @set-active-notebook="handleSelectNotebook"
          @set-active-tag="handleSelectTag"
          @create-new-note="handleCreateNote"
          @save-notebook="saveNotebook"
          @delete-notebook="deleteNotebook"
          @save-tag="saveTag"
          @delete-tag="deleteTag"
          @toggle-collapse="sidebarCollapsed = !sidebarCollapsed"
          @open-import="importDialogVisible = true"
          @open-backup="backupDialogVisible = true"
          @open-settings="settingsDialogVisible = true"
          @open-trash="trashDialogVisible = true"
          @open-todos="openTodos"
          @todo-view="handleTodoView"
          @todo-trash="handleTodoTrash"
          @todo-list="handleTodoList"
          @todo-tag="handleTodoTag"
          @reorder-notebooks="handleReorderNotebooks"
          @reorder-tags="handleReorderTags"
          @open-templates="templateDialogVisible = true"
          @close-overlay="closeSidebar"
        />
      </div>

      <!-- 笔记列表组件（待办视图时切换为待办列表） -->
      <div :class="noteListContainerClass">
        <TodoPanel v-if="mainView === 'todos'" @close="backToNotes" />
        <NoteList
          v-else
          :notebooks="notebooks"
          :notes="notes"
          :active-notebook="activeNotebook"
          :active-note="activeNote"
          :collapsed="isDesktopLayout ? noteListCollapsed : false"
          :mobile="isMobileLayout"
          :layout="layout"
          v-model:current-page="notePageIndex"
          v-model:page-size="notePageSize"
          v-model:total="noteTotal"
          v-model:query="query"
          v-model:width="noteListWidth"
          @set-active-note="handleSelectNote"
          @update-search-query="handleUpdateSearchQuery"
          @size-change="handleNoteSizeChange"
          @current-change="handleNoteCurrentChange"
          @toggle-collapse="handleNoteListToggle"
          @toggle-pin="handleTogglePin"
          @toggle-star="handleToggleStar"
          @open-sidebar="openSidebar"
        />
      </div>

      <!-- 编辑器组件（待办视图时切换为待办详情） -->
      <div :class="editorContainerClass">
        <ErrorBoundary>
          <TodoDetail v-if="mainView === 'todos'" />
          <NoteEditor
            v-else
            v-model:history-data="histories"
            v-model:current-page="historyPageIndex"
            v-model:page-size="historyPageSize"
            v-model:total="historyTotal"
            :notebooks="notebooks"
            :tags="tags"
            :active-note="activeNoteData"
            :edit-mode="editMode"
            :history-loading="historyLoading"
            :mobile="isMobileLayout"
            :layout="layout"
            @save-note="saveNote"
            @cancel-edit="cancelEdit"
            @delete-note="deleteNote"
            @toggle-edit-mode="editMode = !editMode"
            @finish-edit="editMode = false"
            @update-note-title="updateNoteTitle"
            @update-note-content="updateNoteContent"
            @update-note-content-type="updateNoteContentType"
            @update-note-setting="
              (notebookId, tagIds, mcpAccess) =>
                updateNoteSetting(notebookId, tagIds, tags, mcpAccess)
            "
            @open="openHistoryDialog"
            @size-change="handleNoteHistorySizeChange"
            @current-change="handleNoteHistoryCurrentChange"
            @save-as-template="handleSaveAsTemplate"
            @back="handleEditorBack"
          />
        </ErrorBoundary>
      </div>

      <!-- 导入对话框 -->
      <ImportDialog
        v-model="importDialogVisible"
        :notebooks="notebooks"
        :tags="tags"
        @imported="refreshAllData"
      />

      <!-- 数据备份对话框 -->
      <BackupDialog v-model="backupDialogVisible" @imported="refreshAllData" />

      <!-- 设置对话框 -->
      <SettingsDialog
        v-model="settingsDialogVisible"
        @switch-profile="switchToProfileSelector"
        @backup-settings-changed="restartAutoBackup"
      />

      <!-- 回收站对话框 -->
      <TrashDialog v-model="trashDialogVisible" @restored="refreshAllData" />

      <!-- 模板对话框 -->
      <TemplateDialog v-model="templateDialogVisible" @use-template="handleUseTemplate" />

      <!-- 日志管理对话框 -->
      <LogDialog v-model="logDialogVisible" />

      <!-- 快捷命令面板 -->
      <CommandPalette v-model="commandPaletteVisible" :commands="paletteCommands" />

      <!-- 屏保 -->
      <ScreenSaver />

      <!-- 锁屏 -->
      <LockScreen :visible="isLocked" @unlocked="unlock" />

      <!-- 未保存更改拦截 -->
      <UnsavedChangesDialog
        v-model="unsavedDialogVisible"
        @save="resolveUnsaved('save')"
        @discard="resolveUnsaved('discard')"
        @cancel="resolveUnsaved('cancel')"
      />

      <!-- 自动更新检查 -->
      <UpdateChecker ref="updateCheckerRef" />
    </div>
  </template>
</template>

<script setup lang="ts">
import { ref, computed, watch, onMounted, onUnmounted, markRaw, defineAsyncComponent } from 'vue'
import { useI18n } from 'vue-i18n'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { listen } from '@tauri-apps/api/event'
import { ask } from '@tauri-apps/plugin-dialog'
import {
  noteApi,
  settingsApi,
  backupApi,
  cloudBackupApi,
  templateApi,
  profileApi,
} from './api/note'
import { noteToShowNote } from './utils/converters'
import { useNotes } from './composables/useNotes'
import { useKeyboardShortcuts } from './composables/useKeyboardShortcuts'
import { useShortcutSettings } from './composables/useShortcutSettings'
import { useLockScreen } from './composables/useLockScreen'
import { useScreenSaver } from './composables/useScreenSaver'
import { useAppStore } from './stores/app'
import { useTodoStore } from './stores/todos'
import AppSidebar from './components/AppSidebar.vue'
import NoteList from './components/NoteList.vue'
import NoteEditor from './components/NoteEditor.vue'
import ErrorBoundary from './components/ui/ErrorBoundary.vue'
import UnsavedChangesDialog from './components/UnsavedChangesDialog.vue'
import { openHelpInNewWindow } from './utils/multiWindow'
// 启动模式组件懒加载 —— 仅在特定启动模式下才需要
const SetupWizard = defineAsyncComponent(() => import('./components/SetupWizard.vue'))
const ProfileSelector = defineAsyncComponent(() => import('./components/ProfileSelector.vue'))
import { showNotification } from './components/ui/notification'
import { showError, parseError } from './utils/errorHandler'
import { exportAsPdf } from './utils/export'
import { usePlatform } from './composables/usePlatform'
import type { PaletteCommand } from './components/CommandPalette.vue'
import type { ProfileConfig, TodoView } from './types'
import {
  Plus,
  Save,
  Pencil,
  Trash2,
  Moon,
  Sun,
  PanelLeft,
  Settings,
  Database,
  LayoutTemplate,
  FileDown,
  Lock,
  Monitor,
  NotebookPen,
  HelpCircle,
  ScrollText,
  RefreshCw,
  Printer as PrinterIcon,
} from '@lucide/vue'

// 对话框组件懒加载 —— 仅在用户打开时才加载，减少首屏 JS 体积
const ImportDialog = defineAsyncComponent(() => import('./components/ImportDialog.vue'))
const BackupDialog = defineAsyncComponent(() => import('./components/BackupDialog.vue'))
const SettingsDialog = defineAsyncComponent(() => import('./components/SettingsDialog.vue'))
const TrashDialog = defineAsyncComponent(() => import('./components/TrashDialog.vue'))
const CommandPalette = defineAsyncComponent(() => import('./components/CommandPalette.vue'))
const TemplateDialog = defineAsyncComponent(() => import('./components/TemplateDialog.vue'))
const LogDialog = defineAsyncComponent(() => import('./components/LogDialog.vue'))
const LockScreen = defineAsyncComponent(() => import('./components/LockScreen.vue'))
const ScreenSaver = defineAsyncComponent(() => import('./components/ScreenSaver.vue'))
const UpdateChecker = defineAsyncComponent(() => import('./components/UpdateChecker.vue'))
const TodoPanel = defineAsyncComponent(() => import('./components/TodoPanel.vue'))
const TodoDetail = defineAsyncComponent(() => import('./components/TodoDetail.vue'))

const { t, te } = useI18n()
const appStore = useAppStore()
const {
  isMobileLayout,
  isTabletLayout,
  isDesktopLayout,
  layout,
  isTauriMobile,
  layoutOverride,
  setLayoutOverride,
} = usePlatform()

// 移动端导航状态
const mobileView = ref<'sidebar' | 'list' | 'editor'>('list')

/** 主区视图：笔记 / 待办（方案 A：待办融入主界面，不再使用全屏覆盖层） */
const mainView = ref<'notes' | 'todos'>('notes')
const todoStore = useTodoStore()

// 侧边栏覆盖层（手机/平板模式）
const sidebarVisible = ref(false)
const sidebarOverlayVisible = computed(() => !isDesktopLayout.value && sidebarVisible.value)

const openSidebar = () => {
  if (isDesktopLayout.value) return
  sidebarVisible.value = true
}

const closeSidebar = () => {
  sidebarVisible.value = false
}

// 布局容器样式计算
const sidebarContainerClass = computed(() => {
  if (isDesktopLayout.value) {
    return 'sidebar-container-desktop'
  }
  return [
    'sidebar-container-overlay',
    sidebarVisible.value ? 'sidebar-overlay-visible' : 'sidebar-overlay-hidden',
  ]
})

const noteListContainerClass = computed(() => {
  if (isDesktopLayout.value) {
    return 'notelist-container-desktop'
  }
  if (isTabletLayout.value) {
    return 'notelist-container-tablet'
  }
  // 手机模式
  return [
    'notelist-container-mobile',
    mobileView.value === 'list' ? 'mobile-view-active' : 'mobile-view-hidden-left',
  ]
})

const editorContainerClass = computed(() => {
  if (isDesktopLayout.value || isTabletLayout.value) {
    return 'editor-container-flex'
  }
  // 手机模式
  return [
    'editor-container-mobile',
    mobileView.value === 'editor' ? 'mobile-view-active' : 'mobile-view-hidden-right',
  ]
})

// 应用模式：'loading' | 'setup' | 'select' | 'main'
const appMode = ref<'loading' | 'setup' | 'select' | 'main'>('loading')
const hasExistingProfiles = ref(false)

const onSetupBack = () => {
  editProfileData.value = undefined
  appMode.value = 'select'
}

const onCreateProfile = () => {
  editProfileData.value = undefined
  appMode.value = 'setup'
}

const onSetupComplete = async () => {
  editProfileData.value = undefined
  // 热重连后进入主界面（不再依赖进程重启）
  await enterMainMode()
}

// 是否可以关闭 ProfileSelector 返回主界面（从设置进入时可以，首次启动时不行）
const canCloseSelector = ref(false)

const doSwitchToProfileSelector = () => {
  hasExistingProfiles.value = true
  canCloseSelector.value = true
  appMode.value = 'select'
}

const switchToProfileSelector = () => guardUnsavedChanges(doSwitchToProfileSelector)

const returnToMain = async () => {
  await enterMainMode()
}

const editProfileData = ref<(ProfileConfig & { id: string }) | undefined>(undefined)

const doEditProfile = async (profileId: string) => {
  try {
    const config = await profileApi.getProfile(profileId)
    editProfileData.value = { ...config, id: profileId }
    appMode.value = 'setup'
  } catch (e: unknown) {
    showError(e)
  }
}

const onEditProfile = (profileId: string) => guardUnsavedChanges(() => doEditProfile(profileId))

// 锁屏
const { isLocked, lock, unlock, checkStartupLock, setupMinimizeListener } = useLockScreen()

// 屏保
const { checkStartup: checkScreenSaverStartup } = useScreenSaver()

// 折叠状态
const sidebarCollapsed = ref(false)
const noteListCollapsed = ref(false)

// 导入对话框
const importDialogVisible = ref(false)
// 备份对话框
const backupDialogVisible = ref(false)
// 设置对话框
const settingsDialogVisible = ref(false)
// 回收站对话框
const trashDialogVisible = ref(false)
// 模板对话框
const templateDialogVisible = ref(false)

// -------------------- 待办视图切换 --------------------
/** 切换导航并展示待办主视图（TodoPanel 挂载时会自动加载清单与统计） */
const switchToTodos = async (apply: () => void) => {
  apply()
  mainView.value = 'todos'
  await todoStore.loadTodos()
  await todoStore.loadStats()
}

const handleTodoView = async (view: TodoView) => {
  await switchToTodos(() => {
    todoStore.deleted = false
    // 切换到智能视图（All/Today/Planned/Overdue）时清掉清单/标签过滤，
    // 否则新建待办会继承残留的 activeListId 被错误归类。
    todoStore.clearTodoFilters()
    todoStore.setView(view)
  })
}

const handleTodoTrash = async () => {
  await switchToTodos(() => {
    todoStore.deleted = true
    todoStore.setView('all')
  })
}

const handleTodoList = async (listId: number | null) => {
  await switchToTodos(() => {
    // store 内部保证清单/标签互斥，避免两个过滤条件叠加导致查不到待办
    todoStore.setActiveList(listId)
  })
}

const handleTodoTag = async (tagId: number | null) => {
  await switchToTodos(() => {
    todoStore.setActiveTag(tagId)
  })
}

/** 底部工具条入口：直接打开待办（全部视图） */
const openTodos = async () => {
  mainView.value = 'todos'
  // 清掉残留的清单/标签过滤，确保「全部」视图看到所有待办
  todoStore.clearTodoFilters()
  await todoStore.loadLists()
  await todoStore.loadTodos()
  await todoStore.loadStats()
}

/** 从待办返回笔记视图 */
const backToNotes = () => {
  mainView.value = 'notes'
}
// 命令面板
const commandPaletteVisible = ref(false)
// 日志管理对话框
const logDialogVisible = ref(false)
// 自动更新
const updateCheckerRef = ref<InstanceType<typeof UpdateChecker> | null>(null)
// 帮助手册
async function openHelp() {
  await openHelpInNewWindow()
}
// NoteList宽度
const noteListWidth = ref(320)
const DEFAULT_NOTE_LIST_WIDTH = 320

const handleNoteListToggle = () => {
  noteListCollapsed.value = !noteListCollapsed.value
  noteListWidth.value = DEFAULT_NOTE_LIST_WIDTH
}

const {
  // 数据状态
  notebooks,
  notes,
  tags,
  query,
  histories,
  // UI 状态 refs
  activeNotebook,
  activeTag,
  activeNote,
  editMode,
  notePageIndex,
  notePageSize,
  noteTotal,
  historyPageIndex,
  historyPageSize,
  historyTotal,
  historyLoading,
  // 笔记数据
  activeNoteData,
  // 操作方法
  saveNotebook,
  deleteNotebook,
  saveTag,
  deleteTag,
  setActiveNotebook,
  setActiveTag,
  setActiveNote,
  createNewNote,
  saveNote,
  cancelEdit,
  deleteNote,
  updateNoteTitle,
  updateNoteContent,
  updateNoteContentType,
  updateNoteSetting,
  handleUpdateSearchQuery,
  handleNoteSizeChange,
  handleNoteCurrentChange,
  openHistoryDialog,
  handleNoteHistorySizeChange,
  handleNoteHistoryCurrentChange,
  refreshAllData,
  initialize: initializeNotes,
} = useNotes()

// -------------------- 未保存更改拦截 --------------------
const unsavedDialogVisible = ref(false)
let pendingUnsavedAction: (() => void | Promise<void>) | null = null

watch(unsavedDialogVisible, (visible) => {
  if (!visible) pendingUnsavedAction = null
})

/** 在可能丢弃编辑缓冲区的操作前进行脏检查 */
function guardUnsavedChanges(action: () => void | Promise<void>) {
  if (!appStore.isDirty) {
    void action()
    return
  }
  pendingUnsavedAction = action
  unsavedDialogVisible.value = true
}

const resolveUnsaved = async (choice: 'save' | 'discard' | 'cancel') => {
  const action = pendingUnsavedAction
  pendingUnsavedAction = null
  unsavedDialogVisible.value = false
  if (!action || choice === 'cancel') return
  if (choice === 'save') {
    await saveNote()
    // 保存失败时 isDirty 仍为 true，保留编辑态避免静默丢数据
    if (appStore.isDirty) return
  } else {
    cancelEdit()
  }
  await action()
}

// 拖拽排序
const handleReorderNotebooks = async (orders: [string, number][]) => {
  try {
    await noteApi.reorderNotebooks(orders.map(([id, order]) => [Number(id), order]))
    await refreshAllData()
  } catch (e: unknown) {
    showError(e)
  }
}

const handleReorderTags = async (orders: [string, number][]) => {
  try {
    await noteApi.reorderTags(orders.map(([id, order]) => [Number(id), order]))
    await refreshAllData()
  } catch (e: unknown) {
    showError(e)
  }
}

// 切换笔记置顶
const handleTogglePin = async (noteId: string) => {
  try {
    const updatedNote = await noteApi.toggleNotePin(Number(noteId))
    if (updatedNote) {
      appStore.updateNote(noteToShowNote(updatedNote))
      // 刷新列表以更新排序
      await refreshAllData()
    }
  } catch (e: unknown) {
    showError(e)
  }
}

// 切换笔记收藏/星标
const handleToggleStar = async (noteId: string) => {
  try {
    const updatedNote = await noteApi.toggleNoteStar(Number(noteId))
    if (updatedNote) {
      appStore.updateNote(noteToShowNote(updatedNote))
      // 刷新列表以更新排序
      await refreshAllData()
    }
  } catch (e: unknown) {
    showError(e)
  }
}

// ============================================================================
// 响应式导航处理
// ============================================================================

const handleSelectNotebook = (id: string) => {
  guardUnsavedChanges(() => {
    mainView.value = 'notes'
    setActiveNotebook(id)
    closeSidebar()
    if (isMobileLayout.value) mobileView.value = 'list'
  })
}

const handleSelectTag = (id: string) => {
  guardUnsavedChanges(() => {
    mainView.value = 'notes'
    setActiveTag(id)
    closeSidebar()
    if (isMobileLayout.value) mobileView.value = 'list'
  })
}

const handleSelectNote = (id: string) => {
  guardUnsavedChanges(() => {
    mainView.value = 'notes'
    setActiveNote(id)
    if (isMobileLayout.value) mobileView.value = 'editor'
  })
}

const handleCreateNote = () => {
  guardUnsavedChanges(() => {
    mainView.value = 'notes'
    createNewNote()
    closeSidebar()
    if (isMobileLayout.value) mobileView.value = 'editor'
  })
}

const handleEditorBack = () => {
  if (isMobileLayout.value) mobileView.value = 'list'
}

// 使用模板创建新笔记
const handleUseTemplate = (template: import('./types').NoteTemplate) => {
  guardUnsavedChanges(() => {
    templateDialogVisible.value = false
    createNewNote(template.contentType)
    // 将模板内容填入新笔记
    if (template.content) {
      updateNoteContent(template.content)
    }
    if (template.name) {
      updateNoteTitle(template.name)
    }
  })
}

// 将当前笔记存为模板
const handleSaveAsTemplate = async () => {
  if (!activeNoteData.value) return
  try {
    await templateApi.create({
      id: 0,
      name: activeNoteData.value.title || t('template.name'),
      content: activeNoteData.value.content || '',
      contentType: activeNoteData.value.contentType ?? 0,
      sortOrder: 0,
      createTime: null,
      updateTime: null,
    })
    showNotification({ type: 'success', message: t('template.saveAsTemplateSuccess') })
  } catch (e: unknown) {
    showError(e)
  }
}

// ============================================================================
// 快捷键配置驱动
// ============================================================================

const { getBindingText, buildHandlers, load: loadShortcuts } = useShortcutSettings()

// 快捷键处理函数映射（id → handler）
const switchLayoutHandler = () => {
  const modes: Array<'auto' | 'desktop' | 'tablet' | 'mobile'> = [
    'auto',
    'desktop',
    'tablet',
    'mobile',
  ]
  const currentIndex = modes.indexOf(layoutOverride.value as (typeof modes)[number])
  const nextIndex = (currentIndex + 1) % modes.length
  setLayoutOverride(modes[nextIndex])
}

const shortcutHandlerMap: Record<string, () => void> = {
  'save-note': () => {
    if (editMode.value && activeNote.value) saveNote()
  },
  'new-note': () => handleCreateNote(),
  'edit-note': () => {
    if (activeNote.value && !editMode.value) editMode.value = true
  },
  'cancel-edit': () => {
    if (editMode.value) cancelEdit()
  },
  'toggle-sidebar': () => {
    sidebarCollapsed.value = !sidebarCollapsed.value
  },
  'lock-app': () => lock(),
  'command-palette': () => {
    commandPaletteVisible.value = !commandPaletteVisible.value
  },
  'switch-layout': switchLayoutHandler,
  'help-manual': () => openHelp(),
  'switch-profile': () => {
    // 仅主界面模式响应（首次启动/向导/选择模式下忽略，避免中断流程）
    if (appMode.value === 'main') switchToProfileSelector()
  },
}

// 响应式快捷键（当用户修改绑定后自动更新）
const shortcutHandlers = computed(() => buildHandlers(shortcutHandlerMap))
useKeyboardShortcuts(shortcutHandlers)

/** 切换主题并持久化，与设置页主题下拉保持一致 */
const toggleTheme = async () => {
  try {
    const settings = await settingsApi.getAll()
    const current = settings.theme || 'light'
    const next = current === 'dark' ? 'light' : 'dark'
    await settingsApi.save({ theme: next })
    document.documentElement.setAttribute('data-theme', next)
  } catch (e: unknown) {
    showError(e)
  }
}

// 命令面板命令列表（快捷键显示从配置读取）
const paletteCommands = computed<PaletteCommand[]>(() => [
  {
    id: 'new-note',
    name: t('commandPalette.commands.newNote'),
    icon: markRaw(Plus),
    category: t('commandPalette.categories.notes'),
    shortcut: getBindingText('new-note'),
    handler: () => handleCreateNote(),
  },
  {
    id: 'save-note',
    name: t('commandPalette.commands.saveNote'),
    icon: markRaw(Save),
    category: t('commandPalette.categories.notes'),
    shortcut: getBindingText('save-note'),
    handler: () => {
      if (editMode.value && activeNote.value) saveNote()
    },
  },
  {
    id: 'edit-note',
    name: t('commandPalette.commands.editNote'),
    icon: markRaw(Pencil),
    category: t('commandPalette.categories.notes'),
    shortcut: getBindingText('edit-note'),
    handler: () => {
      if (activeNote.value && !editMode.value) editMode.value = true
    },
  },
  {
    id: 'delete-note',
    name: t('commandPalette.commands.deleteNote'),
    icon: markRaw(Trash2),
    category: t('commandPalette.categories.notes'),
    handler: () => {
      if (activeNote.value) deleteNote()
    },
  },
  {
    id: 'toggle-sidebar',
    name: t('commandPalette.commands.toggleSidebar'),
    icon: markRaw(PanelLeft),
    category: t('commandPalette.categories.view'),
    shortcut: getBindingText('toggle-sidebar'),
    handler: () => {
      sidebarCollapsed.value = !sidebarCollapsed.value
    },
  },
  {
    id: 'toggle-dark-mode',
    name: t('commandPalette.commands.toggleDarkMode'),
    icon: markRaw(document.documentElement.getAttribute('data-theme') === 'dark' ? Sun : Moon),
    category: t('commandPalette.categories.view'),
    handler: () => toggleTheme(),
  },
  {
    id: 'open-settings',
    name: t('commandPalette.commands.openSettings'),
    icon: markRaw(Settings),
    category: t('commandPalette.categories.app'),
    handler: () => {
      settingsDialogVisible.value = true
    },
  },
  {
    id: 'open-trash',
    name: t('commandPalette.commands.openTrash'),
    icon: markRaw(Trash2),
    category: t('commandPalette.categories.app'),
    handler: () => {
      trashDialogVisible.value = true
    },
  },
  {
    id: 'open-backup',
    name: t('commandPalette.commands.openBackup'),
    icon: markRaw(Database),
    category: t('commandPalette.categories.app'),
    handler: () => {
      backupDialogVisible.value = true
    },
  },
  {
    id: 'open-templates',
    name: t('commandPalette.commands.openTemplates'),
    icon: markRaw(LayoutTemplate),
    category: t('commandPalette.categories.app'),
    handler: () => {
      templateDialogVisible.value = true
    },
  },
  {
    id: 'new-from-template',
    name: t('commandPalette.commands.newFromTemplate'),
    icon: markRaw(LayoutTemplate),
    category: t('commandPalette.categories.notes'),
    handler: () => {
      templateDialogVisible.value = true
    },
  },
  {
    id: 'lock-app',
    name: t('shortcuts.lockApp'),
    icon: markRaw(Lock),
    category: t('commandPalette.categories.app'),
    shortcut: getBindingText('lock-app'),
    handler: () => lock(),
  },
  {
    id: 'save-as-template',
    name: t('commandPalette.commands.saveAsTemplate'),
    icon: markRaw(FileDown),
    category: t('commandPalette.categories.notes'),
    handler: () => {
      if (activeNoteData.value) handleSaveAsTemplate()
    },
  },
  {
    id: 'print-note',
    name: t('commandPalette.commands.printNote'),
    icon: markRaw(PrinterIcon),
    category: t('commandPalette.categories.notes'),
    handler: () => {
      if (activeNoteData.value) {
        const title = activeNoteData.value.title || t('export.untitledNote')
        exportAsPdf(title, activeNoteData.value.content || '')
      }
    },
  },
  {
    id: 'switch-layout',
    name: t('shortcuts.switchLayout'),
    icon: markRaw(Monitor),
    category: t('commandPalette.categories.view'),
    shortcut: getBindingText('switch-layout'),
    handler: switchLayoutHandler,
  },
  {
    id: 'help-manual',
    name: t('commandPalette.commands.viewHelp'),
    icon: markRaw(HelpCircle),
    category: t('commandPalette.categories.app'),
    shortcut: getBindingText('help-manual'),
    handler: () => openHelp(),
  },
  {
    id: 'open-logs',
    name: t('log.openLogManager'),
    icon: markRaw(ScrollText),
    category: t('commandPalette.categories.app'),
    handler: () => {
      settingsDialogVisible.value = false
      logDialogVisible.value = true
    },
  },
  {
    id: 'check-for-updates',
    name: t('commandPalette.commands.checkForUpdates'),
    icon: markRaw(RefreshCw),
    category: t('commandPalette.categories.app'),
    handler: () => {
      updateCheckerRef.value?.checkForUpdates()
    },
  },
])

// 关闭窗口拦截：未保存时提示确认
// 自动备份定时器
let autoBackupTimer: ReturnType<typeof setTimeout> | ReturnType<typeof setInterval> | null = null
let autoBackupErrorNotified = false

// 停止当前自动备份定时器
const stopAutoBackup = () => {
  if (autoBackupTimer) {
    clearTimeout(autoBackupTimer as ReturnType<typeof setTimeout>)
    clearInterval(autoBackupTimer as ReturnType<typeof setInterval>)
    autoBackupTimer = null
  }
}

// 重启自动备份（设置变更后调用）
const restartAutoBackup = () => {
  stopAutoBackup()
  autoBackupErrorNotified = false
  startAutoBackup()
}

const startAutoBackup = async () => {
  try {
    const settings = await settingsApi.getAll()
    if (settings.autoBackupEnabled !== '1') return

    const intervalHours = parseInt(settings.autoBackupInterval || '24')
    const retention = parseInt(settings.autoBackupRetention || '10')

    // 检查是否需要立即备份（距上次备份超过间隔）
    const backups = await backupApi.listAutoBackups()
    if (backups.length > 0) {
      // 从文件名解析时间：enote_backup_20260310_143000.sql
      const match = backups[0][0].match(/enote_backup_(\d{8})_(\d{6})/)
      if (match) {
        const dateStr = `${match[1].slice(0, 4)}-${match[1].slice(4, 6)}-${match[1].slice(6, 8)}T${match[2].slice(0, 2)}:${match[2].slice(2, 4)}:${match[2].slice(4, 6)}`
        const lastTime = new Date(dateStr).getTime()
        const elapsed = Date.now() - lastTime
        if (elapsed < intervalHours * 3600 * 1000) {
          // 距上次备份未超过间隔，设置剩余时间后的定时器
          const remaining = intervalHours * 3600 * 1000 - elapsed
          autoBackupTimer = setTimeout(async () => {
            await doAutoBackup(retention)
            // 之后按间隔定时
            autoBackupTimer = setInterval(
              () => doAutoBackup(retention),
              intervalHours * 3600 * 1000,
            )
          }, remaining)
          return
        }
      }
    }

    // 需要立即备份
    await doAutoBackup(retention)
    // 设置定时
    autoBackupTimer = setInterval(() => doAutoBackup(retention), intervalHours * 3600 * 1000)
  } catch (e: unknown) {
    // 自动备份初始化失败，首次通知用户
    if (!autoBackupErrorNotified) {
      autoBackupErrorNotified = true
      showNotification({
        type: 'warning',
        message: `${t('settings.autoBackupFailed')}: ${parseError(e)}`,
        duration: 5000,
      })
    }
  }
}

const doAutoBackup = async (retention: number) => {
  try {
    const filename = await backupApi.autoBackup()
    await backupApi.cleanupOldBackups(retention)
    autoBackupErrorNotified = false // 成功后重置，下次失败可再通知

    // 云备份：上传到云端
    try {
      const settings = await settingsApi.getAll()
      if (settings.cloudBackupEnabled === '1' && settings.cloudBackupProvider) {
        await cloudBackupApi.uploadToCloud(filename)
        const cloudRetention = parseInt(settings.cloudBackupRetention || '10')
        await cloudBackupApi.cleanupBackups(cloudRetention)
      }
    } catch (e: unknown) {
      // 云备份失败不影响本地备份成功，仅警告一次
      if (!autoBackupErrorNotified) {
        showNotification({
          type: 'warning',
          message: `${t('settings.cloudBackupUploadFailed')}: ${parseError(e)}`,
          duration: 5000,
        })
      }
    }
  } catch (e: unknown) {
    if (!autoBackupErrorNotified) {
      autoBackupErrorNotified = true
      showNotification({
        type: 'warning',
        message: `${t('settings.autoBackupFailed')}: ${parseError(e)}`,
        duration: 5000,
      })
    }
  }
}

// Tauri 事件监听只注册一次，避免切换 Profile 后重复弹窗或重复通知
let mainModeListenersInitialized = false
const mainModeUnlisteners: Array<() => void> = []

/** 进入主应用模式后的初始化 */
const enterMainMode = async () => {
  appMode.value = 'main'

  // 初始化数据
  await loadShortcuts()
  await initializeNotes()

  if (!mainModeListenersInitialized) {
    mainModeListenersInitialized = true

    // 桌面端：窗口关闭时最小化到托盘（Tauri 平台特性）
    if (!isTauriMobile.value) {
      const currentWindow = getCurrentWindow()
      mainModeUnlisteners.push(
        await currentWindow.onCloseRequested(async (event) => {
          event.preventDefault()
          if (appStore.isDirty) {
            const confirmed = await ask(t('editor.unsavedChanges.message'), {
              title: t('editor.unsavedChanges.title'),
              kind: 'warning',
            })
            if (!confirmed) return
          }
          await currentWindow.hide()
        }),
      )
    }

    // 监听菜单栏事件
    mainModeUnlisteners.push(await listen('menu-help-manual', () => openHelp()))
    mainModeUnlisteners.push(
      await listen('menu-check-update', () => updateCheckerRef.value?.checkForUpdates()),
    )
    mainModeUnlisteners.push(
      await listen('menu-switch-profile', () => {
        if (appMode.value === 'main') switchToProfileSelector()
      }),
    )

    // Git 远程同步结果（连接时同步 / 提交后自动推送）
    mainModeUnlisteners.push(
      await listen<{ ok: boolean; operation: string; code?: string; message: string }>(
        'git-sync-result',
        (event) => {
          const p = event.payload
          if (p.ok) {
            showNotification({
              type: 'success',
              message:
                p.operation === 'push' ? t('setup.gitPushSuccess') : t('setup.gitSyncSuccess'),
            })
          } else if (p.code) {
            const key = `errorCodes.${p.code}`
            showNotification({
              type: 'error',
              message: te(key) ? t(key, [p.message]) : t('errorCodes.GIT_SYNC_FAILED', [p.message]),
            })
          }
        },
      ),
    )
  }

  // 启动自动备份
  startAutoBackup()

  // 检查启动锁屏
  await checkStartupLock()
  setupMinimizeListener()

  // 初始化屏保
  await checkScreenSaverStartup()
}

const initApp = async () => {
  try {
    const needsSetup = await profileApi.checkSetupNeeded()
    if (needsSetup) {
      appMode.value = 'setup'
      return
    }

    const profiles = await profileApi.listProfiles()
    hasExistingProfiles.value = profiles.length > 0
    const index = await profileApi.getProfileIndex()

    if (profiles.length > 1 && !index.autoConnect) {
      appMode.value = 'select'
      return
    }
  } catch (err: unknown) {
    const shouldRetry = await ask(`${t('error.startupErrorMessage')}\n\n${parseError(err)}`, {
      title: t('error.startupError'),
      kind: 'error',
      okLabel: t('common.retry'),
      cancelLabel: t('common.close'),
    })
    if (shouldRetry) {
      await initApp()
    } else {
      await getCurrentWindow().close()
    }
    return
  }

  await enterMainMode()
}

// 检测是否运行在屏保独立窗口中
const isScreenSaverWindow =
  new URLSearchParams(window.location.search).get('mode') === 'screensaver'

// 辅助显示器：URL 中带有 monitor=N（N > 0）参数
// 仅显示纯色背景，不加载屏保 UI 组件
const monitorIdx = parseInt(new URLSearchParams(window.location.search).get('monitor') || '0')
const isSecondaryMonitor = isScreenSaverWindow && monitorIdx > 0

// 屏保窗口：仅初始化屏保，跳过数据库等全部初始化
onMounted(() => {
  if (isScreenSaverWindow) {
    checkScreenSaverStartup()
    return
  }
  initApp()
})

onUnmounted(() => {
  if (autoBackupTimer) {
    clearInterval(autoBackupTimer)
    autoBackupTimer = null
  }
  mainModeUnlisteners.forEach((unlisten) => unlisten())
  mainModeUnlisteners.length = 0
  mainModeListenersInitialized = false
})
</script>

<style scoped>
/* 加载屏 */
.loading-screen {
  position: fixed;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 24px;
  background: var(--color-bg-primary, #ffffff);
  z-index: 9999;
}

.loading-icon {
  width: 48px;
  height: 48px;
  color: var(--color-primary, #4f46e5);
}

.loading-spinner {
  width: 28px;
  height: 28px;
  border: 3px solid var(--color-border, #e2e8f0);
  border-top-color: var(--color-primary, #4f46e5);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

.loading-text {
  font-size: 13px;
  color: var(--color-text-secondary, #94a3b8);
  letter-spacing: 0.5px;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

/* 淡出过渡 */
.fade-leave-active {
  transition: opacity 0.3s ease;
}

.fade-leave-to {
  opacity: 0;
}
</style>

<style>
/* 辅助显示器屏保背景（非 scoped，确保独立窗口生效） */
.screensaver-secondary-bg {
  position: fixed;
  inset: 0;
  background-color: #1a1a2e;
  z-index: 99999;
}
</style>
