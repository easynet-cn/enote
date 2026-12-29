import { Extension } from '@tiptap/core'
import { Node as ProseMirrorNode } from '@tiptap/pm/model'
import { Plugin, PluginKey, TextSelection } from '@tiptap/pm/state'
import { Decoration, DecorationSet } from '@tiptap/pm/view'

export interface SearchAndReplaceOptions {
  searchResultClass: string
  currentResultClass: string
  caseSensitive: boolean
}

export interface SearchAndReplaceStorage {
  searchTerm: string
  replaceTerm: string
  results: { from: number; to: number }[]
  currentIndex: number
  caseSensitive: boolean
}

declare module '@tiptap/core' {
  interface Commands<ReturnType> {
    searchAndReplace: {
      setSearchTerm: (searchTerm: string) => ReturnType
      setReplaceTerm: (replaceTerm: string) => ReturnType
      setCaseSensitive: (caseSensitive: boolean) => ReturnType
      nextSearchResult: () => ReturnType
      previousSearchResult: () => ReturnType
      replaceCurrentResult: () => ReturnType
      replaceAllResults: () => ReturnType
      clearSearch: () => ReturnType
    }
  }
}

export const searchAndReplacePluginKey = new PluginKey('searchAndReplace')

// Helper function to find all search results
function findSearchResults(
  doc: ProseMirrorNode,
  searchTerm: string,
  caseSensitive: boolean,
): { from: number; to: number }[] {
  const results: { from: number; to: number }[] = []

  if (!searchTerm) return results

  doc.descendants((node: ProseMirrorNode, pos: number) => {
    if (!node.isText) return

    const text = node.text || ''
    const term = caseSensitive ? searchTerm : searchTerm.toLowerCase()
    const nodeText = caseSensitive ? text : text.toLowerCase()

    let index = nodeText.indexOf(term)
    while (index !== -1) {
      results.push({
        from: pos + index,
        to: pos + index + searchTerm.length,
      })
      index = nodeText.indexOf(term, index + 1)
    }
  })

  return results
}

export const SearchAndReplace = Extension.create<SearchAndReplaceOptions, SearchAndReplaceStorage>({
  name: 'searchAndReplace',

  addOptions() {
    return {
      searchResultClass: 'search-result',
      currentResultClass: 'search-result-current',
      caseSensitive: false,
    }
  },

  addStorage() {
    return {
      searchTerm: '',
      replaceTerm: '',
      results: [],
      currentIndex: 0,
      caseSensitive: this.options.caseSensitive,
    }
  },

  addCommands() {
    return {
      // 命令统一只修改传入的 tr 与 storage，由 TipTap CommandManager 单次 dispatch；
      // 在命令内部调用 editor.view.dispatch 会导致同一 tr 被二次派发并抛出
      // RangeError: Applying a mismatched transaction。
      setSearchTerm:
        (searchTerm: string) =>
        ({ tr }) => {
          this.storage.searchTerm = searchTerm
          this.storage.currentIndex = 0
          this.storage.results = findSearchResults(tr.doc, searchTerm, this.storage.caseSensitive)
          return true
        },

      setReplaceTerm: (replaceTerm: string) => () => {
        this.storage.replaceTerm = replaceTerm
        return true
      },

      setCaseSensitive:
        (caseSensitive: boolean) =>
        ({ tr }) => {
          this.storage.caseSensitive = caseSensitive
          this.storage.currentIndex = 0
          this.storage.results = findSearchResults(tr.doc, this.storage.searchTerm, caseSensitive)
          return true
        },

      nextSearchResult:
        () =>
        ({ tr }) => {
          this.storage.results = findSearchResults(
            tr.doc,
            this.storage.searchTerm,
            this.storage.caseSensitive,
          )
          if (this.storage.results.length === 0) return false

          this.storage.currentIndex = (this.storage.currentIndex + 1) % this.storage.results.length

          const result = this.storage.results[this.storage.currentIndex]
          if (result) {
            tr.setSelection(TextSelection.create(tr.doc, result.from, result.to))
          }

          return true
        },

      previousSearchResult:
        () =>
        ({ tr }) => {
          this.storage.results = findSearchResults(
            tr.doc,
            this.storage.searchTerm,
            this.storage.caseSensitive,
          )
          if (this.storage.results.length === 0) return false

          this.storage.currentIndex =
            (this.storage.currentIndex - 1 + this.storage.results.length) %
            this.storage.results.length

          const result = this.storage.results[this.storage.currentIndex]
          if (result) {
            tr.setSelection(TextSelection.create(tr.doc, result.from, result.to))
          }

          return true
        },

      replaceCurrentResult:
        () =>
        ({ tr }) => {
          const results = findSearchResults(
            tr.doc,
            this.storage.searchTerm,
            this.storage.caseSensitive,
          )
          if (results.length === 0) {
            this.storage.results = []
            this.storage.currentIndex = 0
            return false
          }

          const index = Math.min(this.storage.currentIndex, results.length - 1)
          const result = results[index]!
          tr.insertText(this.storage.replaceTerm, result.from, result.to)

          // 基于替换后的 tr.doc 同步刷新结果，供装饰插件在同一次 dispatch 中使用
          this.storage.results = findSearchResults(
            tr.doc,
            this.storage.searchTerm,
            this.storage.caseSensitive,
          )
          this.storage.currentIndex = Math.min(index, Math.max(0, this.storage.results.length - 1))

          return true
        },

      replaceAllResults:
        () =>
        ({ tr }) => {
          const results = findSearchResults(
            tr.doc,
            this.storage.searchTerm,
            this.storage.caseSensitive,
          )
          if (results.length === 0) {
            this.storage.results = []
            this.storage.currentIndex = 0
            return false
          }

          // 从后往前替换，保证前面的位置偏移不受影响
          for (const result of [...results].reverse()) {
            tr.insertText(this.storage.replaceTerm, result.from, result.to)
          }

          this.storage.results = []
          this.storage.currentIndex = 0

          return true
        },

      clearSearch: () => () => {
        this.storage.searchTerm = ''
        this.storage.replaceTerm = ''
        this.storage.results = []
        this.storage.currentIndex = 0
        return true
      },
    }
  },

  addProseMirrorPlugins() {
    const { storage, options } = this

    return [
      new Plugin({
        key: searchAndReplacePluginKey,
        state: {
          init() {
            return DecorationSet.empty
          },
          apply(_tr, _oldState, _oldEditorState, newEditorState) {
            if (!storage.searchTerm || storage.results.length === 0) {
              return DecorationSet.empty
            }

            const decorations: Decoration[] = []

            for (let i = 0; i < storage.results.length; i++) {
              const result = storage.results[i]
              const isCurrent = i === storage.currentIndex

              decorations.push(
                Decoration.inline(result.from, result.to, {
                  class: isCurrent
                    ? `${options.searchResultClass} ${options.currentResultClass}`
                    : options.searchResultClass,
                }),
              )
            }

            return DecorationSet.create(newEditorState.doc, decorations)
          },
        },
        props: {
          decorations(state) {
            return this.getState(state)
          },
        },
      }),
    ]
  },
})

export default SearchAndReplace
