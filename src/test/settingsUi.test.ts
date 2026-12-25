import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount, flushPromises } from '@vue/test-utils'

vi.mock('../api/note', () => ({
  settingsApi: {
    getAll: vi.fn().mockResolvedValue({}),
    save: vi.fn().mockResolvedValue(undefined),
  },
}))

vi.mock('@tauri-apps/plugin-os', () => ({
  locale: vi.fn().mockResolvedValue('zh-CN'),
  platform: vi.fn().mockResolvedValue('macos'),
}))

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn().mockResolvedValue(null),
}))

vi.mock('@tauri-apps/plugin-fs', () => ({
  readFile: vi.fn().mockResolvedValue(new Uint8Array()),
}))

import { createPinia } from 'pinia'
import i18n from '../i18n'
import AppToggle from '../components/ui/AppToggle.vue'
import SettingsMcp from '../components/settings/SettingsMcp.vue'
import SettingsAppearance from '../components/settings/SettingsAppearance.vue'
import SettingsDialog from '../components/SettingsDialog.vue'

describe('Settings UI', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('AppToggle emits model updates and reflects aria-checked', async () => {
    const wrapper = mount(AppToggle, {
      props: { modelValue: false, label: 'test' },
    })
    expect(wrapper.attributes('aria-checked')).toBe('false')
    await wrapper.trigger('click')
    expect(wrapper.emitted('update:modelValue')).toEqual([[true]])
    await wrapper.setProps({ modelValue: true })
    expect(wrapper.attributes('aria-checked')).toBe('true')
  })

  it('SettingsMcp collapses the 19 tool toggles behind an expand button', async () => {
    const wrapper = mount(SettingsMcp, {
      global: { plugins: [i18n] },
      props: {
        enabled: false,
        toolEnabled: Object.fromEntries(
          Array.from({ length: 19 }, (_, i) => [`tool_${i}`, true]),
        ) as Record<string, boolean>,
      },
    })
    expect(wrapper.findAllComponents(AppToggle)).toHaveLength(1)

    await wrapper.setProps({ enabled: true })
    expect(wrapper.findAllComponents(AppToggle)).toHaveLength(1)
    expect(wrapper.text()).toContain('展开工具权限（19 项）')

    const expandButton = wrapper.findAll('button').find((b) => b.text().includes('展开工具权限'))
    expect(expandButton).toBeDefined()
    await expandButton!.trigger('click')
    expect(wrapper.findAllComponents(AppToggle)).toHaveLength(20)
    expect(wrapper.emitted('save')).toBeUndefined()

    await wrapper.findAllComponents(AppToggle)[1].trigger('click')
    expect(wrapper.emitted('save')).toHaveLength(1)
  })

  it('SettingsAppearance font size slider previews live and saves on release', async () => {
    const wrapper = mount(SettingsAppearance, {
      global: { plugins: [i18n, createPinia()] },
      props: {
        theme: 'light',
        layoutMode: 'auto',
        editorFontSize: '14',
      },
    })

    const slider = wrapper.find('#editor-font-size-slider')
    expect(slider.attributes('min')).toBe('12')
    expect(slider.attributes('max')).toBe('20')
    expect(wrapper.text()).toContain('14px')
    expect(wrapper.text()).toContain('标准')

    ;(slider.element as HTMLInputElement).value = '19'
    await slider.trigger('input')
    expect(wrapper.emitted('update:editorFontSize')).toEqual([['19']])
    expect(wrapper.emitted('save')).toBeUndefined()
    expect(document.documentElement.style.getPropertyValue('--editor-font-size')).toBe('19px')
    expect(wrapper.text()).toContain('19px')
    expect(wrapper.text()).toContain('舒适')

    await slider.trigger('change')
    expect(wrapper.emitted('save')).toHaveLength(1)
  })

  it('SettingsDialog filters groups by search query', async () => {
    const wrapper = mount(SettingsDialog, {
      global: {
        plugins: [i18n, createPinia()],
        stubs: {
          SettingsAppearance: true,
          SettingsShortcuts: true,
          SettingsBackup: true,
          SettingsCloudBackup: true,
          SettingsSecurity: true,
          SettingsScreenSaver: true,
          SettingsMcp: true,
          SyncDialog: true,
          SyncHistoryDialog: true,
          LogDialog: true,
        },
      },
      props: { modelValue: true },
    })
    await flushPromises()

    const sidebarNav = wrapper.find('nav')
    expect(sidebarNav.findAll('button')).toHaveLength(5)
    expect(sidebarNav.text()).toContain('隐私与护眼')
    expect(sidebarNav.text()).toContain('MCP')

    const search = wrapper.find('input[type="search"]')
    await search.setValue('MCP')
    expect(sidebarNav.findAll('button')).toHaveLength(1)
    expect(sidebarNav.text()).toContain('MCP')

    await search.setValue('不存在的设置项')
    expect(sidebarNav.findAll('button')).toHaveLength(0)
    expect(wrapper.text()).toContain('未找到匹配的设置')

    await search.setValue('')
    expect(sidebarNav.findAll('button')).toHaveLength(5)
  })

  it('SettingsDialog marks the clicked group active and scrolls only the right pane', async () => {
    const scrollTo = vi.fn()
    const wrapper = mount(SettingsDialog, {
      global: {
        plugins: [i18n, createPinia()],
        stubs: {
          SettingsAppearance: true,
          SettingsShortcuts: true,
          SettingsBackup: true,
          SettingsCloudBackup: true,
          SettingsSecurity: true,
          SettingsScreenSaver: true,
          SettingsMcp: true,
          SyncDialog: true,
          SyncHistoryDialog: true,
          LogDialog: true,
        },
      },
      props: { modelValue: true },
    })
    await flushPromises()

    const navButtons = wrapper.find('nav').findAll('button')
    expect(navButtons[0].attributes('aria-current')).toBe('true')
    const contentArea = wrapper.find('.settings-dialog-content-area')
    Object.defineProperty(contentArea.element, 'scrollTo', { value: scrollTo })

    const scrollIntoView = vi.fn()
    Object.defineProperty(HTMLElement.prototype, 'scrollIntoView', {
      value: scrollIntoView,
      configurable: true,
      writable: true,
    })

    await navButtons[2].trigger('click')
    expect(navButtons[2].attributes('aria-current')).toBe('true')
    expect(navButtons[0].attributes('aria-current')).toBeUndefined()
    expect(scrollTo).toHaveBeenCalledTimes(1)
    expect(scrollIntoView).not.toHaveBeenCalled()

    // 右侧手动滚动不应改变左侧 active
    await contentArea.trigger('scroll')
    expect(navButtons[2].attributes('aria-current')).toBe('true')

    // 搜索过滤后 active 落到首个可见分组
    const search = wrapper.find('input[type="search"]')
    await search.setValue('锁屏')
    const filtered = wrapper.find('nav').findAll('button')
    expect(filtered).toHaveLength(1)
    expect(filtered[0].attributes('aria-current')).toBe('true')

    delete (HTMLElement.prototype as { scrollIntoView?: unknown }).scrollIntoView
  })
})
