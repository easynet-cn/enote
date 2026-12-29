/**
 * Vitest 测试配置文件
 *
 * 在每个测试文件运行前执行，用于：
 * - 配置全局测试环境
 * - Mock Tauri API
 * - 配置 Vue Test Utils
 * - 设置测试工具函数
 */

import { vi } from 'vitest'
import { config } from '@vue/test-utils'

// Mock localStorage (jsdom 环境中 localStorage.getItem 可能不是函数)
const store: Record<string, string> = {}
const storageMock = {
  getItem: (key: string) => store[key] ?? null,
  setItem: (key: string, value: string) => {
    store[key] = value
  },
  removeItem: (key: string) => {
    delete store[key]
  },
  clear: () => Object.keys(store).forEach((k) => delete store[k]),
  get length() {
    return Object.keys(store).length
  },
  key: (index: number) => Object.keys(store)[index] ?? null,
}
Object.defineProperty(globalThis, 'localStorage', {
  value: storageMock,
  writable: true,
  configurable: true,
})

// 配置 Vue Test Utils
config.global.stubs = {
  // 禁用 teleport 以避免测试中的问题
  teleport: true,
  // 禁用过渡动画以加快测试速度
  transition: false,
  'transition-group': false,
}

// Mock Tauri invoke API
// @ts-expect-error - Mock module
globalThis.__TAURI__ = {
  invoke: vi.fn().mockResolvedValue(undefined),
}

// i18n 模块加载时会异步调用 @tauri-apps/plugin-os 的 locale()；
// 未显式 mock 该文件时会抛出 unhandled rejection，这里提供全局默认实现。
vi.mock('@tauri-apps/plugin-os', () => ({
  locale: vi.fn().mockResolvedValue('en-US'),
  platform: vi.fn().mockResolvedValue('macos'),
}))

// Mock matchMedia for components that use it
Object.defineProperty(window, 'matchMedia', {
  writable: true,
  value: (query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: () => {},
    removeEventListener: () => {},
    dispatchEvent: () => false,
  }),
})

// Vite define 常量：测试中默认按桌面端运行
Object.defineProperty(globalThis, '__IS_MOBILE__', {
  value: false,
  writable: true,
  configurable: true,
})

// jsdom 未实现 Range 的布局 API，ProseMirror 在 focus/scrollIntoView 时会调用它们
if (typeof Range !== 'undefined' && !Range.prototype.getClientRects) {
  Range.prototype.getClientRects = () =>
    ({
      length: 0,
      item: () => null,
      *[Symbol.iterator]() {
        // 空矩形列表
      },
    }) as unknown as DOMRectList
}
if (typeof Range !== 'undefined' && !Range.prototype.getBoundingClientRect) {
  Range.prototype.getBoundingClientRect = () => new DOMRect(0, 0, 0, 0)
}
if (typeof Element !== 'undefined' && !Element.prototype.scrollIntoView) {
  Element.prototype.scrollIntoView = () => {}
}

// Mock ResizeObserver
class MockResizeObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
}
globalThis.ResizeObserver = MockResizeObserver

// Mock IntersectionObserver
class MockIntersectionObserver {
  observe() {}
  unobserve() {}
  disconnect() {}
}
// @ts-expect-error - Mock class
globalThis.IntersectionObserver = MockIntersectionObserver

export {}
