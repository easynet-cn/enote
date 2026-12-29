import { describe, it, expect, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import TiptapToolbar from '../components/TiptapToolbar.vue'
import i18n from '../i18n'
import { ContentType, MarkdownLayout } from '../types'
import { createTestEditor, selectText } from './helpers/editor'

function buttonByLabel(wrapper: ReturnType<typeof mount>, key: string) {
  const label = i18n.global.t(key)
  return wrapper.find(`button[aria-label="${label}"]`)
}

describe('TiptapToolbar 工具栏交互', () => {
  it('新建笔记显示内容类型下拉并可切换为 Markdown', async () => {
    const handle = await createTestEditor()
    try {
      const wrapper = mount(TiptapToolbar, {
        global: { plugins: [i18n] },
        props: {
          editor: handle.editor,
          isNewNote: true,
          contentType: ContentType.Html,
          editMode: true,
        },
      })

      const select = wrapper.find('select')
      expect(select.exists()).toBe(true)
      await select.setValue(String(ContentType.Markdown))
      expect(wrapper.emitted('update:content-type')).toEqual([[ContentType.Markdown]])

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })

  it('已保存 Markdown 笔记显示模式徽标与 Markdown 工具栏，只读态禁用编辑按钮', async () => {
    const handle = await createTestEditor({ contentType: ContentType.Markdown })
    try {
      const wrapper = mount(TiptapToolbar, {
        global: { plugins: [i18n] },
        props: {
          editor: handle.editor,
          contentType: ContentType.Markdown,
          isNewNote: false,
          editMode: false,
          markdownLayout: MarkdownLayout.None,
        },
      })

      expect(wrapper.find('select').exists()).toBe(false)
      expect(wrapper.text()).toContain(i18n.global.t('editor.contentType.markdown'))
      expect(
        buttonByLabel(wrapper, 'editor.toolbarTooltip.markdownSource').attributes('disabled'),
      ).toBeDefined()
      expect(
        buttonByLabel(wrapper, 'editor.toolbarTooltip.verticalLayout').attributes('disabled'),
      ).toBeDefined()
      expect(buttonByLabel(wrapper, 'editor.toolbarTooltip.edit').exists()).toBe(true)

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })

  it('Markdown 编辑态点击源码切换与布局按钮发出正确事件', async () => {
    const handle = await createTestEditor({ contentType: ContentType.Markdown })
    try {
      const wrapper = mount(TiptapToolbar, {
        global: { plugins: [i18n] },
        props: {
          editor: handle.editor,
          contentType: ContentType.Markdown,
          editMode: true,
          markdownLayout: MarkdownLayout.None,
        },
      })

      await buttonByLabel(wrapper, 'editor.toolbarTooltip.markdownSource').trigger('click')
      expect(wrapper.emitted('toggle-source-mode')).toHaveLength(1)

      await buttonByLabel(wrapper, 'editor.toolbarTooltip.verticalLayout').trigger('click')
      expect(wrapper.emitted('update:markdown-layout')?.[0]).toEqual([MarkdownLayout.Vertical])

      await wrapper.setProps({ markdownLayout: MarkdownLayout.Vertical })
      await buttonByLabel(wrapper, 'editor.toolbarTooltip.verticalLayout').trigger('click')
      expect(wrapper.emitted('update:markdown-layout')?.[1]).toEqual([MarkdownLayout.None])

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })

  it('富文本只读态禁用所有格式按钮，编辑态点击加粗与撤销真正修改文档', async () => {
    const handle = await createTestEditor()
    try {
      const wrapper = mount(TiptapToolbar, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, editMode: false },
      })

      const bold = buttonByLabel(wrapper, 'editor.toolbarTooltip.bold')
      expect(bold.attributes('disabled')).toBeDefined()
      expect(buttonByLabel(wrapper, 'editor.toolbarTooltip.edit').exists()).toBe(true)

      await wrapper.setProps({ editMode: true })
      selectText(handle.editor, 1, 6)
      const boldEnabled = buttonByLabel(wrapper, 'editor.toolbarTooltip.bold')
      expect(boldEnabled.attributes('disabled')).toBeUndefined()
      await boldEnabled.trigger('click')
      expect(handle.editor.getHTML()).toContain('<strong>ENote</strong>')
      // 工具栏 active 依赖 selectionUpdate 触发的响应式刷新
      handle.editor.commands.setTextSelection({ from: 1, to: 6 })
      await vi.waitFor(() =>
        expect(buttonByLabel(wrapper, 'editor.toolbarTooltip.bold').classes()).toContain('active'),
      )

      await buttonByLabel(wrapper, 'editor.toolbarTooltip.undo').trigger('click')
      expect(handle.editor.getHTML()).not.toContain('<strong>')

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })

  it('右侧操作按钮按编辑态切换并透传全部事件', async () => {
    const handle = await createTestEditor()
    try {
      const wrapper = mount(TiptapToolbar, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, editMode: false },
      })

      await buttonByLabel(wrapper, 'editor.toolbarTooltip.edit').trigger('click')
      expect(wrapper.emitted('edit')).toHaveLength(1)

      await wrapper.setProps({ editMode: true })
      const events: Array<[string, string]> = [
        ['editor.toolbarTooltip.save', 'save'],
        ['editor.toolbarTooltip.finish', 'finish'],
        ['editor.toolbarTooltip.cancel', 'cancel'],
        ['editor.toolbarTooltip.settings', 'settings'],
        ['editor.toolbarTooltip.print', 'print'],
        ['editor.toolbarTooltip.export', 'export'],
        ['editor.toolbarTooltip.history', 'history'],
        ['editor.toolbarTooltip.saveAsTemplate', 'saveAsTemplate'],
      ]
      for (const [key, event] of events) {
        await buttonByLabel(wrapper, key).trigger('click')
        expect(wrapper.emitted(event), `事件 ${event}`).toHaveLength(1)
      }

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })

  it('selectionUpdate 同步字体内与对齐等工具栏状态', async () => {
    const handle = await createTestEditor()
    try {
      const wrapper = mount(TiptapToolbar, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, editMode: true },
      })

      selectText(handle.editor, 1, 6)
      handle.editor.commands.toggleBold()
      handle.editor.commands.setTextAlign('center')
      await vi.waitFor(() => {
        expect(buttonByLabel(wrapper, 'editor.toolbarTooltip.bold').classes()).toContain('active')
        expect(buttonByLabel(wrapper, 'editor.toolbarTooltip.alignCenter').classes()).toContain(
          'active',
        )
      })

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })
})
