import { describe, it, expect, vi } from 'vitest'
import { defineComponent, h } from 'vue'
import { mount } from '@vue/test-utils'
import { useEditorPanels } from '../composables/useEditorPanels'
import EditorDrawer from '../components/EditorDrawer.vue'
import EditorTitleBar from '../components/EditorTitleBar.vue'
import i18n from '../i18n'
import { ContentType } from '../types'
import type { ShowNote } from '../types'

function makeNote(overrides: Partial<ShowNote> = {}): ShowNote {
  return {
    id: '1001',
    notebookId: 'nb-1',
    title: '标题栏测试',
    content: '<p>内容</p>',
    contentType: ContentType.Html,
    isPinned: 0,
    isStarred: 0,
    tags: [],
    createTime: null,
    updateTime: null,
    ...overrides,
  }
}

describe('useEditorPanels 抽屉状态', () => {
  it('附件与链接面板互斥切换', () => {
    let panels!: ReturnType<typeof useEditorPanels>
    const Host = defineComponent({
      setup() {
        panels = useEditorPanels()
        return () => h('div')
      },
    })
    const wrapper = mount(Host)

    expect(panels.showAttachmentPanel.value).toBe(false)
    expect(panels.showLinkPanel.value).toBe(false)

    panels.toggleAttachment()
    expect(panels.showAttachmentPanel.value).toBe(true)
    expect(panels.showLinkPanel.value).toBe(false)

    panels.toggleLink()
    expect(panels.showLinkPanel.value).toBe(true)
    expect(panels.showAttachmentPanel.value).toBe(false)

    panels.handleDrawerTabSwitch('attachment')
    expect(panels.showAttachmentPanel.value).toBe(true)
    expect(panels.showLinkPanel.value).toBe(false)

    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    expect(panels.showAttachmentPanel.value).toBe(false)
    expect(panels.showLinkPanel.value).toBe(false)

    wrapper.unmount()
    panels.toggleLink()
    window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    expect(panels.showLinkPanel.value).toBe(true)
  })
})

describe('EditorDrawer 抽屉交互', () => {
  const globalOptions = () => ({
    plugins: [i18n],
    stubs: { AttachmentPanel: true, NoteLinkPanel: true },
  })

  it('已保存笔记展示抽屉并可切换标签页、关闭与转发跳转', async () => {
    const wrapper = mount(EditorDrawer, {
      global: globalOptions(),
      props: {
        activeNote: makeNote(),
        isNewNote: false,
        showAttachment: true,
        showLink: false,
      },
    })

    expect(wrapper.find('.editor-drawer').exists()).toBe(true)
    expect(wrapper.findAll('.drawer-tab')).toHaveLength(2)

    await wrapper.findAll('.drawer-tab')[1].trigger('click')
    expect(wrapper.emitted('switchTab')?.[0]).toEqual(['link'])

    await wrapper.find('.drawer-backdrop').trigger('click')
    expect(wrapper.emitted('close')).toHaveLength(1)

    wrapper.unmount()
  })

  it('新建笔记不显示抽屉', () => {
    const wrapper = mount(EditorDrawer, {
      global: globalOptions(),
      props: {
        activeNote: makeNote({ id: 'new' }),
        isNewNote: true,
        showAttachment: true,
        showLink: false,
      },
    })
    expect(wrapper.find('.editor-drawer').exists()).toBe(false)
    wrapper.unmount()
  })
})

describe('EditorTitleBar 标题栏交互', () => {
  it('只读态禁止输入，编辑态发出标题更新与聚焦正文事件', async () => {
    const wrapper = mount(EditorTitleBar, {
      global: { plugins: [i18n] },
      props: { activeNote: makeNote(), editMode: false },
    })

    const input = wrapper.find('input')
    expect((input.element as HTMLInputElement).value).toBe('标题栏测试')
    expect(input.attributes('readonly')).toBeDefined()

    await wrapper.setProps({ editMode: true })
    expect(input.attributes('readonly')).toBeUndefined()
    await input.setValue('修改后的标题')
    expect(wrapper.emitted('updateTitle')?.[0]).toEqual(['修改后的标题'])

    await input.trigger('keydown.enter')
    await input.trigger('keydown.down')
    expect(wrapper.emitted('focusContent')).toHaveLength(2)

    wrapper.unmount()
  })

  it('移动端显示返回按钮，并暴露 focus 方法', async () => {
    const wrapper = mount(EditorTitleBar, {
      global: { plugins: [i18n] },
      props: { activeNote: makeNote(), editMode: true, layout: 'mobile' },
    })

    await wrapper.find('button').trigger('click')
    expect(wrapper.emitted('back')).toHaveLength(1)

    const focus = vi.fn()
    const setSelectionRange = vi.fn()
    const vm = wrapper.vm as unknown as { focus: () => void }
    const input = wrapper.find('input').element as HTMLInputElement
    input.focus = focus
    input.setSelectionRange = setSelectionRange
    vm.focus()
    expect(focus).toHaveBeenCalledTimes(1)
    expect(setSelectionRange).toHaveBeenCalledWith(0, 0)

    wrapper.unmount()
  })
})
