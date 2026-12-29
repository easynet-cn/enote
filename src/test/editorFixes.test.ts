import { describe, it, expect, vi } from 'vitest'
import { nextTick } from 'vue'
import { mount } from '@vue/test-utils'
import TiptapToolbar from '../components/TiptapToolbar.vue'
import MarkdownSplitEditor from '../components/MarkdownSplitEditor.vue'
import SearchReplaceDialog from '../components/toolbar/SearchReplaceDialog.vue'
import i18n from '../i18n'
import { MarkdownLayout } from '../types'
import { createTestEditor, editorStorage, selectText } from './helpers/editor'

function buttonByLabel(wrapper: ReturnType<typeof mount>, key: string) {
  const label = i18n.global.t(key)
  return wrapper.find(`button[aria-label="${label}"]`)
}

describe('编辑器缺陷回归：扩展注册与 i18n', () => {
  it('创建编辑器无重复扩展告警，且 link/underline 命令可用', async () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {})
    try {
      const handle = await createTestEditor({ content: '<p>ENote 文档</p>' })
      try {
        const duplicates = warn.mock.calls.filter((args) =>
          String(args[0]).includes('Duplicate extension names'),
        )
        expect(duplicates).toHaveLength(0)

        selectText(handle.editor, 1, 5)
        expect(handle.editor.commands.setLink({ href: 'https://enote.example.com' })).toBe(true)
        expect(handle.editor.getHTML()).toContain('href="https://enote.example.com"')
        expect(handle.editor.commands.toggleUnderline()).toBe(true)
        expect(handle.editor.isActive('underline')).toBe(true)
      } finally {
        handle.destroy()
      }
    } finally {
      warn.mockRestore()
    }
  })

  it('Markdown 分栏面板显示已本地化的源码与预览标题', () => {
    const warn = vi.spyOn(console, 'warn').mockImplementation(() => {})
    try {
      const wrapper = mount(MarkdownSplitEditor, {
        global: { plugins: [i18n] },
        props: { layout: MarkdownLayout.Vertical, source: '# 标题' },
      })

      expect(wrapper.findAll('.panel-header').map((header) => header.text())).toEqual([
        i18n.global.t('editor.markdownEditor.source'),
        i18n.global.t('editor.markdownEditor.preview'),
      ])
      expect(wrapper.find('textarea').attributes('placeholder')).toBe(
        i18n.global.t('editor.markdownEditor.sourcePlaceholder'),
      )
      expect(warn.mock.calls.some((args) => String(args[0]).includes('[intlify]'))).toBe(false)
      wrapper.unmount()
    } finally {
      warn.mockRestore()
    }
  })
})

describe('编辑器缺陷回归：查找替换事务', () => {
  it('逐个替换与全部替换均不再抛出 mismatched transaction', async () => {
    const handle = await createTestEditor({ content: '<p>foo bar foo</p>' })
    try {
      expect(handle.editor.commands.setSearchTerm('foo')).toBe(true)
      expect(handle.editor.commands.setReplaceTerm('baz')).toBe(true)
      // setSearchTerm 定位第 1 项，nextSearchResult 切换到第 2 项
      expect(handle.editor.commands.nextSearchResult()).toBe(true)
      expect(handle.editor.commands.replaceCurrentResult()).toBe(true)
      expect(handle.editor.getHTML()).toContain('foo bar baz')

      expect(handle.editor.commands.replaceAllResults()).toBe(true)
      expect(handle.editor.getHTML()).toContain('baz bar baz')
      expect(handle.editor.commands.clearSearch()).toBe(true)
      expect(
        (editorStorage(handle.editor).searchAndReplace as { results: unknown[] }).results,
      ).toEqual([])
    } finally {
      handle.destroy()
    }
  })

  it('通过查找替换弹窗点击替换与全部替换正常工作', async () => {
    const handle = await createTestEditor({ content: '<p>Foo 和 foo</p>' })
    try {
      const wrapper = mount(SearchReplaceDialog, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, modelValue: true },
      })
      const inputs = wrapper.findAll('input[type="text"]')
      await inputs[0].setValue('foo')
      await inputs[1].setValue('bar')
      // 默认不区分大小写，当前项为第 1 处（Foo）
      await wrapper.findAll('.dialog-footer button')[2]?.trigger('click')
      expect(handle.editor.getHTML()).toContain('bar 和 foo')

      await wrapper.setProps({ modelValue: false })
      await wrapper.setProps({ modelValue: true })
      await inputs[0].setValue('foo')
      await inputs[1].setValue('Baz')
      await wrapper.findAll('.dialog-footer button')[3]?.trigger('click')
      expect(handle.editor.getHTML()).toContain('bar 和 Baz')
      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })
})

describe('编辑器缺陷回归：初始目录与工具栏激活态', () => {
  it('编辑器创建完成时目录扩展已同步标题', async () => {
    const handle = await createTestEditor({ content: '<h1>第一章</h1><h2>小节</h2>' })
    try {
      const items = (
        editorStorage(handle.editor).tableOfContents as {
          items: Array<{ text: string; level: number }>
        }
      ).items
      expect(items.map((item) => item.text)).toEqual(['第一章', '小节'])
      expect(items.map((item) => item.level)).toEqual([1, 2])
    } finally {
      handle.destroy()
    }
  })

  it('工具栏激活态随选区与格式事务即时更新', async () => {
    const handle = await createTestEditor({ content: '<p><strong>Bold</strong> plain</p>' })
    try {
      const wrapper = mount(TiptapToolbar, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, editMode: true },
      })
      const bold = buttonByLabel(wrapper, 'editor.toolbarTooltip.bold')
      const underline = buttonByLabel(wrapper, 'editor.toolbarTooltip.underline')

      selectText(handle.editor, 1, 5)
      await nextTick()
      expect(bold.classes()).toContain('active')

      selectText(handle.editor, 7, 11)
      await nextTick()
      expect(bold.classes()).not.toContain('active')

      handle.editor.commands.toggleUnderline()
      await nextTick()
      expect(underline.classes()).toContain('active')

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })
})
