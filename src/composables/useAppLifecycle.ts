import { onMounted, onUnmounted, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { listen } from '@tauri-apps/api/event'
import { ask } from '@tauri-apps/plugin-dialog'
import { profileApi } from '../api/note'
import { showNotification } from '../components/ui/notification'
import { parseError } from '../utils/errorHandler'

export interface AppLifecycleContext {
  appMode: Ref<'loading' | 'setup' | 'select' | 'main'>
  hasExistingProfiles: Ref<boolean>
  isTauriMobile: Ref<boolean>
  updateCheckerRef: Ref<{ checkForUpdates: (manual?: boolean) => void } | null>
  isDirty: () => boolean
  startAutoBackup: () => Promise<void>
  loadShortcuts: () => Promise<void>
  initializeNotes: () => Promise<void>
  checkStartupLock: () => Promise<void>
  setupMinimizeListener: () => void
  checkScreenSaverStartup: () => Promise<void>
  switchToProfileSelector: () => void
  openHelp: () => Promise<void>
}

/** 启动模式判定、主模式事件监听与 Profile 初始化流程 */
export function useAppLifecycle(ctx: AppLifecycleContext) {
  const { t, te } = useI18n()

  // Tauri 事件监听只注册一次，避免切换 Profile 后重复弹窗或重复通知
  let mainModeListenersInitialized = false
  const mainModeUnlisteners: Array<() => void> = []

  /** 进入主应用模式后的初始化 */
  const enterMainMode = async () => {
    ctx.appMode.value = 'main'

    // 初始化数据
    await ctx.loadShortcuts()
    await ctx.initializeNotes()

    if (!mainModeListenersInitialized) {
      mainModeListenersInitialized = true

      // 桌面端：窗口关闭时最小化到托盘（Tauri 平台特性）
      if (!ctx.isTauriMobile.value) {
        const currentWindow = getCurrentWindow()
        mainModeUnlisteners.push(
          await currentWindow.onCloseRequested(async (event) => {
            event.preventDefault()
            if (ctx.isDirty()) {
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
      mainModeUnlisteners.push(await listen('menu-help-manual', () => void ctx.openHelp()))
      mainModeUnlisteners.push(
        await listen('menu-check-update', () => ctx.updateCheckerRef.value?.checkForUpdates()),
      )
      mainModeUnlisteners.push(
        await listen('menu-switch-profile', () => {
          if (ctx.appMode.value === 'main') ctx.switchToProfileSelector()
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
                message: te(key)
                  ? t(key, [p.message])
                  : t('errorCodes.GIT_SYNC_FAILED', [p.message]),
              })
            }
          },
        ),
      )
    }

    // 启动自动备份
    void ctx.startAutoBackup()

    // 检查启动锁屏
    await ctx.checkStartupLock()
    ctx.setupMinimizeListener()

    // 初始化屏保
    await ctx.checkScreenSaverStartup()
  }

  const initApp = async () => {
    try {
      const needsSetup = await profileApi.checkSetupNeeded()
      if (needsSetup) {
        ctx.appMode.value = 'setup'
        return
      }

      const profiles = await profileApi.listProfiles()
      ctx.hasExistingProfiles.value = profiles.length > 0
      const index = await profileApi.getProfileIndex()

      if (profiles.length > 1 && !index.autoConnect) {
        ctx.appMode.value = 'select'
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
      void ctx.checkScreenSaverStartup()
      return
    }
    void initApp()
  })

  onUnmounted(() => {
    mainModeUnlisteners.forEach((unlisten) => unlisten())
    mainModeUnlisteners.length = 0
    mainModeListenersInitialized = false
  })

  return { isScreenSaverWindow, isSecondaryMonitor, enterMainMode }
}
