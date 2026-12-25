import { onUnmounted } from 'vue'
import { backupApi, cloudBackupApi, settingsApi } from '../api/note'
import { showNotification } from '../components/ui/notification'
import { parseError } from '../utils/errorHandler'

/** 自动备份调度（含云备份上传与清理），设置变更后可热重启 */
export function useAutoBackup(t: (key: string) => string) {
  let autoBackupTimer: ReturnType<typeof setTimeout> | ReturnType<typeof setInterval> | null = null
  let autoBackupErrorNotified = false

  const stopAutoBackup = () => {
    if (autoBackupTimer) {
      clearTimeout(autoBackupTimer as ReturnType<typeof setTimeout>)
      clearInterval(autoBackupTimer as ReturnType<typeof setInterval>)
      autoBackupTimer = null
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

  /** 重启自动备份（设置变更后调用） */
  const restartAutoBackup = () => {
    stopAutoBackup()
    autoBackupErrorNotified = false
    void startAutoBackup()
  }

  onUnmounted(stopAutoBackup)

  return { startAutoBackup, stopAutoBackup, restartAutoBackup }
}
