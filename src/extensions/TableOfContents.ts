import { Extension } from '@tiptap/core'
import { Node as ProseMirrorNode } from '@tiptap/pm/model'
import { Plugin, PluginKey } from '@tiptap/pm/state'

export interface TocItem {
  id: string
  level: number
  text: string
  pos: number
}

export interface TableOfContentsOptions {
  onUpdate?: (items: TocItem[]) => void
}

export const tableOfContentsPluginKey = new PluginKey('tableOfContents')

/** 从文档同步提取标题目录，避免依赖插件视图首次 update 的时机 */
export function collectTocItems(doc: ProseMirrorNode): TocItem[] {
  const items: TocItem[] = []

  doc.descendants((node, pos) => {
    if (node.type.name === 'heading') {
      const level = node.attrs.level as number
      const text = node.textContent
      const id = `heading-${pos}`

      items.push({
        id,
        level,
        text,
        pos,
      })
    }
  })

  return items
}

export const TableOfContents = Extension.create<TableOfContentsOptions>({
  name: 'tableOfContents',

  addOptions() {
    return {
      onUpdate: undefined,
    }
  },

  addStorage() {
    return {
      items: [] as TocItem[],
    }
  },

  addProseMirrorPlugins() {
    const options = this.options
    const storage = this.storage

    return [
      new Plugin({
        key: tableOfContentsPluginKey,
        view: (view) => {
          const sync = (currentView: typeof view) => {
            const items = collectTocItems(currentView.state.doc)
            storage.items = items
            if (options.onUpdate) {
              options.onUpdate(items)
            }
          }

          // 插件视图创建时立即同步一次，确保初始目录不为空
          sync(view)

          return {
            update: (updatedView) => sync(updatedView),
          }
        },
      }),
    ]
  },
})

export default TableOfContents
