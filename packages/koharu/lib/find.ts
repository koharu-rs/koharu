'use client'

import { create } from 'zustand'

import { commands, type LayerId, type PlainText } from '@koharu/ipc/protocol'

import { send } from './queries'
import { useKoharuStore } from './store'

/** What Find looks for, and in which texts, kept while the app runs, as Photoshop keeps its last
 * search. */
interface Search {
  find: string
  replacement: string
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
  replacement: '',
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

/** The parts of a text each choice of `within` looks in. */
const parts = {
  both: ['source', 'lettering'],
  source: ['source'],
  lettering: ['lettering'],
} as const

/** Where in `texts` the ones `search` finds are, in order, `page` being the page shown. */
export function matches(texts: PlainText[], search: Search, page: string | null): number[] {
  const looked = pattern(search)
  if (!looked) return []
  return texts.flatMap((text, index) =>
    (search.everywhere || text.page === page) &&
    parts[search.within].some((part) => (text[part] ?? '').search(looked) >= 0)
      ? [index]
      : [],
  )
}

/** The parts of `text` that `search` finds something in, with its replacement there as it's
 * written, a `$` in it too. */
export function reworded(
  text: PlainText,
  search: Search,
): { layer: LayerId; source?: string; lettering?: string } {
  const looked = pattern(search)
  const changed = parts[search.within].flatMap((part) => {
    const old = text[part] ?? ''
    const next = looked ? old.replace(looked, () => search.replacement) : old
    return next === old ? [] : [[part, next]]
  })
  return { layer: text.layer, ...Object.fromEntries(changed) }
}
