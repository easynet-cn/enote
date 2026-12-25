import { ref, watch } from 'vue'
import { useAppStore } from '../stores/app'

/** 在可能丢弃编辑缓冲区的操作前统一进行脏检查与保存/放弃确认 */
export function useUnsavedGuard(saveNote: () => Promise<void>, cancelEdit: () => void) {
  const appStore = useAppStore()
  const unsavedDialogVisible = ref(false)
  let pendingUnsavedAction: (() => void | Promise<void>) | null = null

  watch(unsavedDialogVisible, (visible) => {
    if (!visible) pendingUnsavedAction = null
  })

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

  return { unsavedDialogVisible, guardUnsavedChanges, resolveUnsaved }
}
