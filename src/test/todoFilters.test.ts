import { describe, it, expect, vi, beforeEach } from 'vitest'
import { setActivePinia, createPinia } from 'pinia'

// Mock todoApi，避免真实 IPC（vi.mock 会被提升，须用 vi.hoisted）
const { mockCreate } = vi.hoisted(() => ({ mockCreate: vi.fn() }))
vi.mock('../api/todo', () => ({
  todoApi: {
    search: vi.fn().mockResolvedValue([]),
    findAllLists: vi.fn().mockResolvedValue([]),
    create: mockCreate,
    stats: vi.fn().mockResolvedValue({ totalCount: 0, pendingCount: 0, completedCount: 0 }),
  },
}))

import { useTodoStore } from '../stores/todos'

describe('todo 过滤状态互斥', () => {
  beforeEach(() => {
    setActivePinia(createPinia())
    vi.clearAllMocks()
    mockCreate.mockImplementation(async (todo: { id: number }) => ({ ...todo, id: 1 }))
  })

  it('setActiveTag 会清掉 activeListId', () => {
    const store = useTodoStore()
    store.setActiveList(3)
    expect(store.activeListId).toBe(3)

    store.setActiveTag(5)
    expect(store.activeTagId).toBe(5)
    expect(store.activeListId).toBeNull()
  })

  it('setActiveList 会清掉 activeTagId', () => {
    const store = useTodoStore()
    store.setActiveTag(5)
    expect(store.activeTagId).toBe(5)

    store.setActiveList(3)
    expect(store.activeListId).toBe(3)
    expect(store.activeTagId).toBeNull()
  })

  it('clearTodoFilters 同时清空两个过滤（传 null 不误清对方）', () => {
    const store = useTodoStore()
    store.setActiveList(3)
    store.clearTodoFilters()
    expect(store.activeListId).toBeNull()
    expect(store.activeTagId).toBeNull()

    // 边界：传 null 只是取消当前维度，不应改动另一个维度
    store.setActiveList(3)
    store.setActiveList(null)
    expect(store.activeListId).toBeNull()
  })

  it('未选清单时创建 todo，listId 为 null（不会残留到上次选过的清单）', async () => {
    const store = useTodoStore()
    store.setActiveList(3)
    store.clearTodoFilters() // 模拟切到「全部」视图

    await store.createTodo('Review weekly notes')

    expect(mockCreate).toHaveBeenCalledTimes(1)
    expect(mockCreate.mock.calls[0][0].listId).toBeNull()
  })

  it('选中清单时创建 todo，listId 为该清单', async () => {
    const store = useTodoStore()
    store.setActiveList(3)

    await store.createTodo('Review weekly notes')

    expect(mockCreate.mock.calls[0][0].listId).toBe(3)
  })
})
