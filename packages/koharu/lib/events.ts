'use client'

import { commands, events, type Change, type Loading, type PageId } from '@koharu/ipc/protocol'
import { toast } from '@koharu/ui/components/toast'

import { useConversation } from './agent'
import { toHex } from './color'
import i18n from './i18n'
import {
  pageKey,
  pagesKey,
  preflightKey,
  projectKey,
  queryClient,
  refresh,
  showError,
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
    listen(events.project, receiveProject),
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
    listen(events.pipeline, (event) => {
      receivePipeline(event)
      // A stopped or failed batch can still have committed pages. Finish with
      // a fresh snapshot even if a change was coalesced or a read is in flight.
      if (event.kind === 'ended') {
        void queryClient.cancelQueries({ queryKey: preflightKey })
        void refresh(preflightKey).catch(() => undefined)
      }
    }),
    listen(events.download, receiveDownload),
    listen(events.chapter, receiveChapter),
  ])
    .then(() => commands.getPipelineEvents())
    .then((runs) => {
      if (active()) receiveRuns(runs)
    })
}

/** An extension's chapter loading into the open project went further, or failed. */
function receiveChapter(loading: Loading): void {
  useKoharuStore.setState({ loading })
  if (loading.error) showError(i18n.t('reader.loadFailed'), loading.error)
}

/** Another project opened, or the open one closed: its selection and its conversation start empty,
 * and no thumbnail is kept, since its pages' revisions aren't. A project told again, after changes
 * the interface missed, is read again, its thumbnails and the pages Story lists too, and its pages'
 * selection starts again from the page shown, as those changes may have taken selected pages away. */
function receiveProject(name: string | null): void {
  const previous = queryClient.getQueryData<ProjectView | null>(projectKey)
  const store = useKoharuStore.getState()
  store.selectPages([])
  useKoharuStore.setState({ preflight: { filter: 'all' } })
  if (previous?.name !== name) {
    store.selectLayers([])
    useConversation.setState(useConversation.getInitialState())
    // A chapter loads only into the project that's open.
    useKoharuStore.setState({ loading: null })
    queryClient.removeQueries({ queryKey: thumbnailKey })
  }
  queryClient.removeQueries({ queryKey: preflightKey })
  if (name === null) {
    queryClient.setQueryData(projectKey, null)
    queryClient.setQueryData(pageKey, null)
  } else {
    void refresh(projectKey, pageKey, pagesKey, thumbnailKey, preflightKey).catch(() => undefined)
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
  void queryClient.cancelQueries({ queryKey: preflightKey })
  void refresh(projectKey, pageKey, preflightKey, ...stories).catch(() => undefined)
}
