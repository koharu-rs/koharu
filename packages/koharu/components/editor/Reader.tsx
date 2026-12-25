'use client'

import { useQuery } from '@tanstack/react-query'
import { ArrowLeftRight, BookOpen, GalleryVertical, Waves } from 'lucide-react'
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type PointerEvent,
  type RefObject,
  type WheelEvent,
} from 'react'
import { useHotkeys } from 'react-hotkeys-hook'
import { useTranslation } from 'react-i18next'
import { useDebounce } from 'use-debounce'

import { useCanvasViewport } from '@/components/editor/CanvasWorkspace'
import { useGallery } from '@/lib/gallery'
import { usePicture } from '@/lib/picture'
import { send, thumbnailKey, useProject } from '@/lib/queries'
import { pressesSpace } from '@/lib/shortcuts'
import {
  commands,
  type FacingPage,
  type PageId,
  type PageSide,
  type PageSummary,
} from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { cn } from '@koharu/ui/lib/utils'

/** How near the bottom, in pixels, the pointer brings up the page indicator. */
const indicatorReach = 80

/** The way pages turn when the chapter doesn't say, a viewer's own choice. */
const directionKey = 'koharu.reader.direction'
type Turning = 'rtl' | 'ltr'
/** How long a glide takes to cover most of what's left, in milliseconds. */
const glideTime = 90

/** A spread: the indexes of the pages it shows side by side, in reading order. */
type Spread = number[]

/** The chapter's `count` pages as a book's spreads: the first page alone when it stands alone, as a
 * cover does, then two at a time. */
function spreads(count: number, firstAlone: boolean): Spread[] {
  const paired: Spread[] = firstAlone && count > 0 ? [[0]] : []
  for (let index = paired.length; index < count; index += 2) {
    paired.push(index + 1 < count ? [index, index + 1] : [index])
  }
  return paired
}

/** Whether a chapter's first page stands alone in a spread: the side it takes is the one a spread
 * begins on its other side, so it has no page beside it. A chapter that doesn't say has its
 * cover alone. */
function standsAlone(side: PageSide | null | undefined, direction: Turning): boolean {
  if (!side) return true
  return direction === 'rtl' ? side === 'left' : side === 'right'
}

function storedDirection(): Turning {
  try {
    return window.localStorage.getItem(directionKey) === 'ltr' ? 'ltr' : 'rtl'
  } catch {
    return 'rtl'
  }
}

/** A viewer's own choice, kept on the device under `key`; off until it's made. */
function useChoice(key: string): [boolean, () => void] {
  const [chosen, setChosen] = useState(() => {
    try {
      return window.localStorage.getItem(key) === 'true'
    } catch {
      return false
    }
  })
  const toggle = () => {
    const next = !chosen
    setChosen(next)
    try {
      window.localStorage.setItem(key, String(next))
    } catch {
      // A viewer without storage keeps it for now only.
    }
  }
  return [chosen, toggle]
}

/** Has the wheel and the scrolling keys glide `list` to where they'd jump it, while `smooth`. */
function useGlide(list: RefObject<HTMLDivElement | null>, smooth: boolean) {
  useEffect(() => {
    const element = list.current
    if (!element || !smooth) return
    let target: number | null = null
    let frame = 0
    const stop = () => {
      cancelAnimationFrame(frame)
      target = null
    }
    const glide = (to: number) => {
      const gliding = target !== null
      target = Math.min(Math.max(to, 0), element.scrollHeight - element.clientHeight)
      if (gliding) return
      let at = element.scrollTop
      let last: number | null = null
      const step = (now: number) => {
        if (target === null) return
        at += (target - at) * (1 - Math.exp(-(now - (last ?? now)) / glideTime))
        last = now
        if (Math.abs(target - at) < 0.5) {
          element.scrollTop = target
          return stop()
        }
        element.scrollTop = at
        frame = requestAnimationFrame(step)
      }
      frame = requestAnimationFrame(step)
    }
    const by = (distance: number) => glide((target ?? element.scrollTop) + distance)
    const wheel = (event: globalThis.WheelEvent) => {
      if (event.ctrlKey) return
      event.preventDefault()
      by(event.deltaY)
    }
    const key = (event: KeyboardEvent) => {
      if (event.ctrlKey || event.metaKey || event.altKey) return
      const page = element.clientHeight * 0.875
      const moves: Record<string, () => void> = {
        ArrowDown: () => by(40),
        ArrowUp: () => by(-40),
        PageDown: () => by(page),
        PageUp: () => by(-page),
        Space: () => by(event.shiftKey ? -page : page),
        Home: () => glide(0),
        End: () => glide(element.scrollHeight),
      }
      const move = moves[event.code]
      if (!move) return
      event.preventDefault()
      move()
    }
    // React's own wheel listener is passive, and couldn't keep the jump from happening.
    element.addEventListener('wheel', wheel, { passive: false })
    element.addEventListener('keydown', key)
    // A press, as on the scroll bar, takes over from a glide.
    element.addEventListener('pointerdown', stop)
    return () => {
      stop()
      element.removeEventListener('wheel', wheel)
      element.removeEventListener('keydown', key)
      element.removeEventListener('pointerdown', stop)
    }
  }, [list, smooth])
}

