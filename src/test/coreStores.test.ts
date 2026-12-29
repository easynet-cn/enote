import { describe, it, expect, vi, beforeEach } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'

const { mockTodoApi } = vi.hoisted(() => ({
  mockTodoApi: {
    search: vi.fn(),
    findAllLists: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    toggle: vi.fn(),
    remove: vi.fn(),
    createList: vi.fn(),
    deleteList: vi.fn(),
    stats: vi.fn(),
  },
}))

vi.mock('../api/todo', () => ({ todoApi: mockTodoApi }))

import { useAppStore } from '../stores/app'
import { useTodoStore } from '../stores/todos'
import { ContentType } from '../types'
import type { ShowNote, Todo } from '../types'

function makeNote(id: string, title: string): ShowNote {
  return {
    id,
    notebookId: '1',
    title,
    content: '<p>内容</p>',
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
  }
}

function makeTodo(id: number, title: string): Todo {
  return {
    id,
    title,
    description: '',
    isCompleted: 0,
    priority: 0,
    dueDate: null,
    completedAt: null,
    listId: null,
    sortOrder: 0,
    createTime: null,
    updateTime: null,
    deletedAt: null,
    startDate: null,
    remindAt: null,
    isReminded: 0,
    parentId: 0,
    noteId: null,
    recurrenceType: 0,
    recurrenceInterval: 1,
    recurrenceEndDate: null,
    mcpAccess: 0,
  }
}

describe('核心 Store 状态一致性（笔记本 / 标签 / 笔记 / 待办）', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
  })

  describe('笔记本 Store', () => {
    it('保留默认「全部」项并构建按 sortOrder 排序的树结构', () => {
      const store = useAppStore()
      store.setNotebooks([
        { id: '1', name: '工作', parentId: 0, sortOrder: 10 },
        { id: '3', name: '子笔记本', parentId: 1, sortOrder: 5 },
        { id: '2', name: '生活', parentId: 0, sortOrder: 20 },
      ])

      expect(store.notebooks[0].id).toBe('0')
      expect(store.notebooks).toHaveLength(4)
      expect(store.notebookTree.map((n) => n.name)).toEqual(['生活', '工作'])
      expect(store.notebookTree[1].children.map((n) => n.name)).toEqual(['子笔记本'])
      expect(store.expandedNotebooks.has('1')).toBe(true)
      expect(store.expandedNotebooks.has('2')).toBe(true)
    })

    it('支持更新、删除、展开切换以及统计数量同步', () => {
      const store = useAppStore()
      store.setNotebooks([
        { id: '1', name: '工作', parentId: 0, sortOrder: 1 },
        { id: '2', name: '生活', parentId: 0, sortOrder: 2 },
      ])

      store.updateNotebook({ id: '1', name: '工作归档', parentId: 0, sortOrder: 1 })
      expect(store.getNotebookById('1')?.name).toBe('工作归档')

      store.toggleNotebookExpand('1')
      expect(store.expandedNotebooks.has('1')).toBe(false)

      store.updateNotebook({ id: '1', name: '工作归档', parentId: 0, sortOrder: 1, count: 4 })
      expect(store.getNotebookById('1')?.count).toBe(4)

      store.removeNotebook('2')
      expect(store.getNotebookById('2')).toBeUndefined()
      expect(store.notebooks).toHaveLength(2)
    })
  })

  describe('标签 Store', () => {
    it('保留默认「全部」项并支持增删改查', () => {
      const store = useAppStore()
      store.setTags([
        { id: '1', name: '重要' },
        { id: '2', name: '灵感' },
      ])

      expect(store.tags[0].id).toBe('0')
      expect(store.tags).toHaveLength(3)
      expect(store.getTagById('1')?.name).toBe('重要')

      store.updateTag({ id: '1', name: '高优先级' })
      expect(store.getTagById('1')?.name).toBe('高优先级')

      store.removeTag('2')
      expect(store.getTagById('2')).toBeUndefined()
      expect(store.tags).toHaveLength(2)
    })
  })

  describe('笔记 Store', () => {
    it('维护笔记列表顺序、更新与删除', () => {
      const store = useAppStore()
      store.setNotes([makeNote('1', '旧笔记')])
      store.prependNote(makeNote('2', '新笔记'))

      expect(store.notes.map((n) => n.id)).toEqual(['2', '1'])

      store.updateNote(makeNote('1', '已更新'))
      expect(store.getNoteById('1')?.title).toBe('已更新')

      store.removeNote('2')
      expect(store.notes.map((n) => n.id)).toEqual(['1'])
    })

    it('分页参数与搜索分页双向同步，并支持重置与多选', () => {
      const store = useAppStore()
      store.notePageIndex = 3
      store.notePageSize = 25
      store.noteSortField = 'create_time'
      store.noteSortOrder = 'asc'

      expect(store.noteSearchPageParam.pageIndex).toBe(3)
      expect(store.noteSearchPageParam.pageSize).toBe(25)
      expect(store.noteSearchPageParam.sortField).toBe('create_time')
      expect(store.noteSearchPageParam.sortOrder).toBe('asc')

      store.setNotes([makeNote('1', 'A'), makeNote('2', 'B')])
      store.toggleSelectMode()
      store.toggleNoteSelection('1')
      expect(store.selectedNotes.has('1')).toBe(true)
      store.selectAllNotes()
      expect(store.selectedNotes.size).toBe(2)
      store.toggleSelectMode()
      expect(store.isSelectMode).toBe(false)
      expect(store.selectedNotes.size).toBe(0)

      store.noteSearchPageParam.notebookId = 7
      store.resetSearchParam()
      expect(store.notePageIndex).toBe(1)
      expect(store.noteSearchPageParam.notebookId).toBe(0)
    })
  })

  describe('待办 Store', () => {
    it('同步待办状态、当前选中项与清单删除后的过滤复位', async () => {
      mockTodoApi.toggle.mockResolvedValue(makeTodo(1, '完成的任务'))
      mockTodoApi.search.mockResolvedValue([makeTodo(1, '任务一'), makeTodo(2, '任务二')])
      const store = useTodoStore()

      await store.loadTodos()
      store.setActiveTodo(2)
      expect(store.activeTodo?.title).toBe('任务二')

      await store.toggleTodo(1)
      expect(store.todos.find((t) => t.id === 1)?.title).toBe('完成的任务')

      mockTodoApi.createList.mockResolvedValue({
        id: 5,
        name: '工作清单',
        icon: '',
        color: '',
        sortOrder: 0,
        mcpAccess: 0,
        createTime: null,
        updateTime: null,
      })
      const list = await store.createList('工作清单')
      store.setActiveList(list.id)
      expect(store.activeList?.name).toBe('工作清单')

      mockTodoApi.deleteList.mockResolvedValue(undefined)
      await store.removeList(list.id)
      expect(store.lists).toHaveLength(0)
      expect(store.activeListId).toBeNull()

      await store.removeTodo(2)
      expect(store.todos.map((t) => t.id)).toEqual([1])
    })
  })
})
