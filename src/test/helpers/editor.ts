import { Editor } from '@tiptap/vue-3'
import { getMarkdownExtensions, getRichTextExtensions } from '../../config/editorExtensions'
import { ContentType } from '../../types'

export interface TestEditorOptions {
  content?: string
  contentType?: ContentType
  editable?: boolean
}

export interface TestEditorHandle {
  editor: Editor
  element: HTMLElement
  destroy: () => void
}

/** 使用项目真实扩展创建 TipTap 编辑器，供编辑操作回归测试使用 */
export async function createTestEditor(options: TestEditorOptions = {}): Promise<TestEditorHandle> {
  const element = document.createElement('div')
  document.body.appendChild(element)

  const contentType = options.contentType ?? ContentType.Html
  const extensions =
    contentType === ContentType.Markdown
      ? await getMarkdownExtensions()
      : await getRichTextExtensions()

  const editor = new Editor({
    element,
    extensions,
    content: options.content ?? '<p>ENote 编辑器测试</p>',
    editable: options.editable ?? true,
  })

  return {
    editor,
    element,
    destroy: () => {
      editor.destroy()
      element.remove()
    },
  }
}

/** 将光标选区设置到指定 paragraph 内的文本范围 */
export function selectText(editor: Editor, from = 1, to = 5) {
  editor.commands.setTextSelection({ from, to })
}

/** 以索引方式访问 TipTap 扩展 storage，绕开未声明的扩展类型 */
export function editorStorage(editor: Editor): Record<string, unknown> {
  return editor.storage as unknown as Record<string, unknown>
}