const toggleProps = {
  size: 'sm',
  variant: 'ghost',
  className:
    'h-6 gap-1 px-2 text-[10px] aria-pressed:bg-foreground/[0.07] aria-pressed:text-foreground',
} as const

/** The reader, with no editing: a webtoon's pages, or any the viewer asks to, as one strip, and
 * others a page or a spread at a time. */
export function Reader() {
  const { t } = useTranslation()
  const project = useProject().data
  const reading = useGallery((state) => (project ? state.readings[project.name] : undefined))
  // A webtoon's strip: a chapter its site calls vertical, or an imported image cut into pages,
  // which show its regions.
  const webtoon =
    reading?.direction === 'vertical' ||
    (project?.pages.some((page) => page.background?.region) ?? false)
  const [preferred, toggleStrip] = useChoice('koharu.reader.strip')
  const [smooth, toggleSmooth] = useChoice('koharu.reader.smooth')
  const joined = webtoon || preferred
  const list = useRef<HTMLDivElement>(null)
  const controls = (
    <>
      {!webtoon && (
        <Button {...toggleProps} aria-pressed={joined} onClick={toggleStrip}>
          <GalleryVertical className='size-3' />
          {t('reader.strip')}
        </Button>
      )}
      <Button
        {...toggleProps}
        aria-pressed={smooth}
        onClick={() => {
          toggleSmooth()
          // Keep scrolling keys on the strip.
          list.current?.focus({ preventScroll: true })
        }}
      >
        <Waves className='size-3' />
        {t('reader.smooth')}
      </Button>
    </>
  )
  // Pages that turn have nothing to scroll, so smooth scrolling lays them out to scroll through.
  return joined || smooth ? (
    <Strip key={String(joined)} list={list} joined={joined} smooth={smooth} controls={controls} />
  ) : (
    <Pages controls={controls} />
  )
}

/** What the reader shows, under a page indicator that stays out of the page's way until the pointer
 * comes near the bottom. */
function Indicated({
  indicator,
  children,
}: React.PropsWithChildren<{ indicator: React.ReactNode }>) {
  const [indicating, setIndicating] = useState(false)
  const point = (event: PointerEvent) => {
    const bottom = event.currentTarget.getBoundingClientRect().bottom
    setIndicating(bottom - event.clientY < indicatorReach)
  }
  return (
    <div
      className='relative h-full min-h-0 bg-transparent'
      onPointerMove={point}
      onPointerLeave={() => setIndicating(false)}
    >
      {children}
      <div
        className={cn(
          'pointer-events-none absolute inset-x-0 bottom-3 flex justify-center transition-opacity duration-150',
          indicating ? 'opacity-100' : 'opacity-0 focus-within:opacity-100',
        )}
      >
        <div
          className={cn(
            'flex items-center gap-2 rounded-full border border-border/60 bg-[var(--surface-panel)]/90 px-3 py-1 text-[10px] text-muted-foreground shadow-sm backdrop-blur',
            indicating && 'pointer-events-auto',
          )}
        >
          {indicator}
        </div>
      </div>
    </div>
  )
}

/** The pages top to bottom, scrolled through: `joined` with no gap, so what a page's edge cuts, such
 * as a balloon, reads whole, or each fit to the window. */
