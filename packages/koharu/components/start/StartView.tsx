'use client'

import { useMutation, useQuery } from '@tanstack/react-query'
import { defaultRangeExtractor, observeElementRect, useVirtualizer } from '@tanstack/react-virtual'
import {
  FoldHorizontal,
  Folder,
  LayoutGrid,
  Library,
  List,
  Plus,
  Settings,
  Trash2,
  UnfoldHorizontal,
} from 'lucide-react'
import {
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  type CSSProperties,
  type FormEvent,
} from 'react'
import { useTranslation } from 'react-i18next'

import { ListSearch } from '@/components/controls/PickerSearch'
import { CoverImage, CoverZoom, SliderField } from '@/components/start/CoverImage'
import { Gallery } from '@/components/start/Gallery'
import {
  failureText,
  pageKey,
  projectKey,
  projectsKey,
  queryClient,
  refresh,
  useProjects,
} from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogMedia,
  AlertDialogTitle,
} from '@koharu/ui/components/alert-dialog'
import { Button } from '@koharu/ui/components/button'
import { useComboboxFilter } from '@koharu/ui/components/combobox'
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from '@koharu/ui/components/context-menu'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@koharu/ui/components/dialog'
import { Input } from '@koharu/ui/components/input'
import { ScrollArea } from '@koharu/ui/components/scroll-area'
import { ToggleGroup, ToggleGroupItem } from '@koharu/ui/components/toggle-group'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

