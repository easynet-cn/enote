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
import { ref, computed, defineAsyncComponent } from 'vue'
import { useI18n } from 'vue-i18n'
import { noteApi, templateApi, profileApi } from './api/note'
import { noteToShowNote } from './utils/converters'
import { useNotes } from './composables/useNotes'
import { useLockScreen } from './composables/useLockScreen'
import { useScreenSaver } from './composables/useScreenSaver'
import { useAppStore } from './stores/app'
import { useTodoStore } from './stores/todos'
import { usePlatform } from './composables/usePlatform'
import { useUnsavedGuard } from './composables/useUnsavedGuard'
import { useAutoBackup } from './composables/useAutoBackup'
import { useAppShortcuts } from './composables/useAppShortcuts'
import { useAppLifecycle } from './composables/useAppLifecycle'
import AppSidebar from './components/AppSidebar.vue'
import NoteList from './components/NoteList.vue'
import NoteEditor from './components/NoteEditor.vue'
import ErrorBoundary from './components/ui/ErrorBoundary.vue'
import UnsavedChangesDialog from './components/UnsavedChangesDialog.vue'
import { openHelpInNewWindow } from './utils/multiWindow'
import { showNotification } from './components/ui/notification'
import { showError } from './utils/errorHandler'
import { NotebookPen } from '@lucide/vue'
import type { ProfileConfig, TodoView } from './types'

// 启动模式组件懒加载 —— 仅在特定启动模式下才需要
const SetupWizard = defineAsyncComponent(() => import('./components/SetupWizard.vue'))
const ProfileSelector = defineAsyncComponent(() => import('./components/ProfileSelector.vue'))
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

const { t } = useI18n()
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
const { unsavedDialogVisible, guardUnsavedChanges, resolveUnsaved } = useUnsavedGuard(
  saveNote,
  cancelEdit,
)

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

// -------------------- 快捷键与命令面板 --------------------
const { loadShortcuts, paletteCommands } = useAppShortcuts({
  appMode,
  layoutOverride,
  setLayoutOverride,
  editMode,
  activeNote,
  activeNoteData,
  sidebarCollapsed,
  commandPaletteVisible,
  settingsDialogVisible,
  trashDialogVisible,
  backupDialogVisible,
  templateDialogVisible,
  logDialogVisible,
  updateCheckerRef,
  saveNote,
  cancelEdit,
  deleteNote,
  handleCreateNote,
  handleSaveAsTemplate,
  switchToProfileSelector,
  lock,
  openHelp,
})

// -------------------- 自动备份 --------------------
const { startAutoBackup, restartAutoBackup } = useAutoBackup(t)

// -------------------- 应用生命周期 --------------------
const { isScreenSaverWindow, isSecondaryMonitor, enterMainMode } = useAppLifecycle({
  appMode,
  hasExistingProfiles,
  isTauriMobile,
  updateCheckerRef,
  isDirty: () => appStore.isDirty,
  startAutoBackup,
  loadShortcuts,
  initializeNotes,
  checkStartupLock,
  setupMinimizeListener,
  checkScreenSaverStartup,
  switchToProfileSelector,
  openHelp,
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
