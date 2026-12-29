import { describe, it, expect, vi } from 'vitest'
import { defineComponent, h, ref, computed, type Ref } from 'vue'
import { mount } from '@vue/test-utils'
import { useEditorInstance } from '../composables/useEditorInstance'
import i18n from '../i18n'
import { ContentType } from '../types'
import { editorStorage } from './helpers/editor'
import type { ShowNote } from '../types'

function makeNote(overrides: Partial<ShowNote> = {}): ShowNote {
  return {
    id: '1234567890',
    notebookId: 'nb-1',
    title: '测试笔记',
    content: '<p>初始内容</p>',
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
    ...overrides,
  }
}

function mountInstance(options: {
  activeNote: Ref<ShowNote | null>
  editMode: Ref<boolean>
  isNewNote?: Ref<boolean>
  onContentChange?: (content: string) => void
}) {
  const isNewNote = options.isNewNote ?? computed(() => options.activeNote.value?.id === 'new')
  const titleBarRef = ref<{ focus: () => void } | null>(null)
  const focusSpy = vi.fn()
  titleBarRef.value = { focus: focusSpy }

  let instance!: ReturnType<typeof useEditorInstance>
  const Host = defineComponent({
    setup() {
      instance = useEditorInstance({
        activeNote: options.activeNote,
        editMode: options.editMode,
        isNewNote,
        titleBarRef,
        onContentChange: options.onContentChange ?? vi.fn(),
      })
      return () => h('div')
    },
  })
  const wrapper = mount(Host, { global: { plugins: [i18n] } })
  return {
    instance,
    focusSpy,
    unmount: () => wrapper.unmount(),
  }
}

