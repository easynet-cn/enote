import { onMounted, onUnmounted, nextTick, watch, type Ref } from 'vue'
import Sortable from 'sortablejs'

/**
 * 侧边栏列表拖拽排序（跳过 data-id="0" 的虚拟「全部」项）。
 * 顺序按倒序输出，与后端 sortOrder 约定一致。
 */
export function useSortableTree(
  listRef: Ref<HTMLElement | undefined>,
  enabled: Ref<boolean>,
  onReorder: (orders: [string, number][]) => void,
) {
  let sortable: Sortable | null = null

  const destroy = () => {
    sortable?.destroy()
    sortable = null
  }

  const init = () => {
    destroy()
    if (!listRef.value || !enabled.value) return
    sortable = Sortable.create(listRef.value, {
      animation: 150,
      handle: '.sidebar-item',
      filter: '[data-id="0"]',
      onEnd: () => {
        const items = listRef.value?.querySelectorAll('[data-id]')
        if (!items) return
        const orders: [string, number][] = []
        items.forEach((item, index) => {
          const id = item.getAttribute('data-id')
          if (id && id !== '0') {
            orders.push([id, items.length - index])
          }
        })
        if (orders.length > 0) {
          onReorder(orders)
        }
      },
    })
  }

  watch(enabled, (active) => {
    if (active) {
      nextTick(init)
    } else {
      destroy()
    }
  })

  onMounted(() => {
    if (enabled.value) nextTick(init)
  })

  onUnmounted(destroy)
}
