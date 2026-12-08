'use client'

import {
  commands,
  events,
  type Change,
  type Loading,
  type PageId,
  type Tabs,
} from '@koharu/ipc/protocol'
import { toast } from '@koharu/ui/components/toast'

import { useConversations } from './agent'
import { toHex } from './color'
import i18n from './i18n'
import {
  pageKey,
  pagesKey,
  projectKey,
  queryClient,
  refresh,
  showError,
  tabsKey,
  thumbnailKey,
  type ProjectView,
} from './queries'
import { altLabel } from './shortcuts'
import {
  receiveCanvasSelection,
  receiveDownload,
  receivePickedColor,
  receivePipeline,
  receiveRuns,
  useKoharuStore,
} from './store'

/** Hears what the desktop tells for the interface's life, while `active` holds, which it doesn't
 * while React replays an effect: listening first, then reading the runs so far, so nothing told
 * while they load is missed. */
export function hear(active: () => boolean): Promise<void> {
  const listen = <T>(
    event: (handler: (payload: T) => void) => Promise<unknown>,
    receive: (payload: T) => void,
  ) =>
    event((payload) => {
      if (active()) receive(payload)
    })

  return Promise.all([
    listen(events.change, receiveChange),
    listen(events.projects, receiveProjects),
    listen(events.page, receivePage),
    listen(events.selection, receiveCanvasSelection),
    listen(events.camera, (camera) => useKoharuStore.setState({ camera })),
    listen(events.selectionBounds, (selectionBounds) =>
      useKoharuStore.setState({ selectionBounds }),
    ),
    listen(events.fitScale, (fitScale) => useKoharuStore.setState({ fitScale })),
    listen(events.area, (area) => useKoharuStore.setState({ area })),
    listen(events.typing, (typing) => useKoharuStore.setState({ typing })),
    listen(events.color, (color) => receivePickedColor(toHex(color))),
    listen(events.brushDiameter, (diameter) => {
      const store = useKoharuStore.getState()
      store.setBrush({ ...store.brush, diameter })
    }),
    listen(events.tool, (tool) => useKoharuStore.getState().setTool(tool)),
    listen(events.notice, (notice) =>
      toast.add({ type: 'info', title: i18n.t(`canvas.notice.${notice}`, { alt: altLabel }) }),
    ),
    listen(events.pipeline, receivePipeline),
    listen(events.download, receiveDownload),
    listen(events.chapter, receiveChapter),
  ])
    .then(() => commands.getPipelineEvents())
    .then((runs) => {
      if (active()) receiveRuns(runs)
    })
}

/** An extension's chapter loading into a project went further, or failed. The activity center
 * shows it for the project in front; a failure shows whichever project it is. */
function receiveChapter(loading: Loading): void {
  if (loading.project === queryClient.getQueryData<Tabs>(tabsKey)?.front) {
    useKoharuStore.setState({ loading })
  }
  if (loading.error) showError(i18n.t('reader.loadFailed'), loading.error)
}

/** A project opened, came forward, or closed. A closed project's conversation goes with it, as
 * the desktop's does. Another project in front takes the start view's place; its selection starts
 * empty, and no thumbnail or Story page of a project behind is kept, its own from when it was last
 * in front included, since its pages' revisions aren't. Those of the project it takes the place of
 * stay until its pages take theirs: read again, they'd be asked of the wrong project. A project
 * closing behind the one in front changes only the tabs. The same tabs told again, after changes
 * the interface missed, have the project in front read again, its thumbnails and the pages Story lists too, and its pages'
 * selection starts again from the page shown, as those changes may have taken selected pages
 * away. */
function receiveProjects(tabs: Tabs): void {
  const previous = queryClient.getQueryData<Tabs>(tabsKey)
  queryClient.setQueryData(tabsKey, tabs)
  useConversations.setState(
    (kept) => Object.fromEntries(tabs.open.flatMap(({ id }) => (kept[id] ? [[id, kept[id]]] : []))),
    true,
  )
  const turned = previous?.front !== tabs.front
  if (!turned && previous?.open.length !== tabs.open.length) return
  const store = useKoharuStore.getState()
  store.selectPages([])
  if (turned) {
    store.selectLayers([])
    // A chapter's loading is told again as it goes on.
    useKoharuStore.setState({ loading: null, startOpen: false })
    queryClient.removeQueries({ queryKey: thumbnailKey, type: 'inactive' })
    queryClient.removeQueries({ queryKey: pagesKey, type: 'inactive' })
  }
  if (tabs.front === null) {
    queryClient.setQueryData(projectKey, null)
    queryClient.setQueryData(pageKey, null)
  } else {
    void refresh(projectKey, pageKey, ...(turned ? [] : [pagesKey, thumbnailKey])).catch(
      () => undefined,
    )
  }
}

/** The page the canvas shows. The project is read again too: a read already under way, which a
 * change starts, answers the page shown before, and would land over this one. */
function receivePage(page: PageId | null): void {
  queryClient.setQueryData<ProjectView | null>(projectKey, (project) =>
    project ? { ...project, page } : project,
  )
  if (page !== null && useKoharuStore.getState().selectedPages.length === 0) {
    useKoharuStore.getState().selectPages([page])
  }
  void refresh(projectKey, pageKey).catch(() => undefined)
}

/** An edit, undo, or redo, from whichever writer: the pages it took away leave the selection, and
 * the project and its shown page are read again, and so are the pages it names that Story lists.
 * The scene names every page whose layers, pixels, or styles changed. */
function receiveChange(change: Change): void {
  const { selectedPages, selectPages } = useKoharuStore.getState()
  const kept = selectedPages.filter((page) => !change.pages.removed.includes(page))
  if (kept.length < selectedPages.length) selectPages(kept)
  const named = [...change.pages.added, ...change.pages.changed]
  queryClient.setQueryData<ProjectView | null>(projectKey, (project) =>
    project
      ? {
          ...project,
          history: change.history,
          revisions: {
            ...project.revisions,
            ...Object.fromEntries(named.map((page) => [page, change.revision])),
          },
        }
      : project,
  )
  // Undo and redo bring a revision back, but not always its thumbnail: the desktop draws the page
  // as it is when the read gets there, which can be after a later change.
  queryClient.removeQueries({
    queryKey: thumbnailKey,
    type: 'inactive',
    predicate: ({ queryKey }) => named.includes(queryKey[1] as PageId),
  })
  // A page's first read still under way may answer from before the change, and a refetch would
  // join it rather than start again, so it's dropped first.
  const stories = named.map((page) => [...pagesKey, page])
  for (const queryKey of stories) void queryClient.cancelQueries({ queryKey, exact: true })
  void refresh(projectKey, pageKey, ...stories).catch(() => undefined)
}
