import { describe, it, expect, beforeEach } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { mount } from '@vue/test-utils'
import i18n from '../i18n'
import { useEditorStore } from '../stores/editor'
import { useNoteStore } from '../stores/notes'
import UnsavedChangesDialog from '../components/UnsavedChangesDialog.vue'
import type { ShowNote } from '../types'

const makeNote = (overrides: Partial<ShowNote> = {}): ShowNote =>
  ({
    id: '1',
    notebookId: '1',
    title: '标题',
    content: '<p>正文</p>',
    contentType: 0,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    mcpAccess: 0,
    createTime: '2026-01-01 00:00:00',
    updateTime: '2026-01-01 00:00:00',
    ...overrides,
  }) as ShowNote

describe('未保存更改拦截', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
  })

  it('isDirty 覆盖标题、正文、笔记本、标签和 MCP 权限变更', () => {
    const noteStore = useNoteStore()
    const editorStore = useEditorStore()
    const original = makeNote({ tags: [{ id: 't1', name: '标签1' }] })
    noteStore.setNotes([original])
    editorStore.setActiveNote('1', true)
    editorStore.editMode = true

    expect(editorStore.isDirty).toBe(false)

    editorStore.editingNote!.title = '新标题'
    expect(editorStore.isDirty).toBe(true)
    editorStore.editingNote!.title = original.title
    expect(editorStore.isDirty).toBe(false)

    editorStore.editingNote!.notebookId = '2'
    expect(editorStore.isDirty).toBe(true)
    editorStore.editingNote!.notebookId = original.notebookId
    expect(editorStore.isDirty).toBe(false)

    editorStore.editingNote!.mcpAccess = 1
    expect(editorStore.isDirty).toBe(true)
    editorStore.editingNote!.mcpAccess = original.mcpAccess
    expect(editorStore.isDirty).toBe(false)

    editorStore.editingNote!.tags = [
      { id: 't2', name: '标签2' },
      { id: 't1', name: '标签1' },
    ]
    expect(editorStore.isDirty).toBe(true)
    editorStore.editingNote!.tags = [{ id: 't1', name: '标签1' }]
    expect(editorStore.isDirty).toBe(false)
  })

  it('未进入编辑态时即使缓冲区不同也不算脏', () => {
    const noteStore = useNoteStore()
    const editorStore = useEditorStore()
    noteStore.setNotes([makeNote()])
    editorStore.setActiveNote('1', false)
    editorStore.editingNote!.content = '<p>改动</p>'
    expect(editorStore.isDirty).toBe(false)
  })

  it('UnsavedChangesDialog 提供保存并继续、放弃更改、取消三种选择', async () => {
    const wrapper = mount(UnsavedChangesDialog, {
      props: { modelValue: true },
      global: { plugins: [i18n] },
    })
    const buttons = wrapper.findAll('button')
    const findButton = (zh: string, en: string) =>
      buttons.find((b) => b.text().includes(zh) || b.text().includes(en))

    await findButton('取消', 'Cancel')!.trigger('click')
    expect(wrapper.emitted('update:modelValue')).toEqual([[false]])
    expect(wrapper.emitted('cancel')).toHaveLength(1)

    await findButton('放弃更改', 'Discard Changes')!.trigger('click')
    expect(wrapper.emitted('discard')).toHaveLength(1)

    await findButton('保存并继续', 'Save & Continue')!.trigger('click')
    expect(wrapper.emitted('save')).toHaveLength(1)
    expect(wrapper.emitted('update:modelValue')).toHaveLength(3)
  })
})
