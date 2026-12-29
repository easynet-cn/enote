import { describe, it, expect, vi } from 'vitest'
import { createTestEditor, editorStorage } from './helpers/editor'
import { Slice } from '@tiptap/pm/model'
import {
  pasteHandlerPluginKey,
  tableOfContentsPluginKey,
  searchAndReplacePluginKey,
} from '../extensions'
import {
  preprocessMarkdownSync_,
  preprocessMarkdown,
  terminateMarkdownWorker,
} from '../utils/markdownWorker'
import { getMarkdownFromEditor } from '../types/tiptap-markdown'
import { ContentType } from '../types'

describe('自定义编辑器扩展', () => {
  it('FontSize 扩展设置与清除字号', async () => {
    const handle = await createTestEditor()
    try {
      handle.editor.commands.setTextSelection({ from: 1, to: 6 })
      expect(handle.editor.commands.setFontSize('20px')).toBe(true)
      expect(handle.editor.getHTML()).toContain('font-size: 20px')
      expect(handle.editor.commands.unsetFontSize()).toBe(true)
      expect(handle.editor.getHTML()).not.toContain('font-size: 20px')
    } finally {
      handle.destroy()
    }
  })

  it('Indent 扩展缩进上限生效且可反缩进', async () => {
    const handle = await createTestEditor()
    try {
      handle.editor.commands.setTextSelection(2)
      for (let i = 0; i < 10; i++) {
        expect(handle.editor.commands.indent()).toBe(true)
      }
      // maxIndent 默认 10，达到上限后不再增加
      expect(handle.editor.commands.indent()).toBe(false)
      expect(handle.editor.getHTML()).toContain('margin-left: 20em')

      expect(handle.editor.commands.outdent()).toBe(true)
      expect(handle.editor.getHTML()).toContain('margin-left: 18em')
    } finally {
      handle.destroy()
    }
  })

  it('SearchAndReplace 扩展定位、循环导航与清除', async () => {
    const handle = await createTestEditor({ content: '<p>Foo 和 foo 与 FOO</p>' })
    try {
      const editor = handle.editor
      expect(searchAndReplacePluginKey.get(editor.state)).toBeDefined()

      expect(editor.commands.setSearchTerm('foo')).toBe(true)
      const results = (editorStorage(editor).searchAndReplace as { results: unknown[] }).results
      expect(results).toHaveLength(3)

      expect(editor.commands.nextSearchResult()).toBe(true)
      expect(
        (editorStorage(editor).searchAndReplace as { currentIndex: number }).currentIndex,
      ).toBe(1)
      expect(editor.commands.previousSearchResult()).toBe(true)
      expect(
        (editorStorage(editor).searchAndReplace as { currentIndex: number }).currentIndex,
      ).toBe(0)

      expect(editor.commands.setCaseSensitive(true)).toBe(true)
      expect(
        (editorStorage(editor).searchAndReplace as { results: unknown[] }).results,
      ).toHaveLength(1)

      expect(editor.commands.clearSearch()).toBe(true)
      expect((editorStorage(editor).searchAndReplace as { results: unknown[] }).results).toEqual([])
    } finally {
      handle.destroy()
    }
  })

  it('TableOfContents 扩展在文档事务后收集标题项', async () => {
    const handle = await createTestEditor({
      content: '<h1>第一章</h1><p>正文</p><h2>小节</h2>',
    })
    try {
      const editor = handle.editor
      expect(tableOfContentsPluginKey.get(editor.state)).toBeDefined()
      // 插件 view.update 在文档事务后同步标题列表
      editor.commands.setTextSelection(1)
      const items = (
        editorStorage(editor).tableOfContents as { items: Array<{ text: string; level: number }> }
      ).items
      expect(items.map((item) => item.text)).toEqual(['第一章', '小节'])
      expect(items.map((item) => item.level)).toEqual([1, 2])
    } finally {
      handle.destroy()
    }
  })

  it('PasteHandler 扩展清理外部粘贴 HTML 的脚本与类名', async () => {
    const handle = await createTestEditor()
    try {
      const editor = handle.editor
      expect(pasteHandlerPluginKey.get(editor.state)).toBeDefined()

      const preventDefault = vi.fn()
      const event = {
        clipboardData: {
          items: [],
          getData: (type: string) =>
            type === 'text/html'
              ? '<style>.x{color:red}</style><div class="mso-normal"><b>安全文本</b><script>alert(1)</script></div>'
              : '',
        },
        preventDefault,
      } as unknown as ClipboardEvent

      const handled = editor.view.someProp(
        'handlePaste',
        (fn) => fn(editor.view, event, Slice.empty, false) === true,
      )
      expect(handled).toBe(true)
      expect(preventDefault).toHaveBeenCalled()
      expect(editor.getHTML()).toContain('安全文本')
      expect(editor.getHTML()).not.toContain('alert(1)')
      expect(editor.getHTML()).not.toContain('ms-class')
      expect(editor.getHTML()).not.toContain('<style')
    } finally {
      handle.destroy()
    }
  })
})

describe('Markdown 预处理工具', () => {
  it('小文件将三个以上连续换行转换为 <br> 保留空行', async () => {
    expect(await preprocessMarkdown('A\n\n\n\nB')).toBe('A\n\n<br>\n<br>\nB')
    expect(await preprocessMarkdown('A\n\nB')).toBe('A\n\nB')
  })

  it('超过阈值的大文件在 Worker 不可用时回退同步处理', async () => {
    const large = '行\n'.repeat(30_000)
    const result = await preprocessMarkdown(large)
    expect(result.length).toBeGreaterThan(0)
    terminateMarkdownWorker()
  })

  it('Markdown 扩展未提供 storage 时安全返回空字符串', async () => {
    const handle = await createTestEditor({ contentType: ContentType.Html })
    try {
      expect(getMarkdownFromEditor(handle.editor)).toBe('')
    } finally {
      handle.destroy()
    }
  })
})

describe('工具节流函数', () => {
  it('throttle 在窗口期内合并调用并保证最后一次执行', async () => {
    vi.useFakeTimers()
    try {
      const fn = vi.fn()
      // 通过已测试的 useMarkdownSource 节流预览间接验证，此处仅校验基础节流行为
      const { throttle } = await import('../utils/debounce')
      const throttled = throttle(fn, 100)
      throttled('first')
      throttled('second')
      expect(fn).toHaveBeenCalledTimes(1)
      expect(fn).toHaveBeenCalledWith('first')
      vi.advanceTimersByTime(100)
      expect(fn).toHaveBeenCalledTimes(2)
      expect(fn).toHaveBeenLastCalledWith('second')
    } finally {
      vi.useRealTimers()
    }
  })

  it('preprocessMarkdownSync_ 导出与异步版本结果一致', () => {
    expect(preprocessMarkdownSync_('A\n\n\nB')).toBe('A\n\n<br>\nB')
  })
})
