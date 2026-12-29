import { inject, onBeforeUnmount, provide, ref, watch, type InjectionKey, type Ref } from 'vue'
import type { Editor } from '@tiptap/vue-3'

const EDITOR_STATE_TICK_KEY: InjectionKey<Ref<number>> = Symbol('editorStateTick')

/**
 * TipTap 的 editor.isActive()/can() 读取的是非响应式状态。
 * 在工具栏树内提供事务/选区变更计数，子组件将其绑定到模板即可实时刷新激活态与禁用态。
 */
export function provideEditorStateTick(editor: Ref<Editor | null | undefined>): Ref<number> {
  const tick = ref(0)
  const bump = () => {
    tick.value += 1
  }

  const bind = (instance: Editor | null | undefined) => {
    instance?.on('transaction', bump)
    instance?.on('selectionUpdate', bump)
  }
  const unbind = (instance: Editor | null | undefined) => {
    instance?.off('transaction', bump)
    instance?.off('selectionUpdate', bump)
  }

  watch(
    editor,
    (next, prev) => {
      unbind(prev)
      bind(next)
      bump()
    },
    { immediate: true },
  )

  onBeforeUnmount(() => unbind(editor.value))
  provide(EDITOR_STATE_TICK_KEY, tick)
  return tick
}

/** 在工具栏子组件中获取共享的编辑器状态计数（独立挂载时返回静态 0） */
export function useEditorStateTick(): Ref<number> {
  return inject(EDITOR_STATE_TICK_KEY, ref(0))
}
