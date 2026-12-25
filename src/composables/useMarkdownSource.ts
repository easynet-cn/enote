import { ref, type Ref, type ShallowRef } from 'vue'
import { Editor } from '@tiptap/vue-3'
import { getMarkdownFromEditor } from '../types/tiptap-markdown'
import { ContentType, MarkdownLayout } from '../types'
import type { ShowNote } from '../types'
import { throttle } from '../utils/debounce'
import { MARKDOWN_PREVIEW_THROTTLE } from '../config/constants'
import { preprocessMarkdown } from '../utils/markdownWorker'

export interface UseMarkdownSourceOptions {
  editor: ShallowRef<Editor | undefined>
  activeNote: Ref<ShowNote | null>
  onContentChange: (content: string) => void
}

/** Markdown 源码编辑、分栏布局与节流预览 */
export function useMarkdownSource(options: UseMarkdownSourceOptions) {
  const { editor, activeNote, onContentChange } = options

  const sourceMode = ref(false)
  const markdownSource = ref('')
  const markdownLayout = ref<MarkdownLayout>(MarkdownLayout.None)

  const throttledUpdatePreview = throttle(async (content: string) => {
    if (editor.value) {
      const processedContent = await preprocessMarkdown(content)
      editor.value.commands.setContent(processedContent)
    }
  }, MARKDOWN_PREVIEW_THROTTLE)

  const handleMarkdownLayoutChange = (layout: MarkdownLayout) => {
    markdownLayout.value = layout

    // 切换到双面板布局时，同步源码
    if (layout !== MarkdownLayout.None && editor.value) {
      markdownSource.value = getMarkdownFromEditor(editor.value)
    }
  }

  const toggleSourceMode = () => {
    if (!editor.value) return

    if (sourceMode.value) {
      editor.value.commands.setContent(markdownSource.value)
    } else {
      markdownSource.value = getMarkdownFromEditor(editor.value)
    }
    sourceMode.value = !sourceMode.value
  }

  const handleMarkdownSourceUpdate = (value: string) => {
    markdownSource.value = value
    handleSourceChange()
  }

  const handleSourceChange = () => {
    const contentType = activeNote.value?.contentType ?? ContentType.Html
    if (contentType === ContentType.Markdown) {
      onContentChange(markdownSource.value)

      if (markdownLayout.value !== MarkdownLayout.None) {
        throttledUpdatePreview(markdownSource.value)
      }
    } else {
      if (editor.value) {
        editor.value.commands.setContent(markdownSource.value)
        onContentChange(editor.value.getHTML())
      }
    }
  }

  /** 切换笔记时重置源码模式与布局 */
  const reset = () => {
    sourceMode.value = false
    markdownLayout.value = MarkdownLayout.None
  }

  return {
    sourceMode,
    markdownSource,
    markdownLayout,
    handleMarkdownLayoutChange,
    toggleSourceMode,
    handleMarkdownSourceUpdate,
    handleSourceChange,
    reset,
  }
}
