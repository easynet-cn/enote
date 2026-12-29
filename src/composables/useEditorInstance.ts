import { onBeforeUnmount, ref, shallowRef, watch, type Ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Editor } from '@tiptap/vue-3'
import { getMarkdownExtensions, getRichTextExtensions } from '../config/editorExtensions'
import { getMarkdownFromEditor } from '../types/tiptap-markdown'
import { ContentType } from '../types'
import type { ShowNote } from '../types'
import { collectTocItems, type TocItem } from '../extensions'

export interface UseEditorInstanceOptions {
  activeNote: Ref<ShowNote | null>
  editMode: Ref<boolean>
  isNewNote: Ref<boolean>
  titleBarRef: Ref<{ focus: () => void } | null>
  onContentChange: (content: string) => void
}

/** TipTap 编辑器实例生命周期、笔记切换竞态与目录同步 */
export function useEditorInstance(options: UseEditorInstanceOptions) {
  const { t } = useI18n()
  const { activeNote, editMode, isNewNote, titleBarRef, onContentChange } = options

  const editor = shallowRef<Editor | undefined>(undefined)
  const tocVisible = ref(false)
  const tocItems = ref<TocItem[]>([])

  // 定时器与请求 ID 用于清理与防止快速切换笔记时的竞态条件
  let editModeFocusTimer: ReturnType<typeof setTimeout> | null = null
  let editorCreateRequestId = 0

  const focusEditorOrTitle = () => {
    if (isNewNote.value) {
      titleBarRef.value?.focus()
    } else {
      editor.value?.commands.focus('start')
    }
  }

  const scheduleEditModeFocus = () => {
    if (editModeFocusTimer) clearTimeout(editModeFocusTimer)
    editModeFocusTimer = setTimeout(() => {
      editModeFocusTimer = null
      focusEditorOrTitle()
    }, 100)
  }

  const syncTocFromEditor = (ed: Pick<Editor, 'state'>) => {
    const items = collectTocItems(ed.state.doc)
    const current = tocItems.value
    // 未发生变化时保持原数组引用，避免选区变动触发目录面板重复渲染
    if (
      current.length === items.length &&
      current.every(
        (item, index) =>
          item.id === items[index]?.id &&
          item.text === items[index]?.text &&
          item.level === items[index]?.level &&
          item.pos === items[index]?.pos,
      )
    ) {
      return
    }
    tocItems.value = items
  }

  const updateTocItems = () => {
    if (!editor.value) return
    syncTocFromEditor(editor.value)
  }

  // 创建编辑器实例
  const createEditor = async (contentType: ContentType, content: string) => {
    const requestId = ++editorCreateRequestId

    // 销毁旧编辑器
    if (editor.value) {
      editor.value.destroy()
    }

    // 检查是否已被更新的请求取代
    if (requestId !== editorCreateRequestId) return

    // 根据内容类型选择扩展：Markdown 模式使用 Markdown 扩展，富文本模式不使用
    const extensions =
      contentType === ContentType.Markdown
        ? await getMarkdownExtensions(t('editor.noteContentPlaceholder'))
        : await getRichTextExtensions(t('editor.noteContentPlaceholder'))

    // 异步加载后再次检查竞态
    if (requestId !== editorCreateRequestId) return

    editor.value = new Editor({
      extensions,
      content,
      // 竞态修复：用当前 editMode 状态初始化，而非硬编码 false
      // createEditor 是异步的，editMode watch 可能在编辑器创建前已触发，
      // 导致 setEditable(true) 成为空操作，编辑器最终保持不可编辑
      editable: editMode.value,
      editorProps: {
        attributes: {
          autocapitalize: 'off',
          autocorrect: 'off',
          spellcheck: 'false',
        },
      },
      onUpdate: ({ editor: ed }) => {
        onContentChange(
          contentType === ContentType.Markdown ? getMarkdownFromEditor(ed) : ed.getHTML(),
        )
        syncTocFromEditor(ed)
      },
      // onCreate 在 editor.value 赋值前触发，必须使用回调参数中的实例同步初始目录
      onCreate: ({ editor: ed }) => {
        syncTocFromEditor(ed)
      },
      onTransaction: ({ editor: ed }) => {
        syncTocFromEditor(ed)
      },
    })

    // 竞态修复：编辑器创建完成后，若 editMode 已为 true（watch 已提前触发），
    // 补充执行焦点逻辑（watch 中因 editor 不存在而跳过的部分）
    if (editMode.value) {
      scheduleEditModeFocus()
    }
  }

  // 初始化编辑器
  if (activeNote.value) {
    void createEditor(activeNote.value.contentType ?? ContentType.Html, activeNote.value.content)
  }

  // 监听活动笔记变化
  watch(activeNote, (newNote, oldNote) => {
    if (newNote) {
      if (editMode.value && oldNote && newNote.id === oldNote.id) {
        return
      }

      const newContentType = newNote.contentType ?? ContentType.Html
      const oldContentType = oldNote?.contentType ?? ContentType.Html
      const contentTypeChanged = newContentType !== oldContentType

      if (contentTypeChanged || !editor.value) {
        void createEditor(newContentType, newNote.content)
      } else {
        editor.value.commands.setContent(newNote.content)
      }
    }
  })

  // 监听编辑模式变化
  watch(editMode, (newMode) => {
    if (editor.value && newMode) {
      editor.value.setEditable(true)
      scheduleEditModeFocus()
    } else {
      editor.value?.setEditable(false)
    }
  })

  const toggleToc = () => {
    tocVisible.value = !tocVisible.value
  }

  // 组件卸载时销毁编辑器和清理定时器
  onBeforeUnmount(() => {
    editor.value?.destroy()
    if (editModeFocusTimer) {
      clearTimeout(editModeFocusTimer)
      editModeFocusTimer = null
    }
  })

  return { editor, tocVisible, tocItems, toggleToc, createEditor, updateTocItems }
}
