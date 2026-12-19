'use client'

import { create } from 'zustand'

import { commands, type PlainText } from '@koharu/ipc/protocol'

import { send } from './queries'
import { useKoharuStore } from './store'

/** What Find looks for, and in which texts, kept while the app runs, as Photoshop keeps its last
 * search. */
interface Search {
  find: string
  /** A block's original, what texts draw, or both. */
  within: 'both' | 'source' | 'lettering'
  /** The whole project, not only the page shown. */
  everywhere: boolean
  matchCase: boolean
  wholeWord: boolean
}

export const useFind = create<Search & { opened: number }>()(() => ({
  /** Not shown at 0, and counts on each time it's asked for, for its field to take the focus. */
  opened: 0,
  find: '',
  within: 'both',
  everywhere: true,
  matchCase: false,
  wholeWord: false,
}))

/** Shows Find in Story, or puts the caret back in it. Text being typed on the canvas isn't in the
 * project until it's committed, so it's committed first, and its layer selected again. */
export function openFind(): void {
  const { typing, selectLayers, showPanel } = useKoharuStore.getState()
  if (typing) {
    send(commands.select, [])
    useKoharuStore.setState({ canvasSelection: [] })
    selectLayers(typing.layer ? [typing.layer] : [])
  }
  showPanel('story')
  useFind.setState(({ opened }) => ({ opened: opened + 1 }))
}

/** A letter, its accents, a digit, or an underscore, of any script. */
const word = '[\\p{L}\\p{M}\\p{N}_]'

/** What `search` looks for, a line break matching either kind; `null` for an empty one. */
export function pattern({ find, matchCase, wholeWord }: Search): RegExp | null {
  if (!find) return null
  const literal = find
    .split(/\r?\n/)
    .map((line) => line.replace(/[\\^$.*+?()[\]{}|/]/g, '\\$&'))
    .join('\\r?\\n')
  return new RegExp(
    wholeWord ? `(?<!${word})${literal}(?!${word})` : literal,
    matchCase ? 'gu' : 'giu',
  )
}

/** Where in `texts` the ones `search` finds are, in order, `page` being the page shown. */
export function matches(texts: PlainText[], search: Search, page: string | null): number[] {
  const looked = pattern(search)
  if (!looked) return []
  const found = (part: 'source' | 'lettering', text: PlainText) =>
    search.within !== (part === 'source' ? 'lettering' : 'source') &&
    (text[part] ?? '').search(looked) >= 0
  return texts.flatMap((text, index) =>
    (search.everywhere || text.page === page) && (found('source', text) || found('lettering', text))
      ? [index]
      : [],
  )
}
