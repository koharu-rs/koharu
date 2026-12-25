'use client'

import { create } from 'zustand'

import { commands, type LayerId, type PageId, type PlainText } from '@koharu/ipc/protocol'

import { send } from './queries'
import { useKoharuStore } from './store'

/** What Find looks for, and in which texts, kept while the app runs, as Photoshop keeps its last
 * search. */
export interface Search {
  find: string
  /** Whether Replace shows, its replacement previewed in what's found. */
  replacing: boolean
  replacement: string
  /** A block's original, what texts draw, or both. */
  within: 'both' | 'source' | 'lettering'
  /** The whole project, not only the page shown. */
  everywhere: boolean
  matchCase: boolean
  wholeWord: boolean
}

/** Which way Find goes on from a text. */
export type Way = 'next' | 'previous'

export const useFind = create<Search & { opened: number }>()(() => ({
  /** Not shown at 0, and counts on each time it's asked for, for its field to take the focus. */
  opened: 0,
  find: '',
  replacing: false,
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

/** What `search` looks for, a line break matching either kind. */
function pattern({ find, matchCase, wholeWord }: Search): RegExp {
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

/** The ones of `texts` that `search` finds, in order, `page` being the page shown. */
export function matches(texts: PlainText[], search: Search, page: PageId | null): PlainText[] {
  if (!search.find) return []
  const searched = search.everywhere ? texts : texts.filter((text) => text.page === page)
  return searched.filter((text) => foundIn(text, search).length > 0)
}

/** The parts of `text` that `search` finds something in. */
export function foundIn(text: PlainText, search: Search): ('source' | 'lettering')[] {
  const looked = pattern(search)
  return parts[search.within].filter((part) => (text[part] ?? '').search(looked) >= 0)
}

/** `text` cut where `search` finds something in it, each piece a hit or what lies between. */
export function pieces(text: string, search: Search): { text: string; hit: boolean }[] {
  const cut = [...text.matchAll(pattern(search))]
  const ends = [0, ...cut.map((match) => match.index + match[0].length)]
  return [
    ...cut.flatMap((match, index) => [
      { text: text.slice(ends[index], match.index), hit: false },
      { text: match[0], hit: true },
    ]),
    { text: text.slice(ends.at(-1)), hit: false },
  ].filter((piece) => piece.text !== '')
}

/** The one of `found` next to `from` in `texts`, the way asked, going on around the end. */
export function beside(
  texts: PlainText[],
  found: PlainText[],
  from: number,
  way: Way,
): PlainText | undefined {
  const after = (text: PlainText) => texts.indexOf(text) > from
  const before = (text: PlainText) => texts.indexOf(text) < from
  return way === 'next' ? (found.find(after) ?? found[0]) : (found.findLast(before) ?? found.at(-1))
}

/** The parts of `text` that `search` finds something in, with its replacement there as it's
 * written, a `$` in it too. */
export function reworded(
  text: PlainText,
  search: Search,
): { layer: LayerId; source?: string; lettering?: string } {
  const looked = pattern(search)
  const changed = foundIn(text, search).map((part) => [
    part,
    (text[part] ?? '').replace(looked, () => search.replacement),
  ])
  return { layer: text.layer, ...Object.fromEntries(changed) }
}
