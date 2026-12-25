'use client'

import { observeElementRect, useVirtualizer } from '@tanstack/react-virtual'
import { Lock } from 'lucide-react'
import { useEffect, useMemo, useRef } from 'react'
import { useTranslation } from 'react-i18next'

import { ReadingNumber } from '@/components/controls/ReadingNumber'
import { foundIn, pieces, useFind, type Search } from '@/lib/find'
import { usePages } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import type { PlainText } from '@koharu/ipc/protocol'
import { ScrollArea } from '@koharu/ui/components/scroll-area'
import { cn } from '@koharu/ui/lib/utils'

/** A row of the list: a page's heading, or a text under its number on the page. */
type Row =
  | { key: string; heading: number; count: number }
  | { key: string; text: PlainText; number: number }

/** The texts found, under their pages, as VS Code's Search lists a file's matches: each with its
 * number on the canvas and what was found in it marked, or, while Replace shows, struck out beside
 * its replacement, so what All will do can be read first. Locked texts, which Replace leaves, are
 * dimmed. A click goes to one and leaves the caret in the field. */
export function FindResults({
  texts,
  found,
  current,
  onPick,
}: {
  texts: PlainText[]
  found: PlainText[]
  current: PlainText | undefined
  onPick: (text: PlainText) => void
}) {
  const { t } = useTranslation()
  const search = useFind()
  const pages = usePages().data
  const setStoryHover = useKoharuStore((state) => state.setStoryHover)
  const rows = useMemo(() => listed(texts, found, pages ?? []), [texts, found, pages])
  const viewport = useRef<HTMLDivElement>(null)
  const virtualizer = useVirtualizer({
    count: rows.length,
    getScrollElement: () => viewport.current,
    getItemKey: (index) => rows[index]?.key ?? index,
    estimateSize: () => 32,
    overscan: 8,
    initialRect: { width: 280, height: 600 },
    observeElementRect: (instance, callback) =>
      observeElementRect(instance, (rect) =>
        callback({ width: rect.width || 280, height: rect.height || 600 }),
      ),
  })

  const at = rows.findIndex((row) => 'text' in row && row.text === current)
  useEffect(() => {
    if (at >= 0) virtualizer.scrollToIndex(at, { align: 'auto' })
  }, [at, virtualizer])

  return (
    <ScrollArea className='min-h-0 flex-1' viewportClassName='p-1' viewportRef={viewport}>
      <div
        role='list'
        aria-label={t('find.results')}
        className='relative w-full'
        style={{ height: virtualizer.getTotalSize() }}
      >
        {virtualizer.getVirtualItems().map((item) => {
          const row = rows[item.index]
          if (!row) return null
          return (
            <div
              key={item.key}
              ref={virtualizer.measureElement}
              role='listitem'
              data-index={item.index}
              className='absolute top-0 left-0 w-full'
              style={{ transform: `translateY(${item.start}px)` }}
            >
              {'heading' in row ? (
                <h3 className='flex justify-between px-1 pt-2 pb-1 text-[10px] font-semibold text-muted-foreground tabular-nums'>
                  <span>{t('navigator.pageNumber', { number: row.heading })}</span>
                  <span className='font-normal'>{row.count}</span>
                </h3>
              ) : (
                <button
                  type='button'
                  aria-current={row.text === current}
                  className={cn(
                    'group flex w-full items-start gap-1.5 rounded-md p-1 text-left text-[12px] leading-4 outline-none hover:bg-muted focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-[current=true]:bg-accent',
                    row.text.locked && 'text-muted-foreground',
                  )}
                  onMouseDown={(event) => event.preventDefault()}
                  onPointerEnter={() => setStoryHover(row.text.layer)}
                  onPointerLeave={() => setStoryHover(null)}
                  onClick={() => onPick(row.text)}
                >
                  <ReadingNumber number={row.number} sfx={row.text.sfx} />
                  <span className='grid min-w-0 flex-1 gap-0.5'>
                    {foundIn(row.text, search).map((part) => (
                      <span
                        key={part}
                        className={cn(
                          'break-words whitespace-pre-wrap',
                          part === 'source' && 'text-muted-foreground',
                        )}
                      >
                        <Marked
                          text={row.text[part] ?? ''}
                          search={search}
                          replaced={search.replacing && !row.text.locked}
                        />
                      </span>
                    ))}
                  </span>
                  {row.text.locked && <Lock className='mt-0.5 size-3 shrink-0' />}
                </button>
              )}
            </div>
          )
        })}
      </div>
    </ScrollArea>
  )
}

/** `text` with what `search` finds marked, or `replaced`: struck out, its replacement after it. */
function Marked({ text, search, replaced }: { text: string; search: Search; replaced: boolean }) {
  return pieces(text, search).map(({ text, hit }, index) => {
    if (!hit) return text
    if (!replaced)
      return (
        <mark
          key={index}
          className='rounded-xs bg-primary/20 text-inherit group-aria-[current=true]:bg-primary group-aria-[current=true]:text-primary-foreground'
        >
          {text}
        </mark>
      )
    return (
      <span key={index}>
        <del className='text-muted-foreground decoration-primary'>{text}</del>
        {search.replacement && (
          <ins className='ml-0.5 rounded-xs bg-primary/20 no-underline'>{search.replacement}</ins>
        )}
      </span>
    )
  })
}

/** The rows `found` makes: each page with any, under its number in the project, then its texts,
 * each numbered among all the page's texts as Story and the canvas number them. */
function listed(texts: PlainText[], found: PlainText[], pages: { id: string }[]): Row[] {
  const numbers = new Map<PlainText, number>()
  const counts = new Map<string, number>()
  for (const text of texts) {
    const number = (counts.get(text.page) ?? 0) + 1
    counts.set(text.page, number)
    numbers.set(text, number)
  }
  return pages.flatMap(({ id }, index): Row[] => {
    const here = found.filter(({ page }) => page === id)
    if (here.length === 0) return []
    return [
      { key: id, heading: index + 1, count: here.length },
      ...here.map((text) => ({ key: text.layer, text, number: numbers.get(text) ?? 0 })),
    ]
  })
}