export function StartView() {
  const { t, i18n } = useTranslation()
  const setSettingsOpen = useKoharuStore((state) => state.setSettingsOpen)
  const galleryOpen = useKoharuStore((state) => state.galleryOpen)
  const setGalleryOpen = useKoharuStore((state) => state.setGalleryOpen)
  const grid = useKoharuStore((state) => state.projectGrid)
  const setGrid = useKoharuStore((state) => state.setProjectGrid)
  const width = useKoharuStore((state) => state.startWidth)
  const setWidth = useKoharuStore((state) => state.setStartWidth)
  const fixedWidth = useKoharuStore((state) => state.fixedWidth)
  const setFixedWidth = useKoharuStore((state) => state.setFixedWidth)
  const zoom = useKoharuStore((state) => state.coverZoom)
  const coverWidth = Math.round((192 * zoom) / 100)
  const panel = useRef<HTMLElement>(null)
  const setReading = useKoharuStore((state) => state.setReading)
  const list = useProjects()
  const projects = list.data ?? []
  // Covers are read again once each time the start view opens, after the editor may have changed
  // a first page, and not when the list is fetched again while it's open, as after a delete.
  const [opened] = useState(Date.now)
  const [query, setQuery] = useState('')
  const filter = useComboboxFilter()
  const matches = projects.filter((project) => filter.contains(project, query))
  const [creating, setCreating] = useState(false)
  const [name, setName] = useState('')
  const [projectToDelete, setProjectToDelete] = useState<string | null>(null)
  // Where the deleted project was, so focus moves to the one that takes its place.
  const deleted = useRef<number | null>(null)
  const creation = useMutation({
    mutationFn: (projectName: string) => commands.create(projectName),
    // The dialog shows why a name was refused.
    meta: { quiet: true },
    onMutate: () => setReading(false),
    onSuccess: async () => {
      await refresh(projectKey, pageKey)
      setCreating(false)
      setName('')
    },
  })
  const opening = useMutation({
    mutationFn: (projectName: string) => commands.open(projectName),
    onMutate: () => setReading(false),
    onSuccess: () => refresh(projectKey, pageKey),
  })
  const deletion = useMutation({
    mutationFn: (projectName: string) => commands.deleteProject(projectName),
    onSuccess: async (_, project) => {
      deleted.current = matches.indexOf(project)
      await refresh(projectsKey)
      // Not the cover of a project made later with the same name.
      queryClient.removeQueries({ queryKey: ['project-cover', project] })
      setProjectToDelete(null)
    },
  })
  const busy = list.isFetching || creation.isPending || opening.isPending || deletion.isPending

  const createProject = (event: FormEvent) => {
    event.preventDefault()
    const projectName = name.trim()
    if (projectName && !busy) creation.mutate(projectName)
  }

  return (
    <>
      {/* The page scrolls only in a window too short for the panel, which otherwise fills the
          window, its list scrolling inside it. */}
      <main className='min-h-0 flex-1 overflow-y-auto bg-[var(--surface-canvas)]'>
        <section
          style={
            {
              '--cover-width': `${coverWidth}px`,
              // A fixed width holds the panel and the gallery, not the header, whose controls,
              // the width's own slider among them, then stay where they are as it changes.
              '--page-width': width === 'fixed' ? `${fixedWidth}px` : 'none',
            } as CSSProperties
          }
          className='flex min-h-full w-full flex-col px-[clamp(16px,3.5vw,96px)] py-[clamp(16px,3vh,40px)]'
          aria-labelledby='start-title'
        >
          {/* The selected tab names the page, so the heading is for screen readers alone. */}
          <h1 id='start-title' className='sr-only'>
            {galleryOpen ? t('gallery.title') : t('start.title')}
          </h1>
          <header className='flex items-center justify-between gap-3'>
            <ToggleGroup
              value={[galleryOpen ? 'gallery' : 'projects']}
              onValueChange={([next]) => next && setGalleryOpen(next === 'gallery')}
              aria-label={t('start.views')}
              className='rounded-lg border border-input bg-background p-0.5'
            >
              <ToggleGroupItem
                value='projects'
                className='h-7 gap-1.5 px-3 text-[11px] text-muted-foreground aria-pressed:bg-primary aria-pressed:text-primary-foreground hover:aria-pressed:bg-primary/90'
              >
                <Folder className='size-3.5' /> {t('start.projectList')}
              </ToggleGroupItem>
              <ToggleGroupItem
                value='gallery'
                className='h-7 gap-1.5 px-3 text-[11px] text-muted-foreground aria-pressed:bg-primary aria-pressed:text-primary-foreground hover:aria-pressed:bg-primary/90'
              >
                <Library className='size-3.5' /> {t('gallery.title')}
              </ToggleGroupItem>
            </ToggleGroup>
            <div className='flex items-center gap-2'>
              {width === 'fixed' && (
                <SliderField
                  label={t('start.fixedWidth')}
                  resetLabel={t('start.resetWidth')}
                  value={fixedWidth}
                  min={640}
                  max={1920}
                  step={40}
                  initial={960}
                  format={(value) =>
                    t('start.widthValue', {
                      width: new Intl.NumberFormat(i18n.language).format(value),
                    })
                  }
                  onChange={setFixedWidth}
                />
              )}
              <ToggleGroup
                value={[width]}
                onValueChange={([next]) => next && setWidth(next === 'fixed' ? 'fixed' : 'full')}
                aria-label={t('start.pageWidth')}
                className='rounded-lg border border-input bg-background p-0.5'
              >
                <Tooltip>
                  <TooltipTrigger
                    render={
                      <ToggleGroupItem
                        value='full'
                        aria-label={t('start.fullWidth')}
                        className='size-7 text-muted-foreground aria-pressed:bg-accent aria-pressed:text-accent-foreground'
                      />
                    }
                  >
                    <UnfoldHorizontal className='size-3.5' />
                  </TooltipTrigger>
                  <TooltipContent side='bottom'>{t('start.fullWidth')}</TooltipContent>
                </Tooltip>
                <Tooltip>
                  <TooltipTrigger
                    render={
                      <ToggleGroupItem
                        value='fixed'
                        aria-label={t('start.fixedWidth')}
                        className='size-7 text-muted-foreground aria-pressed:bg-accent aria-pressed:text-accent-foreground'
                      />
                    }
                  >
                    <FoldHorizontal className='size-3.5' />
                  </TooltipTrigger>
                  <TooltipContent side='bottom'>{t('start.fixedWidth')}</TooltipContent>
                </Tooltip>
              </ToggleGroup>
              <Tooltip>
                <TooltipTrigger
                  render={
                    <Button
                      type='button'
                      variant='ghost'
                      size='icon-sm'
                      className='size-8 shrink-0 text-muted-foreground hover:bg-foreground/[0.05] hover:text-foreground'
                      aria-label={t('menu.settings')}
                      onClick={() => setSettingsOpen(true)}
                    />
                  }
                >
                  <Settings className='size-4' />
                </TooltipTrigger>
                <TooltipContent side='bottom'>{t('menu.settings')}</TooltipContent>
              </Tooltip>
            </div>
          </header>

          {/* A 0 px basis, not flex-1's 0 %, which a column of no set height reads as the
              panel's content, so the panel takes the window's height and its list scrolls. */}
          {galleryOpen && <Gallery />}
          <section
            ref={panel}
            hidden={galleryOpen}
            className='@container mx-auto mt-4 flex min-h-[390px] w-full max-w-(--page-width) min-w-0 grow basis-0 flex-col overflow-hidden rounded-2xl border border-border/80 bg-[var(--surface-panel)]'
            aria-labelledby='project-list-title'
          >
            <header className='flex min-h-14 shrink-0 flex-wrap items-center gap-2 border-b border-border/70 px-5 py-2'>
              <h2 id='project-list-title' className='text-[12px] font-semibold'>
                {t('start.yourProjects')}
              </h2>
              <span className='rounded-full bg-muted px-2 py-0.5 text-[10px] text-muted-foreground tabular-nums'>
                {projects.length}
              </span>
              <div className='ms-auto flex min-w-0 items-center gap-2'>
                {projects.length > 0 && (
                  <>
                    <ListSearch
                      query={query}
                      label={t('start.search')}
                      className='w-[clamp(120px,19cqw,280px)] min-w-0'
                      onChange={setQuery}
                    />
                    {grid && <CoverZoom area={panel} />}
                    <ToggleGroup
                      value={[grid ? 'grid' : 'list']}
                      onValueChange={([next]) => next && setGrid(next === 'grid')}
                      aria-label={t('start.layout')}
                      className='shrink-0 rounded-lg border border-input bg-background p-0.5'
                    >
                      <Tooltip>
                        <TooltipTrigger
                          render={
                            <ToggleGroupItem
                              value='grid'
                              aria-label={t('start.gridView')}
                              className='size-7 text-muted-foreground aria-pressed:bg-accent aria-pressed:text-accent-foreground'
                            />
                          }
                        >
                          <LayoutGrid className='size-3.5' />
                        </TooltipTrigger>
                        <TooltipContent side='bottom'>{t('start.gridView')}</TooltipContent>
                      </Tooltip>
                      <Tooltip>
                        <TooltipTrigger
                          render={
                            <ToggleGroupItem
                              value='list'
                              aria-label={t('start.listView')}
                              className='size-7 text-muted-foreground aria-pressed:bg-accent aria-pressed:text-accent-foreground'
                            />
                          }
                        >
                          <List className='size-3.5' />
                        </TooltipTrigger>
                        <TooltipContent side='bottom'>{t('start.listView')}</TooltipContent>
                      </Tooltip>
                    </ToggleGroup>
                  </>
                )}
                <Button
                  type='button'
                  size='sm'
                  className='h-8 gap-1.5 px-3 text-[11px]'
                  onClick={() => setCreating(true)}
                >
                  <Plus className='size-3.5' />
                  {t('start.newProject')}
                </Button>
              </div>
            </header>

            {/* Outside the scroll area, whose content takes only its children's
                height, so these fill the space under the header; a bottom padding
                as tall as the header centres them on the whole panel. */}
            {list.isFetching && projects.length === 0 ? (
              <p
                className='grid flex-1 place-items-center pb-14 text-[11px] text-muted-foreground'
                aria-busy
              >
                {t('start.loadingProjects')}
              </p>
            ) : projects.length === 0 ? (
              <div className='grid flex-1 place-items-center px-6 pb-14 text-center' role='status'>
                <div>
                  <span className='mx-auto grid size-11 place-items-center rounded-xl bg-muted text-muted-foreground'>
                    <Folder className='size-[18px]' />
                  </span>
                  <p className='mt-3 text-[12px] font-medium'>{t('start.emptyTitle')}</p>
                  <p className='mt-1 text-[11px] leading-4 text-muted-foreground'>
                    {t('start.emptyDescription')}
                  </p>
                </div>
              </div>
            ) : matches.length === 0 ? (
              <p
                className='grid flex-1 place-items-center px-6 pb-14 text-center text-[11px] text-muted-foreground'
                role='status'
              >
                {t('start.noResults')}
              </p>
            ) : (
              // Anew for each query, so a filtered list starts at its top.
              <ProjectList
                key={query}
                projects={matches}
                coverWidth={grid ? coverWidth : 0}
                since={opened}
                hidden={galleryOpen}
                fetching={list.isFetching}
                busy={busy}
                onOpen={(project) => !busy && opening.mutate(project)}
                onDelete={setProjectToDelete}
              />
            )}
          </section>
        </section>
      </main>

      <Dialog
        open={creating}
        onOpenChange={(open) => {
          if (creation.isPending) return
          setCreating(open)
          if (open) return
          setName('')
          creation.reset()
        }}
      >
        <DialogContent className='sm:max-w-xs' showCloseButton={false}>
          <DialogHeader>
            <DialogTitle>{t('start.newProject')}</DialogTitle>
            <DialogDescription className='text-[11px]'>{t('start.storageHint')}</DialogDescription>
          </DialogHeader>
          <form id='new-project' className='grid gap-2' onSubmit={createProject}>
            <label htmlFor='project-name' className='text-[11px] font-medium'>
              {t('start.projectName')}
            </label>
            <Input
              id='project-name'
              value={name}
              onChange={(event) => {
                setName(event.target.value)
                if (creation.isError) creation.reset()
              }}
              placeholder={t('start.projectNamePlaceholder')}
              autoComplete='off'
              readOnly={creation.isPending}
              aria-invalid={creation.isError || undefined}
              aria-describedby={creation.isError ? 'new-project-error' : undefined}
              className='h-9 text-[12px]'
            />
            {creation.isError && (
              <p
                id='new-project-error'
                role='alert'
                className='text-[11px] leading-4 wrap-anywhere text-destructive'
              >
                {failureText(creation.error)}
              </p>
            )}
          </form>
          <DialogFooter>
            <Button
              type='button'
              variant='outline'
              disabled={creation.isPending}
              onClick={() => {
                setCreating(false)
                setName('')
                creation.reset()
              }}
            >
              {t('common.cancel')}
            </Button>
            <Button
              type='submit'
              form='new-project'
              focusableWhenDisabled
              disabled={!name.trim() || busy}
              className='aria-disabled:opacity-50'
            >
              {t('start.create')}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <AlertDialog
        open={projectToDelete !== null}
        onOpenChange={(open) => {
          if (open || busy) return
          setProjectToDelete(null)
        }}
      >
        <AlertDialogContent
          finalFocus={() => {
            const index = deleted.current
            deleted.current = null
            if (index === null) return true
            const rows = document.querySelectorAll<HTMLElement>(
              '[aria-labelledby="project-list-title"] li[aria-posinset]',
            )
            const next = [...rows].find(
              (row) =>
                Number(row.getAttribute('aria-posinset')) ===
                Math.min(index + 1, Number(row.getAttribute('aria-setsize'))),
            )
            return next?.querySelector('button') ?? true
          }}
        >
          <AlertDialogHeader>
            <AlertDialogMedia className='bg-destructive/10 text-destructive'>
              <Trash2 className='size-5' />
            </AlertDialogMedia>
            <AlertDialogTitle>{t('start.deleteTitle')}</AlertDialogTitle>
            <AlertDialogDescription>
              {t('start.deleteDescription', { name: projectToDelete })}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel disabled={busy}>{t('common.cancel')}</AlertDialogCancel>
            <AlertDialogAction
              variant='destructive'
              disabled={busy}
              aria-busy={busy}
              onClick={() => projectToDelete && !busy && deletion.mutate(projectToDelete)}
            >
              {busy ? t('start.deleting') : t('start.deleteAction')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </>
  )
}

/** The projects, each opening on a click. Only the rows in view exist, as a library can hold
 * thousands of projects. */
function ProjectList({
  projects,
  coverWidth,
  since,
  hidden,
  fetching,
  busy,
  onOpen,
  onDelete,
}: {
  projects: string[]
  coverWidth: number
  /** When the start view opened, before which a cover is read again. */
  since: number
  /** Whether the gallery covers the list, which keeps its layout for its return. */
  hidden: boolean
  fetching: boolean
  busy: boolean
  onOpen: (project: string) => void
  onDelete: (project: string) => void
}) {
  const { t } = useTranslation()
  const viewport = useRef<HTMLDivElement>(null)
  const list = useRef<HTMLUListElement>(null)
  const [available, setAvailable] = useState(0)
  useLayoutEffect(() => {
    const element = list.current
    if (!element) return
    // A hidden list measures 0 wide; it keeps the width it had.
    const resize = () => {
      if (element.clientWidth > 0) setAvailable(element.clientWidth)
    }
    resize()
    const observer = new ResizeObserver(resize)
    observer.observe(element)
    return () => observer.disconnect()
  }, [])
  // The project focus is in, which stays mounted while it scrolls out of view, so the keyboard
  // doesn't lose its place.
  const [focused, setFocused] = useState<number | null>(null)

  const grid = coverWidth > 0
  const gap = grid ? 16 : 2
  const padding = grid ? 20 : 8
  const width = Math.min(coverWidth, available || coverWidth)
  const columns = grid ? Math.max(1, Math.floor((available + gap) / (width + gap))) : 1
  // The columns that fit, centred, so what's left over doesn't all fall on one side.
  const offset = grid ? Math.max(0, Math.floor((available - columns * (width + gap) + gap) / 2)) : 0
  const height = grid ? Math.ceil((width * 4) / 3) + 44 : 40
  const virtualizer = useVirtualizer({
    count: projects.length,
    getScrollElement: () => viewport.current,
    getItemKey: (index) => projects[index] ?? index,
    estimateSize: () => height,
    lanes: columns,
    gap,
    paddingStart: padding,
    paddingEnd: padding,
    overscan: grid ? 1 : 8,
    // Hidden behind the gallery, the list measures 0 × 0, which would unmount every row and its
    // cover; it keeps the size it had.
    observeElementRect: (instance, measured) =>
      observeElementRect(instance, (rect) => {
        if (rect.width > 0 || rect.height > 0) measured(rect)
      }),
    rangeExtractor: (range) => {
      const rows = defaultRangeExtractor(range)
      return focused === null || focused >= range.count || rows.includes(focused)
        ? rows
        : [...rows, focused].sort((a, b) => a - b)
    },
  })

  // Keep the first visible project in view when zoom or resizing changes the row layout.
  const stride = height + gap
  const previous = useRef({ columns, stride, anchor: 0, top: 0 })
  // The offset the layout below restored, which the browser may have clamped to the list's end.
  // Scrolling there isn't the user's, and the offset it meant stays.
  const restored = useRef<number | null>(null)
  useEffect(() => {
    const element = viewport.current
    if (!element) return
    const scroll = () => {
      if (element.scrollTop !== restored.current) previous.current.top = element.scrollTop
      restored.current = null
    }
    element.addEventListener('scroll', scroll, { passive: true })
    return () => element.removeEventListener('scroll', scroll)
  }, [])
  useLayoutEffect(() => {
    if (hidden) return
    const old = previous.current
    // Shown again as it was: the browser kept its offset.
    if (old.columns === columns && old.stride === stride) return
    // The offset last scrolled to, as the browser has already clamped scrollTop to a list that
    // got shorter.
    const row = Math.floor(old.top / old.stride)
    // A slider drag can wrap the same project onto many different rows. Replacing
    // it with each row's first project would walk the user back up the library.
    const anchor = row === Math.floor(old.anchor / old.columns) ? old.anchor : row * old.columns
    const top = Math.floor(anchor / columns) * stride
    previous.current = { columns, stride, anchor, top }
    virtualizer.measure()
    // The list takes its new height only when measuring renders it again, after this; give it
    // now, so the offset isn't clamped to the old one.
    if (list.current) list.current.style.height = `${virtualizer.getTotalSize()}px`
    const element = viewport.current
    if (!element) return
    element.scrollTop = top
    restored.current = element.scrollTop
  }, [columns, stride, virtualizer, hidden])

  return (
    <ScrollArea
      viewportRef={viewport}
      className='min-h-0 flex-1'
      viewportClassName={grid ? 'px-5' : 'px-2'}
      aria-busy={fetching}
    >
      <ul
        ref={list}
        aria-label={t('start.projectList')}
        className='relative'
        style={{ height: virtualizer.getTotalSize() }}
      >
        {virtualizer.getVirtualItems().map((row) => {
          const project = projects[row.index]
          if (project === undefined) return null
          return (
            // A right-click on the project offers what its buttons do.
            <ContextMenu key={row.key}>
              <ContextMenuTrigger
                render={
                  <li
                    aria-setsize={projects.length}
                    aria-posinset={row.index + 1}
                    className={
                      grid
                        ? 'group absolute top-0'
                        : 'group absolute inset-x-0 top-0 flex min-w-0 items-center rounded-lg hover:bg-foreground/[0.045]'
                    }
                    style={{
                      transform: `translateY(${row.start}px)`,
                      height,
                      ...(grid && { width, insetInlineStart: offset + row.lane * (width + gap) }),
                    }}
                    onFocus={() => setFocused(row.index)}
                    onBlur={(event) => {
                      if (!event.currentTarget.contains(event.relatedTarget as Node | null))
                        setFocused(null)
                    }}
                  />
                }
              >
                <button
                  type='button'
                  className={
                    grid
                      ? 'block w-full min-w-0 rounded-lg text-start outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-(--surface-panel)'
                      : 'flex h-full min-w-0 flex-1 items-center gap-3 rounded-lg px-3 text-start outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-inset'
                  }
                  aria-disabled={busy || undefined}
                  onClick={() => onOpen(project)}
                >
                  {grid ? (
                    <>
                      <ProjectCover
                        name={project}
                        since={since}
                        scrolling={virtualizer.isScrolling}
                      />
                      <span className='mt-2 line-clamp-2 text-[12px] leading-4 font-medium wrap-anywhere [line-break:strict]'>
                        {project}
                      </span>
                    </>
                  ) : (
                    <>
                      <Folder className='size-4 shrink-0 text-muted-foreground' />
                      <span className='min-w-0 truncate text-[12px] font-medium'>{project}</span>
                    </>
                  )}
                </button>
                <Button
                  type='button'
                  size='icon-sm'
                  variant={grid ? 'secondary' : 'ghost'}
                  className={
                    grid
                      ? 'absolute end-2 top-2 size-7 bg-background/95 opacity-0 shadow-sm group-hover:opacity-100 hover:text-destructive focus-visible:opacity-100 data-disabled:group-hover:opacity-50 data-disabled:hover:text-secondary-foreground data-disabled:focus-visible:opacity-50'
                      : 'me-2 size-7 shrink-0 text-muted-foreground opacity-0 group-hover:opacity-100 hover:text-destructive focus-visible:opacity-100 data-disabled:group-hover:opacity-50 data-disabled:hover:text-muted-foreground data-disabled:focus-visible:opacity-50'
                  }
                  aria-label={t('start.deleteLabel', { name: project })}
                  focusableWhenDisabled
                  disabled={busy}
                  onClick={() => onDelete(project)}
                >
                  <Trash2 strokeWidth={1.5} className='size-3.5' />
                </Button>
              </ContextMenuTrigger>
              <ContextMenuContent className='w-auto min-w-20 border border-border/50 p-0.5 shadow-sm ring-0'>
                <ContextMenuItem
                  variant='destructive'
                  className='min-h-7 gap-1 px-1.5 py-0.5 text-[11px]'
                  disabled={busy}
                  onClick={() => onDelete(project)}
                >
                  <Trash2 className='size-3.5' />
                  {t('start.deleteAction')}
                </ContextMenuItem>
              </ContextMenuContent>
            </ContextMenu>
          )
        })}
      </ul>
    </ScrollArea>
  )
}

/** The covers waiting for one of the two reads the desktop is given at once, in the order their
 * cards asked, which is the list's. The desktop can't cancel a read, so one whose card has gone is
 * never sent. */
const waiting: (() => void)[] = []
let reading = 0

async function readCover(name: string, signal: AbortSignal): Promise<ArrayBuffer | null> {
  if (reading < 2) reading += 1
  else await new Promise<void>((resume) => waiting.push(resume))
  try {
    return signal.aborted ? null : await commands.getProjectCover(name).catch(() => null)
  } finally {
    // The read's slot passes to the first waiting, if any.
    const next = waiting.shift()
    if (next) next()
    else reading -= 1
  }
}

/** Covers shown in place of the none a project answered while it was still writing back, which
 * are asked for again. */
const kept = new WeakSet<ArrayBuffer>()

function ProjectCover({
  name,
  since,
  scrolling,
}: {
  name: string
  since: number
  /** Whether the list is scrolling, which passes too many projects to read each one's scan. */
  scrolling: boolean
}) {
  const bytes = useQuery<ArrayBuffer | null>({
    queryKey: ['project-cover', name],
    enabled: !scrolling,
    // A cover read before the start view opened shows till it's read again. A project with none
    // is asked again each time its card shows, as the desktop has none for a project the editor
    // closed but hasn't finished writing back.
    staleTime: ({ state }) =>
      state.data?.byteLength && !kept.has(state.data) && state.dataUpdatedAt >= since
        ? Number.POSITIVE_INFINITY
        : 0,
    queryFn: async ({ client, queryKey, signal }) => {
      // Reflow can briefly mount rows at the old scroll offset. Let the layout settle
      // before committing to a full image decode in the desktop process.
      await new Promise(requestAnimationFrame)
      if (signal.aborted) return null
      const cover = await readCover(name, signal)
      if (cover?.byteLength) return cover
      // The cover the project had stays, as its none may be the write-back's.
      const shown = client.getQueryData<ArrayBuffer | null>(queryKey)
      if (!shown?.byteLength) return cover
      kept.add(shown)
      return shown
    },
    gcTime: 60_000,
  }).data
  return (
    <span className='grid aspect-[3/4] w-full place-items-center overflow-hidden rounded-lg bg-muted ring-1 ring-border/60 group-hover:ring-2 group-hover:ring-foreground/25'>
      <CoverImage
        bytes={bytes}
        fallback={<Folder className='size-8 text-muted-foreground/60' strokeWidth={1.25} />}
      />
    </span>
  )
}
