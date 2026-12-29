import { describe, it, expect, vi } from 'vitest'
import { defineComponent, h, ref, shallowRef } from 'vue'
import { mount } from '@vue/test-utils'
import { useMarkdownSource } from '../composables/useMarkdownSource'
import MarkdownToolbar from '../components/toolbar/MarkdownToolbar.vue'
import MarkdownSplitEditor from '../components/MarkdownSplitEditor.vue'
import i18n from '../i18n'
import { ContentType, MarkdownLayout } from '../types'
import type { ShowNote } from '../types'
import type { Editor } from '@tiptap/vue-3'
import { createTestEditor } from './helpers/editor'

function makeNote(
  contentType: ContentType = ContentType.Markdown,
  content = '# 标题\n\n正文',
): ShowNote {
  return {
    id: '1001',
    notebookId: 'nb-1',
    title: 'Markdown 笔记',
    content,
    contentType,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
  }
}

function mountSource(options: {
  contentType?: ContentType
  content?: string
  onContentChange?: (content: string) => void
}) {
  const contentType = options.contentType ?? ContentType.Markdown
  const activeNote = ref<ShowNote>(makeNote(contentType, options.content))
  const editor = shallowRef<Editor | undefined>(undefined)
  const onContentChange = options.onContentChange ?? vi.fn()

  let instance!: ReturnType<typeof useMarkdownSource>
  const Host = defineComponent({
    setup() {
      instance = useMarkdownSource({ editor, activeNote, onContentChange })
      return () => h('div')
    },
  })
  const wrapper = mount(Host, { global: { plugins: [i18n] } })
  return { instance, activeNote, editor, onContentChange, unmount: () => wrapper.unmount() }
}

describe('useMarkdownSource 源码与分栏预览', () => {
  it('切入源码模式导出 Markdown，切回预览模式写回编辑器', async () => {
    const handle = await createTestEditor({
      contentType: ContentType.Markdown,
      content: '# 标题\n\n正文内容',
    })
    try {
      const { instance, editor, unmount } = mountSource({})
      editor.value = handle.editor

      expect(instance.sourceMode.value).toBe(false)
      expect(instance.markdownLayout.value).toBe(MarkdownLayout.None)

      instance.toggleSourceMode()
      expect(instance.sourceMode.value).toBe(true)
      expect(instance.markdownSource.value).toContain('正文内容')

      instance.handleMarkdownSourceUpdate('## 新标题\n\n更新后的内容')
      instance.toggleSourceMode()
      expect(instance.sourceMode.value).toBe(false)
      expect(handle.editor.getHTML()).toContain('新标题')
      expect(handle.editor.getHTML()).toContain('更新后的内容')

      unmount()
    } finally {
      handle.destroy()
    }
  })

  it('切换分栏布局时同步源码，reset 恢复初始状态', async () => {
    const handle = await createTestEditor({
      contentType: ContentType.Markdown,
      content: '# 分栏测试',
    })
    try {
      const { instance, editor, unmount } = mountSource({})
      editor.value = handle.editor

      instance.handleMarkdownLayoutChange(MarkdownLayout.Vertical)
      expect(instance.markdownLayout.value).toBe(MarkdownLayout.Vertical)
      expect(instance.markdownSource.value).toContain('分栏测试')

      instance.handleMarkdownLayoutChange(MarkdownLayout.Horizontal)
      expect(instance.markdownLayout.value).toBe(MarkdownLayout.Horizontal)

      instance.sourceMode.value = true
      instance.reset()
      expect(instance.sourceMode.value).toBe(false)
      expect(instance.markdownLayout.value).toBe(MarkdownLayout.None)

      unmount()
    } finally {
      handle.destroy()
    }
  })

  it('Markdown 分栏下源码变更节流刷新预览', async () => {
    const handle = await createTestEditor({
      contentType: ContentType.Markdown,
      content: '# 旧内容',
    })
    try {
      const onContentChange = vi.fn()
      const { instance, editor, unmount } = mountSource({ onContentChange })
      editor.value = handle.editor
      instance.handleMarkdownLayoutChange(MarkdownLayout.Horizontal)

      instance.handleMarkdownSourceUpdate('## 新内容\n\n预览刷新')
      expect(onContentChange).toHaveBeenCalledWith('## 新内容\n\n预览刷新')

      await vi.waitFor(() => expect(handle.editor.getHTML()).toContain('预览刷新'), {
        timeout: 1000,
      })

      unmount()
    } finally {
      handle.destroy()
    }
  })

  it('富文本笔记源码编辑写回 HTML', async () => {
    const handle = await createTestEditor({
      contentType: ContentType.Html,
      content: '<p>原内容</p>',
    })
    try {
      const onContentChange = vi.fn()
      const { instance, editor, unmount } = mountSource({
        contentType: ContentType.Html,
        onContentChange,
      })
      editor.value = handle.editor

      instance.handleMarkdownSourceUpdate('<p>新富文本</p>')
      expect(handle.editor.getHTML()).toContain('新富文本')
      expect(onContentChange).toHaveBeenCalledWith(handle.editor.getHTML())

      unmount()
    } finally {
      handle.destroy()
    }
  })
})

describe('MarkdownToolbar 与 MarkdownSplitEditor', () => {
  it('只读态禁用按钮，编辑态点击发出源码/布局事件', async () => {
    const wrapper = mount(MarkdownToolbar, {
      global: { plugins: [i18n] },
      props: {
        sourceMode: false,
        markdownLayout: MarkdownLayout.None,
        editMode: false,
      },
    })

    const buttons = wrapper.findAll('button.toolbar-btn')
    expect(buttons).toHaveLength(3)
    buttons.forEach((btn) => expect(btn.attributes('disabled')).toBeDefined())

    await wrapper.setProps({ editMode: true })
    await buttons[0].trigger('click')
    expect(wrapper.emitted('toggle-source-mode')).toHaveLength(1)
    await buttons[1].trigger('click')
    expect(wrapper.emitted('update:markdown-layout')?.[0]).toEqual([MarkdownLayout.Vertical])
    await buttons[2].trigger('click')
    expect(wrapper.emitted('update:markdown-layout')?.[1]).toEqual([MarkdownLayout.Horizontal])

    await wrapper.setProps({ markdownLayout: MarkdownLayout.Vertical })
    await buttons[1].trigger('click')
    expect(wrapper.emitted('update:markdown-layout')?.[2]).toEqual([MarkdownLayout.None])

    wrapper.unmount()
  })

  it('分栏编辑器渲染源码、发出更新并按布局设置面板尺寸', async () => {
    const wrapper = mount(MarkdownSplitEditor, {
      global: { plugins: [i18n] },
      props: {
        layout: MarkdownLayout.Vertical,
        source: '# Markdown 源码',
      },
    })

    const textarea = wrapper.find('textarea')
    expect(textarea.exists()).toBe(true)
    expect((textarea.element as HTMLTextAreaElement).value).toBe('# Markdown 源码')

    await textarea.setValue('## 修改后的源码')
    expect(wrapper.emitted('update:source')?.[0]).toEqual(['## 修改后的源码'])

    const panel = wrapper.find('.source-panel')
    expect(panel.attributes('style')).toContain('height: 50%')

    await wrapper.setProps({ layout: MarkdownLayout.Horizontal })
    expect(panel.attributes('style')).toContain('width: 50%')

    wrapper.unmount()
  })
})