function Strip({
  list,
  joined,
  smooth,
  controls,
}: {
  list: RefObject<HTMLDivElement | null>
  joined: boolean
  smooth: boolean
  controls: React.ReactNode
}) {
  const { t } = useTranslation()
  const project = useProject().data
  const pages = project?.pages ?? []
  useGlide(list, smooth)
  const [at, setAt] = useState(() =>
    Math.max(
      0,
      pages.findIndex((page) => page.id === project?.page),
    ),
  )
  // Opens on the page shown, and takes the keys that scroll.
  useLayoutEffect(() => {
    list.current?.children[at]?.scrollIntoView()
    list.current?.focus({ preventScroll: true })
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [])
  // The page in the middle is the one shown, so the editor opens on it, once scrolling rests.
  const [rested] = useDebounce(pages[at]?.id, 200)
  useEffect(() => {
    if (rested) send(commands.show, rested, null)
  }, [rested])
  const scroll = ({ currentTarget: element }: React.UIEvent<HTMLDivElement>) => {
    const middle = element.scrollTop + element.clientHeight / 2
    const index = Array.from(element.children).findIndex(
      (page) => page instanceof HTMLElement && page.offsetTop + page.offsetHeight > middle,
    )
    if (index >= 0) setAt(index)
  }
  return (
    <Indicated
      indicator={
        <>
          <span className='tabular-nums'>
            {pages.length === 0 ? t('reader.noPages') : `${at + 1} / ${pages.length}`}
          </span>
          {controls}
        </>
      }
    >
      <div
        ref={list}
        role='region'
        aria-label={joined ? t('reader.strip') : t('reader.read')}
        tabIndex={0}
        className='[container-type:size] absolute inset-0 overflow-y-auto bg-[var(--surface-canvas)] outline-none'
        onScroll={scroll}
      >
        {pages.map((page, index) => (
          <StripPage
            key={page.id}
            page={page}
            joined={joined}
            version={project?.revisions[page.id] ?? ''}
            label={String(index + 1)}
          />
        ))}
      </div>
    </Indicated>
  )
}

/** The widest a strip's page shows, in CSS pixels, so a panel fits the window. */
const stripWidth = 640

/** A page of the strip, never stretched past its own width while `joined` and fit to the window
 * otherwise, which keeps its place and draws only near the window. */
function StripPage({
  page,
  joined,
  version,
  label,
}: {
  page: PageSummary
  joined: boolean
  version: string
  label: string
}) {
  const place = useRef<HTMLDivElement>(null)
  const [near, setNear] = useState(false)
  useEffect(() => {
    if (!place.current) return
    const observer = new IntersectionObserver(([entry]) => setNear(entry.isIntersecting), {
      root: place.current.parentElement,
      rootMargin: '100% 0px',
    })
    observer.observe(place.current)
    return () => observer.disconnect()
  }, [])
  const image = useQuery({
    queryKey: [...thumbnailKey, page.id, version, 'full'],
    queryFn: async () => new Uint8Array(await commands.getPageImage(page.id)),
    enabled: near,
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: 60 * 1000,
  }).data
  const source = usePicture(near ? image : null)
  return (
    <div
      ref={place}
      className={cn('mx-auto w-full', !joined && 'mb-2 last:mb-0')}
      style={{
        maxWidth: joined
          ? Math.min(page.size.width, stripWidth)
          : `calc(100cqh * ${page.size.width / page.size.height})`,
        aspectRatio: `${page.size.width} / ${page.size.height}`,
      }}
    >
      {source && (
        // eslint-disable-next-line @next/next/no-img-element
        <img src={source} alt={label} draggable={false} className='block size-full' />
      )}
    </div>
  )
}

/** The open project's pages fit to the window, two at a time as a book's spread while
 * the window is wider than tall, with no editing. Keys, clicks on either half, and the wheel turn
 * pages, in the chapter's direction. */
function Pages({ controls }: { controls: React.ReactNode }) {
  const { t } = useTranslation()
  const surface = useRef<HTMLDivElement>(null)
  useCanvasViewport(surface)
  const project = useProject().data
  const pages = project?.pages ?? []
  const index = pages.findIndex((page) => page.id === project?.page)
  const reading = useGallery((state) => (project ? state.readings[project.name] : undefined))
  const [preferred, setPreferred] = useState<Turning>(storedDirection)
  // A chapter's own direction wins; a vertical one is a strip, whose pages don't turn.
  const direction = (reading?.direction as Turning | null | undefined) ?? preferred
  // What a click on the left half and on the right half turns by.
  const [left, right] = direction === 'rtl' ? [1, -1] : [-1, 1]

  const [wide, setWide] = useState(false)
  // Measured before the reader first paints, so it asks for its spread with its layout.
  useLayoutEffect(() => {
    const element = surface.current
    if (!element) return
    const measure = () => {
      const { width, height } = element.getBoundingClientRect()
      setWide(width > height)
    }
    measure()
    const observer = new ResizeObserver(measure)
    observer.observe(element)
    return () => observer.disconnect()
  }, [])
  const [shifted, setShifted] = useState(false)
  const firstAlone = standsAlone(reading?.firstPage, direction) !== shifted
  // Two pages show side by side while the reader is wider than tall.
  const spreadsShown = wide ? spreads(pages.length, firstAlone) : pages.map((_, page) => [page])
  const at = spreadsShown.findIndex((spread) => spread.includes(index))

  // A spread shows its first page, with the next facing it: on its left as Japanese manga reads.
  const facing = (spread: Spread): FacingPage | null => {
    const page = spread[1] === undefined ? undefined : pages[spread[1]]
    return page ? { page: page.id, side: direction === 'rtl' ? 'left' : 'right' } : null
  }
  const sent = useRef<{ page: PageId; facing: string | null } | null>(null)
  const show = (spread: Spread | undefined) => {
    const page = spread && pages[spread[0]]
    if (!page) return
    const beside = facing(spread)
    sent.current = { page: page.id, facing: beside && `${beside.page}:${beside.side}` }
    send(commands.show, page.id, beside)
  }
  const turn = (by: number) => show(spreadsShown[at + by])
  // The spread holding the page shown, which another page shown from elsewhere moves to; the
  // canvas's facing page goes with any other show.
  const spread = spreadsShown[at]
  const wanted = spread && facing(spread)
  const wantedKey = wanted ? `${wanted.page}:${wanted.side}` : null
  const first = spread && pages[spread[0]]?.id
  useEffect(() => {
    if (!project?.page || !first) return
    const shownFacing = sent.current?.page === project.page ? sent.current.facing : null
    if (first === project.page && wantedKey === shownFacing) return
    show(spread)
  })
  // Leaving, the project shows the page alone again, as the editor does; the canvas dropped the
  // facing page with this element.
  useEffect(
    () => () => {
      const shown = sent.current
      if (shown?.facing) send(commands.show, shown.page, null)
    },
    [],
  )
  // The page shown fits the window, as a reader shows each page whole.
  useEffect(() => {
    if (project?.page) send(commands.fit)
  }, [project?.page])

  const forwardKey = direction === 'rtl' ? 'arrowleft' : 'arrowright'
  const backwardKey = direction === 'rtl' ? 'arrowright' : 'arrowleft'
  useHotkeys([forwardKey, 'arrowdown', 'pagedown'], () => turn(1), { preventDefault: true })
  useHotkeys('space', () => turn(1), { preventDefault: true, ignoreEventWhen: pressesSpace })
  useHotkeys([backwardKey, 'arrowup', 'pageup'], () => turn(-1), { preventDefault: true })
  useHotkeys('home', () => show(spreadsShown[0]), { preventDefault: true })
  useHotkeys('end', () => show(spreadsShown.at(-1)), { preventDefault: true })

  // One turn for each wheel gesture, not each of its events.
  const wheeling = useRef(0)
  const wheel = (event: WheelEvent) => {
    const now = performance.now()
    if (now - wheeling.current < 250 || Math.abs(event.deltaY) < 4) return
    wheeling.current = now
    turn(event.deltaY > 0 ? 1 : -1)
  }

  const flip = () => {
    const next: Turning = preferred === 'rtl' ? 'ltr' : 'rtl'
    setPreferred(next)
    try {
      window.localStorage.setItem(directionKey, next)
    } catch {
      // A viewer without storage keeps it for now only.
    }
  }

  return (
    <Indicated
      indicator={
        <>
          <span className='tabular-nums'>
            {pages.length === 0
              ? t('reader.noPages')
              : `${spread && spread.length > 1 ? `${spread[0] + 1}–${spread[1] + 1}` : index + 1} / ${pages.length}`}
          </span>
          {wide && (
            <Button
              size='sm'
              variant='ghost'
              className='h-6 gap-1 px-2 text-[10px] aria-pressed:bg-foreground/[0.07] aria-pressed:text-foreground'
              aria-pressed={firstAlone}
              onClick={() => setShifted(!shifted)}
            >
              <BookOpen className='size-3' />
              {t('reader.coverAlone')}
            </Button>
          )}
          {!reading?.direction && (
            <Button size='sm' variant='ghost' className='h-6 gap-1 px-2 text-[10px]' onClick={flip}>
              <ArrowLeftRight className='size-3' />
              {preferred === 'rtl' ? t('reader.rtl') : t('reader.ltr')}
            </Button>
          )}
          {controls}
        </>
      }
    >
      <div ref={surface} className='absolute inset-0' onWheel={wheel}>
        {/* The halves turn pages. Painted all but invisibly, so the pointer is the interface's,
            not the canvas's, and reading never edits. */}
        <button
          type='button'
          aria-label={left > 0 ? t('reader.next') : t('reader.previous')}
          className='absolute inset-y-0 left-0 w-1/2 cursor-default bg-black/[0.004] outline-none'
          onClick={() => turn(left)}
        />
        <button
          type='button'
          aria-label={right > 0 ? t('reader.next') : t('reader.previous')}
          className='absolute inset-y-0 right-0 w-1/2 cursor-default bg-black/[0.004] outline-none'
          onClick={() => turn(right)}
        />
      </div>
    </Indicated>
  )
}
