import { computed, markRaw, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { settingsApi } from '../api/note'
import { showError } from '../utils/errorHandler'
import { exportAsPdf } from '../utils/export'
import type { PaletteCommand } from '../components/CommandPalette.vue'
import { useKeyboardShortcuts } from './useKeyboardShortcuts'
import { useShortcutSettings } from './useShortcutSettings'
import type { ShowNote } from '../types'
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
  HelpCircle,
  ScrollText,
  RefreshCw,
  Printer as PrinterIcon,
} from '@lucide/vue'

export interface AppShortcutsContext {
  appMode: Ref<'loading' | 'setup' | 'select' | 'main'>
  layoutOverride: Ref<string>
  setLayoutOverride: (mode: 'auto' | 'desktop' | 'tablet' | 'mobile') => void
  editMode: Ref<boolean>
  activeNote: Ref<string | null>
  activeNoteData: Ref<ShowNote | null>
  sidebarCollapsed: Ref<boolean>
  commandPaletteVisible: Ref<boolean>
  settingsDialogVisible: Ref<boolean>
  trashDialogVisible: Ref<boolean>
  backupDialogVisible: Ref<boolean>
  templateDialogVisible: Ref<boolean>
  logDialogVisible: Ref<boolean>
  updateCheckerRef: Ref<{ checkForUpdates: (manual?: boolean) => void } | null>
  saveNote: () => Promise<void>
  cancelEdit: () => void
  deleteNote: () => void
  handleCreateNote: () => void
  handleSaveAsTemplate: () => Promise<void>
  switchToProfileSelector: () => void
  lock: () => void
  openHelp: () => Promise<void>
}