describe('useEditorInstance 生命周期与竞态', () => {
  it('初始化时按内容类型创建编辑器并加载正文', async () => {
    const activeNote = ref<ShowNote | null>(makeNote())
    const editMode = ref(false)
    const { instance, unmount } = mountInstance({ activeNote, editMode })

    await vi.waitFor(() => expect(instance.editor.value).toBeDefined())
    expect(instance.editor.value!.getHTML()).toContain('初始内容')
    expect(instance.editor.value!.isEditable).toBe(false)

    unmount()
  })

  it('同 ID 笔记内容更新只调用 setContent 而不重建编辑器', async () => {
    const activeNote = ref<ShowNote | null>(makeNote())
    const { instance, unmount } = mountInstance({ activeNote, editMode: ref(false) })
    await vi.waitFor(() => expect(instance.editor.value).toBeDefined())

    const first = instance.editor.value!
    activeNote.value = makeNote({ content: '<p>更新后的内容</p>' })
    await Promise.resolve()

    expect(instance.editor.value).toBe(first)
    expect(first.isDestroyed).toBe(false)
    expect(first.getHTML()).toContain('更新后的内容')

    unmount()
  })

  it('内容类型变化会重建编辑器实例', async () => {
    const activeNote = ref<ShowNote | null>(makeNote())
    const { instance, unmount } = mountInstance({ activeNote, editMode: ref(false) })
    await vi.waitFor(() => expect(instance.editor.value).toBeDefined())

    const first = instance.editor.value!
    activeNote.value = makeNote({ contentType: ContentType.Markdown, content: '# Markdown' })
    await vi.waitFor(() => expect(instance.editor.value).not.toBe(first))
    expect(instance.editor.value!.isDestroyed).toBe(false)
    expect(editorStorage(instance.editor.value!).markdown).toBeDefined()

    unmount()
  })

  it('editMode 开启后设置可编辑并按笔记类型聚焦标题或正文', async () => {
    const activeNote = ref<ShowNote | null>(makeNote())
    const editMode = ref(false)
    const { instance, focusSpy, unmount } = mountInstance({ activeNote, editMode })
    await vi.waitFor(() => expect(instance.editor.value).toBeDefined())

    editMode.value = true
    await vi.waitFor(() => expect(instance.editor.value!.isEditable).toBe(true))
    expect(focusSpy).not.toHaveBeenCalled()

    unmount()

    // 新建笔记聚焦标题栏
    const newNote = ref<ShowNote | null>(makeNote({ id: 'new' }))
    const newEditMode = ref(false)
    const second = mountInstance({ activeNote: newNote, editMode: newEditMode })
    await vi.waitFor(() => expect(second.instance.editor.value).toBeDefined())
    newEditMode.value = true
    await vi.waitFor(() => expect(second.focusSpy).toHaveBeenCalledTimes(1))
    second.unmount()
  })

  it('editMode 在异步创建前开启时创建完成后补齐可编辑与焦点', async () => {
    const activeNote = ref<ShowNote | null>(makeNote())
    const editMode = ref(true)
    const { instance, unmount } = mountInstance({ activeNote, editMode })

    await vi.waitFor(() => expect(instance.editor.value).toBeDefined())
    await vi.waitFor(() => expect(instance.editor.value!.isEditable).toBe(true))

    unmount()
  })

  it('快速连续切换笔记时不串内容（竞态保护）', async () => {
    const activeNote = ref<ShowNote | null>(makeNote({ content: '<p>第一版</p>' }))
    const { instance, unmount } = mountInstance({ activeNote, editMode: ref(false) })

    activeNote.value = makeNote({ id: '2', content: '<p>第二版</p>' })
    activeNote.value = makeNote({
      id: '3',
      content: '<p>第三版</p>',
      contentType: ContentType.Markdown,
    })

    await vi.waitFor(() => expect(instance.editor.value).toBeDefined())
    await vi.waitFor(() => expect(instance.editor.value!.getHTML()).toContain('第三版'))
    expect(instance.editor.value!.getHTML()).not.toContain('第一版')
    expect(instance.editor.value!.getHTML()).not.toContain('第二版')

    unmount()
  })

  it('编辑内容按内容类型回传 HTML 或 Markdown', async () => {
    const onContentChange = vi.fn()
    const htmlHost = mountInstance({
      activeNote: ref<ShowNote | null>(makeNote()),
      editMode: ref(true),
      onContentChange,
    })
    await vi.waitFor(() => expect(htmlHost.instance.editor.value).toBeDefined())
    htmlHost.instance.editor.value!.commands.insertContent('<p>追加内容</p>')
    expect(onContentChange).toHaveBeenCalled()
    expect(onContentChange.mock.calls[onContentChange.mock.calls.length - 1]?.[0]).toContain(
      '<p>追加内容</p>',
    )
    htmlHost.unmount()

    onContentChange.mockClear()
    const mdHost = mountInstance({
      activeNote: ref<ShowNote | null>(
        makeNote({ contentType: ContentType.Markdown, content: '# 标题' }),
      ),
      editMode: ref(true),
      onContentChange,
    })
    await vi.waitFor(() => expect(mdHost.instance.editor.value).toBeDefined())
    mdHost.instance.editor.value!.commands.insertContent('\n\nMarkdown 段落')
    expect(onContentChange).toHaveBeenCalled()
    expect(onContentChange.mock.calls[onContentChange.mock.calls.length - 1]?.[0]).toContain(
      'Markdown 段落',
    )
    expect(onContentChange.mock.calls[onContentChange.mock.calls.length - 1]?.[0]).not.toContain(
      '<p>',
    )
    mdHost.unmount()
  })

  it('目录切换与卸载销毁编辑器', async () => {
    const activeNote = ref<ShowNote | null>(makeNote({ content: '<h1>章节一</h1><h2>小节</h2>' }))
    const { instance, unmount } = mountInstance({ activeNote, editMode: ref(false) })
    await vi.waitFor(() => expect(instance.editor.value).toBeDefined())
    // 创建完成即同步目录，无需等待选区或内容更新
    expect(instance.tocItems.value.map((item) => item.text)).toEqual(['章节一', '小节'])
    expect(instance.tocVisible.value).toBe(false)
    instance.toggleToc()
    expect(instance.tocVisible.value).toBe(true)
    instance.editor.value!.commands.setTextSelection(1)
    instance.updateTocItems()
    expect(instance.tocItems.value.map((item) => item.text)).toEqual(['章节一', '小节'])

    const editor = instance.editor.value!
    unmount()
    expect(editor.isDestroyed).toBe(true)
  })
})
