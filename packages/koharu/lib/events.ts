'use client'

import { commands, events, type Change, type Loading, type PageId } from '@koharu/ipc/protocol'
import { toast } from '@koharu/ui/components/toast'

import { useConversation } from './agent'
import { toHex } from './color'
import i18n from './i18n'
import {
  pageDataKey,
  pageKey,
  projectKey,
  queryClient,
  refresh,
  rememberPageEvent,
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
    listen(events.pipeline, receivePipeline),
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
 * the interface missed, is read again, its thumbnails too, and its pages' selection starts again
 * from the page shown, as those changes may have taken selected pages away. */
function receiveProject(name: string | null): void {
  const previous = queryClient.getQueryData<ProjectView | null>(projectKey)
  const store = useKoharuStore.getState()
  store.selectPages([])
  if (previous?.name !== name) {
    store.selectLayers([])
    useConversation.setState(useConversation.getInitialState())
    // A chapter loads only into the project that's open.
    useKoharuStore.setState({ loading: null })
  }
  queryClient.removeQueries({ queryKey: pageKey })
  queryClient.removeQueries({ queryKey: thumbnailKey })
  const filters = { queryKey: projectKey, exact: true }
  if (name === null) {
    void queryClient.cancelQueries(filters)
    queryClient.setQueryData(projectKey, null)
  } else {
    void queryClient.resetQueries(filters).catch(() => undefined)
  }
}

/** Navigation selects the page's cache entry without rereading the rest of the project. */
function receivePage(page: PageId | null): void {
  rememberPageEvent(page)
  const project = queryClient.getQueryData<ProjectView | null>(projectKey)
  if (project) {
    if (project.page !== page) queryClient.setQueryData(projectKey, { ...project, page })
  } else if (page !== null && !queryClient.isFetching({ queryKey: projectKey, exact: true })) {
    void refresh(projectKey).catch(() => undefined)
  }
  if (page !== null && useKoharuStore.getState().selectedPages.length === 0) {
    useKoharuStore.getState().selectPages([page])
  }
}

/** An edit, undo, or redo, from whichever writer: the pages it took away leave the selection, and
 * only pages named by the change need to be read again. */
function receiveChange(change: Change): void {
  const { selectedPages, selectPages } = useKoharuStore.getState()
  const { added, changed, removed, reordered } = change.pages
  const kept = selectedPages.filter((page) => !removed.includes(page))
  if (kept.length < selectedPages.length) selectPages(kept)
  const project = queryClient.getQueryData<ProjectView | null>(projectKey)
  const filters = { queryKey: projectKey, exact: true }
  if (!project) {
    void queryClient.cancelQueries(filters)
    void refresh(projectKey).catch(() => undefined)
    return
  }
  const named = [...added, ...changed]
  // The scene marks every page for a metadata edit. With no pages, history alone can't tell.
  // Cancelling first lets us publish fresh event state after React Query reverts the old read.
  const projectChanged = named.length || removed.length || reordered || !project.pages.length
  if (projectChanged) void queryClient.cancelQueries(filters)
  const revisions = { ...project.revisions }
  for (const page of named) revisions[page] = change.revision
  for (const page of removed) delete revisions[page]
  queryClient.setQueryData<ProjectView>(projectKey, {
    ...project,
    pages: removed.length ? project.pages.filter(({ id }) => !removed.includes(id)) : project.pages,
    history: change.history,
    revisions,
  })
  for (const page of removed) {
    queryClient.removeQueries({ queryKey: pageDataKey(project.name, page), exact: true })
  }
  if (projectChanged) void refresh(projectKey).catch(() => undefined)
  for (const page of named) {
    const filters = { queryKey: pageDataKey(project.name, page), exact: true }
    void queryClient.cancelQueries(filters)
    void queryClient.invalidateQueries(filters).catch(() => undefined)
  }
  // Undo and redo bring a revision back, but not always its thumbnail: the desktop draws the page
  // as it is when the read gets there, which can be after a later change.
  const thumbnails = new Set([...named, ...removed])
  queryClient.removeQueries({
    queryKey: thumbnailKey,
    type: 'inactive',
    predicate: ({ queryKey }) => thumbnails.has(queryKey[1] as PageId),
  })
}