/** 快捷键绑定、命令面板命令列表与主题切换 */
export function useAppShortcuts(ctx: AppShortcutsContext) {
  const { t } = useI18n()
  const { getBindingText, buildHandlers, load: loadShortcuts } = useShortcutSettings()

  const switchLayoutHandler = () => {
    const modes: Array<'auto' | 'desktop' | 'tablet' | 'mobile'> = [
      'auto',
      'desktop',
      'tablet',
      'mobile',
    ]
    const currentIndex = modes.indexOf(ctx.layoutOverride.value as (typeof modes)[number])
    const nextIndex = (currentIndex + 1) % modes.length
    ctx.setLayoutOverride(modes[nextIndex])
  }

  // 快捷键处理函数映射（id → handler）
  const shortcutHandlerMap: Record<string, () => void> = {
    'save-note': () => {
      if (ctx.editMode.value && ctx.activeNote.value) ctx.saveNote()
    },
    'new-note': () => ctx.handleCreateNote(),
    'edit-note': () => {
      if (ctx.activeNote.value && !ctx.editMode.value) ctx.editMode.value = true
    },
    'cancel-edit': () => {
      if (ctx.editMode.value) ctx.cancelEdit()
    },
    'toggle-sidebar': () => {
      ctx.sidebarCollapsed.value = !ctx.sidebarCollapsed.value
    },
    'lock-app': () => ctx.lock(),
    'command-palette': () => {
      ctx.commandPaletteVisible.value = !ctx.commandPaletteVisible.value
    },
    'switch-layout': switchLayoutHandler,
    'help-manual': () => void ctx.openHelp(),
    'switch-profile': () => {
      // 仅主界面模式响应（首次启动/向导/选择模式下忽略，避免中断流程）
      if (ctx.appMode.value === 'main') ctx.switchToProfileSelector()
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
      handler: () => ctx.handleCreateNote(),
    },
    {
      id: 'save-note',
      name: t('commandPalette.commands.saveNote'),
      icon: markRaw(Save),
      category: t('commandPalette.categories.notes'),
      shortcut: getBindingText('save-note'),
      handler: () => {
        if (ctx.editMode.value && ctx.activeNote.value) ctx.saveNote()
      },
    },
    {
      id: 'edit-note',
      name: t('commandPalette.commands.editNote'),
      icon: markRaw(Pencil),
      category: t('commandPalette.categories.notes'),
      shortcut: getBindingText('edit-note'),
      handler: () => {
        if (ctx.activeNote.value && !ctx.editMode.value) ctx.editMode.value = true
      },
    },
    {
      id: 'delete-note',
      name: t('commandPalette.commands.deleteNote'),
      icon: markRaw(Trash2),
      category: t('commandPalette.categories.notes'),
      handler: () => {
        if (ctx.activeNote.value) ctx.deleteNote()
      },
    },
    {
      id: 'toggle-sidebar',
      name: t('commandPalette.commands.toggleSidebar'),
      icon: markRaw(PanelLeft),
      category: t('commandPalette.categories.view'),
      shortcut: getBindingText('toggle-sidebar'),
      handler: () => {
        ctx.sidebarCollapsed.value = !ctx.sidebarCollapsed.value
      },
    },
    {
      id: 'toggle-dark-mode',
      name: t('commandPalette.commands.toggleDarkMode'),
      icon: markRaw(document.documentElement.getAttribute('data-theme') === 'dark' ? Sun : Moon),
      category: t('commandPalette.categories.view'),
      handler: () => void toggleTheme(),
    },
    {
      id: 'open-settings',
      name: t('commandPalette.commands.openSettings'),
      icon: markRaw(Settings),
      category: t('commandPalette.categories.app'),
      handler: () => {
        ctx.settingsDialogVisible.value = true
      },
    },
    {
      id: 'open-trash',
      name: t('commandPalette.commands.openTrash'),
      icon: markRaw(Trash2),
      category: t('commandPalette.categories.app'),
      handler: () => {
        ctx.trashDialogVisible.value = true
      },
    },
    {
      id: 'open-backup',
      name: t('commandPalette.commands.openBackup'),
      icon: markRaw(Database),
      category: t('commandPalette.categories.app'),
      handler: () => {
        ctx.backupDialogVisible.value = true
      },
    },
    {
      id: 'open-templates',
      name: t('commandPalette.commands.openTemplates'),
      icon: markRaw(LayoutTemplate),
      category: t('commandPalette.categories.app'),
      handler: () => {
        ctx.templateDialogVisible.value = true
      },
    },
    {
      id: 'new-from-template',
      name: t('commandPalette.commands.newFromTemplate'),
      icon: markRaw(LayoutTemplate),
      category: t('commandPalette.categories.notes'),
      handler: () => {
        ctx.templateDialogVisible.value = true
      },
    },
    {
      id: 'lock-app',
      name: t('shortcuts.lockApp'),
      icon: markRaw(Lock),
      category: t('commandPalette.categories.app'),
      shortcut: getBindingText('lock-app'),
      handler: () => ctx.lock(),
    },
    {
      id: 'save-as-template',
      name: t('commandPalette.commands.saveAsTemplate'),
      icon: markRaw(FileDown),
      category: t('commandPalette.categories.notes'),
      handler: () => {
        if (ctx.activeNoteData.value) void ctx.handleSaveAsTemplate()
      },
    },
    {
      id: 'print-note',
      name: t('commandPalette.commands.printNote'),
      icon: markRaw(PrinterIcon),
      category: t('commandPalette.categories.notes'),
      handler: () => {
        if (ctx.activeNoteData.value) {
          const title = ctx.activeNoteData.value.title || t('export.untitledNote')
          exportAsPdf(title, ctx.activeNoteData.value.content || '')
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
      handler: () => void ctx.openHelp(),
    },
    {
      id: 'open-logs',
      name: t('log.openLogManager'),
      icon: markRaw(ScrollText),
      category: t('commandPalette.categories.app'),
      handler: () => {
        ctx.settingsDialogVisible.value = false
        ctx.logDialogVisible.value = true
      },
    },
    {
      id: 'check-for-updates',
      name: t('commandPalette.commands.checkForUpdates'),
      icon: markRaw(RefreshCw),
      category: t('commandPalette.categories.app'),
      handler: () => {
        ctx.updateCheckerRef.value?.checkForUpdates()
      },
    },
  ])

  return { loadShortcuts, paletteCommands, toggleTheme }
}
