import { describe, it, expect, vi, beforeEach } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'

const { mockNoteApi } = vi.hoisted(() => ({
  mockNoteApi: {
    getNotebooks: vi.fn(),
    createNotebook: vi.fn(),
    updateNotebook: vi.fn(),
    deleteNotebook: vi.fn(),
    getTags: vi.fn(),
    createTag: vi.fn(),
    updateTag: vi.fn(),
    deleteTag: vi.fn(),
    searchPageNotes: vi.fn(),
    noteStats: vi.fn(),
    createNote: vi.fn(),
    updateNote: vi.fn(),
    deleteNote: vi.fn(),
  },
}))

vi.mock('../api/note', () => ({ noteApi: mockNoteApi }))
vi.mock('../utils/errorHandler', () => ({
  showError: vi.fn(),
  withNotification: async <T>(fn: () => Promise<T>) => fn(),
}))

import i18n from '../i18n'
import { useAppStore } from '../stores/app'
import { useNotebookManager } from '../composables/useNotebookManager'
import { useTagManager } from '../composables/useTagManager'
import { useNoteSearch } from '../composables/useNoteSearch'
import { useNoteEditor } from '../composables/useNoteEditor'
import { ContentType } from '../types'
import type { Note, ShowNote } from '../types'

function makeNote(id: number, title: string, content = '<p>正文</p>'): Note {
  return {
    id,
    notebookId: 1,
    title,
    content,
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
    deletedAt: null,
  }
}

function makeShowNote(id: string, title: string): ShowNote {
  return {
    id,
    notebookId: '1',
    title,
    content: '<p>正文</p>',
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
  }
}

const noop = async () => {}

