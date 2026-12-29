import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest'
import { shallowMount } from '@vue/test-utils'
import { createPinia, setActivePinia } from 'pinia'

vi.mock('sortablejs', () => ({
  default: { create: vi.fn(() => ({ destroy: vi.fn() })) },
}))

vi.mock('../api/todo', () => ({
  todoApi: {
    search: vi.fn().mockResolvedValue([]),
    findAllLists: vi.fn().mockResolvedValue([]),
    stats: vi.fn().mockResolvedValue({ totalCount: 0, pendingCount: 0, completedCount: 0 }),
    create: vi.fn().mockResolvedValue({ id: 1 }),
  },
}))

import i18n from '../i18n'
import { useAppStore } from '../stores/app'
import AppSidebar from '../components/AppSidebar.vue'
import NoteList from '../components/NoteList.vue'
import TodoPanel from '../components/TodoPanel.vue'
import SidebarNotebookSection from '../components/sidebar/SidebarNotebookSection.vue'
import SidebarTagSection from '../components/sidebar/SidebarTagSection.vue'
import SidebarTodoSection from '../components/sidebar/SidebarTodoSection.vue'
import { ContentType } from '../types'
import type { ShowNote } from '../types'

const globalOptions = () => ({ plugins: [i18n] })

function makeNote(id: string, title: string): ShowNote {
  return {
    id,
    notebookId: '1',
    title,
    content: '<p>正文预览</p>',
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
  }
}

describe('核心组件挂载回归（防止模板引用组件缺失与渲染回归）', () => {
  let warnSpy: ReturnType<typeof vi.spyOn>

  beforeEach(() => {
    setActivePinia(createPinia())
    warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {})
  })

  afterEach(() => {
    const unresolved = warnSpy.mock.calls.filter((args: unknown[]) =>
      String(args[0] ?? '').includes('Failed to resolve component'),
    )
    expect(unresolved).toEqual([])
    warnSpy.mockRestore()
  })

  it('AppSidebar 挂载三类区块组件并透传笔记本与标签数据', () => {
    const wrapper = shallowMount(AppSidebar, {
      global: globalOptions(),
      props: {
        notebooks: [
          { id: '0', name: 'All' },
          { id: '1', name: '工作' },
        ],
        tags: [
          { id: '0', name: 'All' },
          { id: '2', name: '重要' },
        ],
        activeNotebook: '0',
        activeTag: '0',
        activeNote: null,
        collapsed: false,
      },
    })

    expect(wrapper.findComponent(SidebarNotebookSection).exists()).toBe(true)
    expect(wrapper.findComponent(SidebarTagSection).exists()).toBe(true)
    expect(wrapper.findComponent(SidebarTodoSection).exists()).toBe(true)
    expect(wrapper.findComponent(SidebarNotebookSection).props('notebooks')).toHaveLength(2)
    expect(wrapper.findComponent(SidebarTagSection).props('tags')).toHaveLength(2)

    wrapper.unmount()
  })

  it('笔记本区块渲染树节点并在点击时发出 setActiveNotebook', async () => {
    const store = useAppStore()
    store.setNotebooks([{ id: '7', name: '项目笔记', parentId: 0, sortOrder: 1 }])

    const wrapper = shallowMount(SidebarNotebookSection, {
      global: {
        ...globalOptions(),
        stubs: { NotebookTreeItem: false },
      },
      props: {
        notebooks: store.notebooks,
        activeNotebook: '0',
        enabled: true,
      },
    })

    const option = wrapper.findAll('[role="option"]').find((el) => el.attributes('data-id') === '7')
    expect(option?.text()).toContain('项目笔记')
    await option!.trigger('click')
    expect(wrapper.emitted('setActiveNotebook')).toEqual([['7']])

    wrapper.unmount()
  })

  it('标签区块渲染选项并在点击时发出 setActiveTag', async () => {
    const wrapper = shallowMount(SidebarTagSection, {
      global: globalOptions(),
      props: {
        tags: [
          { id: '0', name: '全部' },
          { id: '4', name: '灵感' },
        ],
        activeTag: '0',
        enabled: true,
      },
    })

    const option = wrapper.findAll('[role="option"]').find((el) => el.attributes('data-id') === '4')
    expect(option?.text()).toContain('灵感')
    await option!.trigger('click')
    expect(wrapper.emitted('setActiveTag')).toEqual([['4']])

    wrapper.unmount()
  })

  it('待办区块渲染智能视图并在点击时发出 todoView', async () => {
    const wrapper = shallowMount(SidebarTodoSection, {
      global: globalOptions(),
      props: { tags: [] },
    })

    const todayOption = wrapper
      .findAll('[role="option"]')
      .find((el) => el.text() === i18n.global.t('todo.viewToday'))
    expect(todayOption).toBeDefined()
    await todayOption!.trigger('click')
    expect(wrapper.emitted('todoView')).toEqual([['today']])

    wrapper.unmount()
  })

  it('NoteList 渲染笔记标题并在点击时发出 setActiveNote', async () => {
    const wrapper = shallowMount(NoteList, {
      global: globalOptions(),
      props: {
        notebooks: [{ id: '0', name: '全部' }],
        notes: [makeNote('12', '核心功能回归'), makeNote('13', '待办清单设计')],
        activeNotebook: '0',
        activeNote: null,
      },
    })

    const options = wrapper.findAll('[role="option"]')
    expect(options).toHaveLength(2)
    expect(options[0].text()).toContain('核心功能回归')
    expect(options[1].text()).toContain('待办清单设计')

    await options[0].trigger('click')
    expect(wrapper.emitted('setActiveNote')).toEqual([['12']])

    wrapper.unmount()
  })

  it('TodoPanel 挂载渲染待办视图标题与新建输入框', () => {
    const wrapper = shallowMount(TodoPanel, { global: globalOptions() })

    expect(wrapper.find('h2').text()).toBe(i18n.global.t('todo.viewAll'))
    expect(wrapper.find('input').exists()).toBe(true)

    wrapper.unmount()
  })
})
