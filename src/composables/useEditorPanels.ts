import { onBeforeUnmount, onMounted, ref } from 'vue'

/** 右侧附件/链接抽屉与 ESC 关闭行为 */
export function useEditorPanels() {
  const showAttachmentPanel = ref(false)
  const showLinkPanel = ref(false)

  const closeDrawer = () => {
    showAttachmentPanel.value = false
    showLinkPanel.value = false
  }

  const handleDrawerTabSwitch = (tab: 'attachment' | 'link') => {
    if (tab === 'attachment') {
      showAttachmentPanel.value = true
      showLinkPanel.value = false
    } else {
      showLinkPanel.value = true
      showAttachmentPanel.value = false
    }
  }

  const toggleAttachment = () => {
    showAttachmentPanel.value = !showAttachmentPanel.value
    showLinkPanel.value = false
  }

  const toggleLink = () => {
    showLinkPanel.value = !showLinkPanel.value
    showAttachmentPanel.value = false
  }

  const handleDrawerEsc = (e: KeyboardEvent) => {
    if (e.key === 'Escape' && (showAttachmentPanel.value || showLinkPanel.value)) {
      closeDrawer()
    }
  }

  onMounted(() => window.addEventListener('keydown', handleDrawerEsc))
  onBeforeUnmount(() => window.removeEventListener('keydown', handleDrawerEsc))

  return {
    showAttachmentPanel,
    showLinkPanel,
    handleDrawerTabSwitch,
    toggleAttachment,
    toggleLink,
    closeDrawer,
  }
}