describe('核心业务流（笔记本 / 标签 / 笔记）', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
    mockNoteApi.getNotebooks.mockResolvedValue([])
    mockNoteApi.getTags.mockResolvedValue([])
    mockNoteApi.searchPageNotes.mockResolvedValue({ total: 0, data: [] })
    mockNoteApi.noteStats.mockResolvedValue({ totalCount: 0, notebookCounts: {} })
  })

  describe('useNotebookManager', () => {
    it('加载笔记本、创建/更新分流，并同步统计数量', async () => {
      mockNoteApi.getNotebooks.mockResolvedValue([
        { id: 1, name: '工作', parentId: 0, sortOrder: 1 },
      ])
      mockNoteApi.createNotebook.mockResolvedValue(undefined)
      mockNoteApi.updateNotebook.mockResolvedValue(undefined)

      const manager = useNotebookManager()
      const store = useAppStore()
      await manager.getNotebooks()
      expect(store.notebooks.map((n) => n.name)).toEqual([i18n.global.t('notebook.all'), '工作'])

      await manager.saveNotebook({ id: '', name: '新笔记本' }, noop)
      expect(mockNoteApi.createNotebook).toHaveBeenCalledTimes(1)
      expect(mockNoteApi.updateNotebook).not.toHaveBeenCalled()

      await manager.saveNotebook({ id: '1', name: '工作归档' }, noop)
      expect(mockNoteApi.updateNotebook).toHaveBeenCalledTimes(1)

      await manager.saveNotebook({ id: '', name: '   ' }, noop)
      expect(mockNoteApi.createNotebook).toHaveBeenCalledTimes(1)

      manager.updateNotebookCounts(new Map([[1, 3]]))
      expect(store.getNotebookById('1')?.count).toBe(3)
      expect(store.getNotebookById('0')?.count).toBe(3)
    })

    it('切换活动笔记本时清空当前笔记、重置页码并触发搜索', async () => {
      const manager = useNotebookManager()
      const store = useAppStore()
      store.setNotes([makeShowNote('1', '旧笔记')])
      store.setActiveNote('1')
      store.notePageIndex = 4
      const searchNotes = vi.fn().mockResolvedValue(undefined)

      await manager.setActiveNotebook('7', searchNotes)

      expect(store.activeNotebook).toBe('7')
      expect(store.activeNote).toBeNull()
      expect(store.notePageIndex).toBe(1)
      expect(store.noteSearchPageParam.notebookId).toBe(7)
      expect(searchNotes).toHaveBeenCalledTimes(1)

      await manager.deleteNotebook('0', noop)
      expect(mockNoteApi.deleteNotebook).not.toHaveBeenCalled()
    })
  })

  describe('useTagManager', () => {
    it('加载标签、创建/更新/删除分流与活动标签切换', async () => {
      mockNoteApi.getTags.mockResolvedValue([{ id: 2, name: '重要' }])
      mockNoteApi.createTag.mockResolvedValue(undefined)
      mockNoteApi.updateTag.mockResolvedValue(undefined)
      mockNoteApi.deleteTag.mockResolvedValue(undefined)

      const manager = useTagManager()
      const store = useAppStore()
      await manager.getTags()
      expect(store.tags.map((t) => t.name)).toEqual([i18n.global.t('tag.all'), '重要'])

      await manager.saveTag({ id: '', name: '灵感' }, noop)
      expect(mockNoteApi.createTag).toHaveBeenCalledTimes(1)

      await manager.saveTag({ id: '2', name: '高优先级' }, noop)
      expect(mockNoteApi.updateTag).toHaveBeenCalledTimes(1)

      await manager.saveTag({ id: '', name: '' }, noop)
      expect(mockNoteApi.createTag).toHaveBeenCalledTimes(1)

      await manager.deleteTag('0', noop)
      expect(mockNoteApi.deleteTag).not.toHaveBeenCalled()
      await manager.deleteTag('2', noop)
      expect(mockNoteApi.deleteTag).toHaveBeenCalledWith(2)

      store.setActiveNote('10')
      store.notePageIndex = 5
      const searchNotes = vi.fn().mockResolvedValue(undefined)
      await manager.setActiveTag('3', searchNotes)
      expect(store.activeTag).toBe('3')
      expect(store.activeNote).toBeNull()
      expect(store.notePageIndex).toBe(1)
      expect(store.noteSearchPageParam.tagId).toBe(3)
      expect(searchNotes).toHaveBeenCalledTimes(1)
    })
  })

  describe('useNoteSearch', () => {
    it('搜索命中缓存避免重复请求，刷新跳过缓存并写入 store', async () => {
      mockNoteApi.searchPageNotes.mockResolvedValue({
        total: 1,
        data: [makeNote(11, '缓存笔记')],
      })

      const search = useNoteSearch()
      const store = useAppStore()
      const first = await search.searchNotes()
      const second = await search.searchNotes()
      expect(first).toHaveLength(1)
      expect(second).toEqual(first)
      expect(mockNoteApi.searchPageNotes).toHaveBeenCalledTimes(1)
      expect(store.noteTotal).toBe(1)

      await search.refreshNotes()
      expect(mockNoteApi.searchPageNotes).toHaveBeenCalledTimes(2)
      expect(store.notes.map((n) => n.title)).toEqual(['缓存笔记'])

      await search.handleNoteSizeChange(20)
      expect(store.notePageSize).toBe(20)
      await search.handleNoteCurrentChange(2)
      expect(store.notePageIndex).toBe(2)
      expect(mockNoteApi.searchPageNotes).toHaveBeenCalledTimes(4)
    })

    it('统计结果映射为按笔记本 ID 聚合的 Map', async () => {
      mockNoteApi.noteStats.mockResolvedValue({
        totalCount: 5,
        notebookCounts: { '1': 3, '2': 2 },
      })
      const search = useNoteSearch()
      const counts = await search.stats()
      expect(counts.get(1)).toBe(3)
      expect(counts.get(2)).toBe(2)
    })
  })

  describe('useNoteEditor', () => {
    it('新建笔记进入编辑态，保存时创建并切换到真实 ID', async () => {
      mockNoteApi.createNote.mockResolvedValue(makeNote(99, '新笔记', '<p>内容</p>'))
      mockNoteApi.searchPageNotes.mockResolvedValue({ total: 1, data: [makeNote(99, '新笔记')] })

      const editor = useNoteEditor()
      const search = useNoteSearch()
      const store = useAppStore()
      store.activeNotebook = '1'

      editor.createNewNote()
      expect(store.editMode).toBe(true)
      expect(store.editingNote?.id).toMatch(/^0-/)

      editor.updateNoteTitle('新笔记')
      editor.updateNoteContent('<p>内容</p>')

      await editor.saveNote(() => search.refreshNotes())

      expect(mockNoteApi.createNote).toHaveBeenCalledTimes(1)
      expect(mockNoteApi.updateNote).not.toHaveBeenCalled()
      expect(store.activeNote).toBe('99')
      expect(store.editMode).toBe(true)
    })

    it('已保存笔记未修改时跳过保存，删除笔记后清空选中项', async () => {
      const saved = makeShowNote('50', '已保存')
      const store = useAppStore()
      store.setNotes([saved])
      const editor = useNoteEditor()
      store.setActiveNote('50')

      await editor.saveNote(noop)
      expect(mockNoteApi.updateNote).not.toHaveBeenCalled()

      mockNoteApi.deleteNote.mockResolvedValue(undefined)
      mockNoteApi.searchPageNotes.mockResolvedValue({ total: 0, data: [] })
      await editor.deleteNote(() => useNoteSearch().refreshNotes())

      expect(mockNoteApi.deleteNote).toHaveBeenCalledWith(50)
      expect(store.activeNote).toBeNull()
      expect(store.notePageIndex).toBe(1)
    })

    it('取消新建笔记时移除临时条目并清空选中态', () => {
      const editor = useNoteEditor()
      const store = useAppStore()

      editor.createNewNote()
      const tempId = store.activeNote
      expect(tempId).toMatch(/^0-/)
      expect(store.notes.some((n) => n.id === tempId)).toBe(true)

      editor.cancelEdit()
      expect(store.editMode).toBe(false)
      expect(store.activeNote).toBeNull()
      expect(store.notes.some((n) => n.id === tempId)).toBe(false)
    })
  })
})
