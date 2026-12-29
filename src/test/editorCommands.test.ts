import { describe, it, expect } from 'vitest'
import { createTestEditor, selectText, type TestEditorOptions } from './helpers/editor'
import { getMarkdownFromEditor } from '../types/tiptap-markdown'
import { ContentType } from '../types'
import type { Editor } from '@tiptap/vue-3'

async function withEditor<T>(
  fn: (editor: Editor) => T | Promise<T>,
  options: TestEditorOptions = {},
): Promise<T> {
  const handle = await createTestEditor(options)
  try {
    return await fn(handle.editor)
  } finally {
    handle.destroy()
  }
}

describe('编辑器核心命令矩阵', () => {
  describe('文字样式', () => {
    it('加粗可切换并反映在 isActive 与 HTML', async () => {
      await withEditor((editor) => {
        selectText(editor, 1, 6)
        expect(editor.commands.toggleBold()).toBe(true)
        expect(editor.isActive('bold')).toBe(true)
        expect(editor.getHTML()).toContain('<strong>ENote</strong>')
        expect(editor.commands.toggleBold()).toBe(true)
        expect(editor.isActive('bold')).toBe(false)
      })
    })

    it('斜体、下划线、删除线、行内代码均可切换', async () => {
      await withEditor((editor) => {
        selectText(editor, 1, 6)
        expect(editor.commands.toggleItalic()).toBe(true)
        expect(editor.isActive('italic')).toBe(true)
        expect(editor.commands.toggleUnderline()).toBe(true)
        expect(editor.isActive('underline')).toBe(true)
        expect(editor.commands.toggleStrike()).toBe(true)
        expect(editor.isActive('strike')).toBe(true)
        expect(editor.isActive('strike')).toBe(true)
        expect(editor.commands.toggleCode()).toBe(true)
        expect(editor.isActive('code')).toBe(true)
        expect(editor.getHTML()).toContain('<code>ENote</code>')
      })
    })

    it('上标与下标可分别开启与关闭', async () => {
      await withEditor((editor) => {
        selectText(editor, 1, 6)
        expect(editor.commands.toggleSuperscript()).toBe(true)
        expect(editor.isActive('superscript')).toBe(true)
        expect(editor.commands.toggleSuperscript()).toBe(true)
        expect(editor.isActive('superscript')).toBe(false)
        expect(editor.commands.toggleSubscript()).toBe(true)
        expect(editor.isActive('subscript')).toBe(true)
        expect(editor.getHTML()).toContain('<sub>ENote</sub>')
      })
    })
  })

  describe('标题与字体', () => {
    it('标题层级 1-6 与正文段落切换', async () => {
      await withEditor((editor) => {
        for (let level = 1; level <= 6; level++) {
          editor.commands.setTextSelection(2)
          expect(editor.commands.toggleHeading({ level: level as 1 | 2 | 3 | 4 | 5 | 6 })).toBe(
            true,
          )
          expect(editor.isActive('heading', { level })).toBe(true)
        }
        expect(editor.commands.setParagraph()).toBe(true)
        expect(editor.isActive('paragraph')).toBe(true)
      })
    })

    it('字体、字号、文字颜色与高亮颜色可设置并清除', async () => {
      await withEditor((editor) => {
        selectText(editor, 1, 6)
        expect(editor.commands.setFontFamily('Arial')).toBe(true)
        expect(editor.getAttributes('textStyle').fontFamily).toBe('Arial')
        expect(editor.commands.setFontSize('18px')).toBe(true)
        expect(editor.getAttributes('textStyle').fontSize).toBe('18px')
        expect(editor.commands.setColor('#ff0000')).toBe(true)
        expect(editor.getAttributes('textStyle').color).toBe('#ff0000')
        expect(editor.commands.toggleHighlight({ color: '#ffff00' })).toBe(true)
        expect(editor.getAttributes('highlight').color).toBe('#ffff00')

        expect(editor.commands.unsetFontSize()).toBe(true)
        expect(editor.getAttributes('textStyle').fontSize).toBeFalsy()
        expect(editor.commands.unsetFontFamily()).toBe(true)
        expect(editor.getAttributes('textStyle').fontFamily).toBeFalsy()
      })
    })
  })

  describe('排版与块级操作', () => {
    it('四种对齐方式均生效', async () => {
      await withEditor((editor) => {
        for (const align of ['left', 'center', 'right', 'justify'] as const) {
          expect(editor.commands.setTextAlign(align)).toBe(true)
          expect(editor.isActive({ textAlign: align })).toBe(true)
        }
      })
    })

    it('无序列表、有序列表与任务列表可切换', async () => {
      await withEditor((editor) => {
        expect(editor.commands.toggleBulletList()).toBe(true)
        expect(editor.isActive('bulletList')).toBe(true)
        expect(editor.commands.toggleOrderedList()).toBe(true)
        expect(editor.isActive('orderedList')).toBe(true)
        expect(editor.commands.toggleTaskList()).toBe(true)
        expect(editor.isActive('taskList')).toBe(true)
        expect(editor.getHTML()).toContain('data-type="taskItem"')
      })
    })

    it('缩进与反缩进修改节点属性且不越界', async () => {
      await withEditor((editor) => {
        editor.commands.setTextSelection(2)
        expect(editor.commands.indent()).toBe(true)
        expect(editor.getHTML()).toContain('margin-left: 2em')
        expect(editor.commands.outdent()).toBe(true)
        expect(editor.getHTML()).not.toContain('margin-left: 2em')
        expect(editor.commands.outdent()).toBe(false)
      })
    })

    it('引用、代码块、分割线与清除格式生效', async () => {
      await withEditor((editor) => {
        expect(editor.commands.toggleBlockquote()).toBe(true)
        expect(editor.isActive('blockquote')).toBe(true)
        expect(editor.commands.toggleBlockquote()).toBe(true)

        expect(editor.commands.toggleCodeBlock()).toBe(true)
        expect(editor.isActive('codeBlock')).toBe(true)
        expect(editor.commands.toggleCodeBlock()).toBe(true)

        expect(editor.commands.setHorizontalRule()).toBe(true)
        expect(editor.getHTML()).toContain('<hr')
      })
    })

    it('清除格式移除块节点与所有标记', async () => {
      await withEditor((editor) => {
        expect(editor.commands.toggleBold()).toBe(true)
        expect(editor.commands.toggleBlockquote()).toBe(true)
        selectText(editor, 1, 6)
        expect(editor.chain().focus().clearNodes().unsetAllMarks().run()).toBe(true)
        expect(editor.getHTML()).not.toContain('<blockquote>')
        expect(editor.getHTML()).not.toContain('<strong>')
      })
    })
  })

  describe('表格、链接与图片', () => {
    it('表格可插入、增删行列与删除', async () => {
      await withEditor((editor) => {
        expect(editor.commands.insertTable({ rows: 3, cols: 3, withHeaderRow: true })).toBe(true)
        expect(editor.isActive('table')).toBe(true)
        expect(editor.getHTML()).toContain('<th')
        expect(editor.commands.addColumnAfter()).toBe(true)
        expect(editor.commands.addRowAfter()).toBe(true)
        expect(editor.commands.deleteTable()).toBe(true)
        expect(editor.isActive('table')).toBe(false)
      })
    })

    it('链接可设置与移除', async () => {
      await withEditor((editor) => {
        selectText(editor, 1, 6)
        expect(editor.commands.setLink({ href: 'https://example.com' })).toBe(true)
        expect(editor.isActive('link', { href: 'https://example.com' })).toBe(true)
        expect(editor.getHTML()).toContain('href="https://example.com"')
        expect(editor.commands.unsetLink()).toBe(true)
        expect(editor.isActive('link')).toBe(false)
      })
    })

    it('图片可插入（含 base64）', async () => {
      await withEditor((editor) => {
        expect(editor.commands.setImage({ src: 'data:image/png;base64,iVBORw0KGgo=' })).toBe(true)
        expect(editor.getHTML()).toContain('data:image/png;base64,iVBORw0KGgo=')
      })
    })
  })

  describe('历史与 Markdown 往返', () => {
    it('撤销与重做可恢复编辑内容', async () => {
      await withEditor((editor) => {
        const original = editor.getHTML()
        selectText(editor, 1, 6)
        editor.commands.toggleBold()
        expect(editor.getHTML()).not.toBe(original)
        expect(editor.commands.undo()).toBe(true)
        expect(editor.getHTML()).toBe(original)
        expect(editor.commands.redo()).toBe(true)
        expect(editor.getHTML()).toContain('<strong>ENote</strong>')
      })
    })

    it('Markdown 模式读取与写入可往返转换', async () => {
      await withEditor(
        (editor) => {
          const markdown = getMarkdownFromEditor(editor)
          expect(markdown).toContain('Markdown 正文')
          expect(editor.commands.setContent('## 二级标题\n\n- 项目一\n- 项目二')).toBe(true)
          expect(getMarkdownFromEditor(editor)).toContain('## 二级标题')
          expect(getMarkdownFromEditor(editor)).toContain('- 项目一')
        },
        { contentType: ContentType.Markdown, content: '# 标题\n\nMarkdown 正文' },
      )
    })
  })
})
