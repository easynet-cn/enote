import { describe, it, expect, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import LinkDialog from '../components/toolbar/LinkDialog.vue'
import ImageDialog from '../components/toolbar/ImageDialog.vue'
import SearchReplaceDialog from '../components/toolbar/SearchReplaceDialog.vue'
import EditorSettingsDialog from '../components/EditorSettingsDialog.vue'
import NoteEditor from '../components/NoteEditor.vue'
import i18n from '../i18n'
import { ContentType, McpAccess } from '../types'
import type { ShowNote } from '../types'
import { createTestEditor, editorStorage, selectText } from './helpers/editor'

function makeNote(overrides: Partial<ShowNote> = {}): ShowNote {
  return {
    id: '1001',
    notebookId: 'nb-1',
    title: '弹窗测试笔记',
    content: '<p>ENote 编辑器</p>',
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
    ...overrides,
  }
}

function buttonByLabel(wrapper: ReturnType<typeof mount>, key: string) {
  return wrapper.find(`button[aria-label="${i18n.global.t(key)}"]`)
}

function buttonByText(wrapper: ReturnType<typeof mount>, key: string) {
  const text = i18n.global.t(key)
  const btn = wrapper.findAll('button').find((b) => b.text().trim() === text)
  if (!btn) throw new Error(`未找到文本为 ${text} 的按钮`)
  return btn
}

describe('链接与图片弹窗', () => {
  it('打开链接弹窗回填已有地址，确认后插入新链接', async () => {
    const handle = await createTestEditor()
    try {
      selectText(handle.editor, 1, 6)
      handle.editor.commands.setLink({ href: 'https://old.example.com' })

      const wrapper = mount(LinkDialog, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, modelValue: false },
      })
      await wrapper.setProps({ modelValue: true })
      const input = wrapper.find('input[type="text"]')
      expect((input.element as HTMLInputElement).value).toBe('https://old.example.com')

      await input.setValue('https://enote.example.com')
      await buttonByText(wrapper, 'common.confirm').trigger('click')

      expect(handle.editor.getHTML()).toContain('https://enote.example.com')
      expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([false])
      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })

  it('图片弹窗输入地址后插入图片节点', async () => {
    const handle = await createTestEditor()
    try {
      const wrapper = mount(ImageDialog, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, modelValue: true },
      })

      await wrapper.find('input[type="text"]').setValue('https://example.com/a.png')
      await buttonByText(wrapper, 'common.confirm').trigger('click')

      expect(handle.editor.getHTML()).toContain('https://example.com/a.png')
      expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([false])
      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })
})

describe('查找替换弹窗', () => {
  it('设置查找词定位结果、切换大小写并关闭时清除搜索状态', async () => {
    const handle = await createTestEditor({ content: '<p>Foo 和 foo</p>' })
    try {
      const wrapper = mount(SearchReplaceDialog, {
        global: { plugins: [i18n] },
        props: { editor: handle.editor, modelValue: true },
      })

      const inputs = wrapper.findAll('input[type="text"]')
      await inputs[0].setValue('foo')
      await inputs[1].setValue('bar')
      const storage = editorStorage(handle.editor).searchAndReplace as {
        results: unknown[]
        currentIndex: number
      }
      expect(storage.results).toHaveLength(2)

      // 底部按钮顺序：上一个 / 下一个 / 替换 / 全部替换
      await wrapper.findAll('.dialog-footer button')[1].trigger('click')
      expect(storage.currentIndex).toBe(1)

      await wrapper.find('input[type="checkbox"]').setValue(true)
      expect(storage.results).toHaveLength(1)

      await wrapper.setProps({ modelValue: false })
      expect(storage.results).toEqual([])

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })
})

describe('EditorSettingsDialog 笔记设置', () => {
  it('初始化表单、过滤全部项并提交笔记本/标签/MCP 权限', async () => {
    const wrapper = mount(EditorSettingsDialog, {
      global: { plugins: [i18n] },
      props: {
        modelValue: false,
        notebooks: [
          { id: '0', name: '全部', count: 0 },
          { id: '7', name: '项目笔记', count: 3 },
        ],
        tags: [
          { id: '0', name: '全部' },
          { id: '5', name: '重要' },
        ],
        notebookId: '7',
        selectedTagIds: ['5'],
        mcpAccess: McpAccess.ReadOnly,
      },
    })

    await wrapper.setProps({ modelValue: true })
    await buttonByText(wrapper, 'common.save').trigger('click')

    expect(wrapper.emitted('save')?.[0]).toEqual(['7', ['5'], McpAccess.ReadOnly])
    expect(wrapper.emitted('update:modelValue')?.[0]).toEqual([false])
    wrapper.unmount()
  })
})

describe('NoteEditor 保存与取消流程', () => {
  it('点击保存与取消按钮发出对应事件', async () => {
    const handle = await createTestEditor()
    try {
      const wrapper = mount(NoteEditor, {
        global: {
          plugins: [i18n],
          stubs: {
            EditorSettingsDialog: true,
            ExportDialog: true,
            NoteHistoryDialog: true,
            ConfirmDialog: true,
            TableOfContents: true,
            EditorStatusBar: true,
            EditorDrawer: true,
          },
        },
        props: { notebooks: [], tags: [], activeNote: makeNote(), editMode: true },
      })

      await buttonByLabel(wrapper, 'editor.toolbarTooltip.save').trigger('click')
      expect(wrapper.emitted('saveNote')).toHaveLength(1)

      await buttonByLabel(wrapper, 'editor.toolbarTooltip.cancel').trigger('click')
      expect(wrapper.emitted('cancelEdit')).toHaveLength(1)

      await buttonByLabel(wrapper, 'editor.toolbarTooltip.settings').trigger('click')
      await vi.waitFor(() =>
        expect(wrapper.findComponent({ name: 'EditorSettingsDialog' }).props('modelValue')).toBe(
          true,
        ),
      )

      wrapper.unmount()
    } finally {
      handle.destroy()
    }
  })
})
