import { describe, it, expect, vi } from 'vitest'
import { shallowMount, flushPromises } from '@vue/test-utils'
import i18n from '../i18n'
import NoteEditor from '../components/NoteEditor.vue'
import { ContentType } from '../types'
import type { ShowNote } from '../types'

function makeNote(overrides: Partial<ShowNote> = {}): ShowNote {
  return {
    id: '1234567890',
    notebookId: 'nb-1',
    title: 'ENote 快速上手',
    content: '<p>正文内容</p>',
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
    ...overrides,
  }
}

function mountEditor(activeNote: ShowNote, editMode: boolean) {
  return shallowMount(NoteEditor, {
    global: {
      plugins: [i18n],
      // 防止 EditorContent 被 shallowMount 自动 stub，确保真实挂载 TipTap DOM
      stubs: { EditorContent: false, 'editor-content': false },
    },
    props: {
      notebooks: [],
      tags: [],
      activeNote,
      editMode,
    },
  })
}

describe('NoteEditor 挂载回归', () => {
  it('富文本编辑态渲染真实 ProseMirror 可编辑区域与正文内容', async () => {
    const wrapper = mountEditor(makeNote(), true)

    await vi.waitFor(() => expect(wrapper.find('.ProseMirror').exists()).toBe(true))
    await flushPromises()

    expect(wrapper.find('editor-content').exists()).toBe(false)
    const proseMirror = wrapper.find('.ProseMirror')
    expect(proseMirror.attributes('contenteditable')).toBe('true')
    expect(proseMirror.text()).toContain('正文内容')
    expect(wrapper.findComponent({ name: 'EditorTitleBar' }).props('activeNote')).toMatchObject({
      title: 'ENote 快速上手',
    })

    wrapper.unmount()
  })

  it('Markdown 笔记只读态同样渲染正文内容', async () => {
    const wrapper = mountEditor(
      makeNote({ contentType: ContentType.Markdown, content: '# 标题\n\nMarkdown 正文' }),
      false,
    )

    await vi.waitFor(() => expect(wrapper.find('.ProseMirror').exists()).toBe(true))
    await flushPromises()

    expect(wrapper.find('editor-content').exists()).toBe(false)
    const proseMirror = wrapper.find('.ProseMirror')
    expect(proseMirror.attributes('contenteditable')).toBe('false')
    expect(proseMirror.text()).toContain('Markdown 正文')

    wrapper.unmount()
  })
})
