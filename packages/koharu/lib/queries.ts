'use client'

import {
  isCancelledError,
  MutationCache,
  MutationObserver,
  QueryCache,
  QueryClient,
  type QueryKey,
  queryOptions,
  useIsMutating,
  useMutation,
  useQuery,
} from '@tanstack/react-query'
import type { ParseKeys } from 'i18next'
import { useDebouncedCallback } from 'use-debounce'

import {
  commands,
  type FontFamily,
  type History,
  type Page,
  type PageId,
  type PageSummary,
  type Preferences,
  type ProjectAnswer,
} from '@koharu/ipc/protocol'
import { toast } from '@koharu/ui/components/toast'

import { storyOrder } from './document'
import i18n from './i18n'
import { useKoharuStore } from './store'

export const projectKey = ['project'] as const
export const pageKey = ['page'] as const
/** Canvas and Story share a page read within the open project. */
export const pageDataKey = (name: string | null, page: PageId | null) =>
  [...pageKey, name, page] as const
/** Each page's thumbnails, by its id and what they show. */
export const thumbnailKey = ['thumbnail'] as const
export const projectsKey = ['projects'] as const
export const fontsKey = ['fonts'] as const
export const preferencesKey = ['preferences'] as const
export const modelsKey = ['models'] as const

/** The open project as the editor lists it: its name, the page the canvas shows, its pages, and
 * its history, read through the scene's own queries. */
export interface ProjectView {
  name: string
  page: PageId | null
  pages: PageSummary[]
  history: History
  /** What the project holds beyond its pages, such as the faces it sets. */
  meta: ProjectAnswer['meta']
  /** Each page's revision when a change last named it, added or changed, which its thumbnail
   * follows whichever page is shown. */
  revisions: Record<PageId, string>
}

declare module '@tanstack/react-query' {
  interface Register {
    /** `activity` is the activity center's row while the mutation runs. */
    mutationMeta: { activity?: ParseKeys }
  }
}

/** An error's toast, whose message copies for a report. */
export function showError(title: string, description: string): void {
  const copy = () =>
    void navigator.clipboard
      .writeText(description)
      .then(() =>
        toast.update(id, { actionProps: { children: i18n.t('common.copied'), onClick: copy } }),
      )
  const id = toast.add({
    type: 'error',
    title,
    description,
    actionProps: { children: i18n.t('common.copy'), onClick: copy },
  })
}

/** A failed command's toast: the desktop rejects with its error's message. */
function report(error: unknown): void {
  if (isCancelledError(error)) return
  showError(
    i18n.t('errors.actionFailed'),
    error instanceof Error
      ? error.message
      : typeof error === 'string'
        ? error
        : i18n.t('errors.unknown'),
  )
}

/** Every command runs as a query or a mutation, whose failure shows here. Commands go to the
 * desktop, not the network, so they run whether or not the browser reports being online. */
export const queryClient = new QueryClient({
  queryCache: new QueryCache({ onError: report }),
  mutationCache: new MutationCache({ onError: report }),
  defaultOptions: {
    queries: {
      networkMode: 'always',
      staleTime: Number.POSITIVE_INFINITY,
      retry: false,
      refetchOnReconnect: false,
      refetchOnWindowFocus: false,
    },
    mutations: { networkMode: 'always' },
  },
})

/** Runs a command whose answer nothing waits on, as a mutation, so a failure shows as any
 * mutation's does. */
export function send<Args extends unknown[]>(
  command: (...args: Args) => Promise<unknown>,
  ...args: Args
): void {
  // TanStack Query never drops a mutation while an observer holds it, and nothing reads a
  // settled command, so let go of it once it settles and let the cache drop it right away.
  const observer = new MutationObserver(queryClient, {
    mutationFn: () => command(...args),
    gcTime: 0,
  })
  void observer
    .mutate()
    .catch(() => undefined)
    .finally(() => observer.reset())
}

let lastPageEvent: { page: PageId | null } | undefined

export function rememberPageEvent(page: PageId | null): void {
  lastPageEvent = { page }
}

const projectQuery = queryOptions({
  queryKey: projectKey,
  queryFn: async ({ signal }): Promise<ProjectView | null> => {
    const cached = queryClient.getQueryData<ProjectView | null>(projectKey)
    if (cached) {
      const { pages, meta } = (await commands.query({ query: 'get_project' })) as ProjectAnswer
      const latest = queryClient.getQueryData<ProjectView | null>(projectKey)
      return latest ? { ...latest, pages, meta } : null
    }
    const beforePageEvent = lastPageEvent
    const name = await commands.getOpenProject()
    signal.throwIfAborted()
    if (name === null) return null
    const [page, project, history] = await Promise.all([
      commands.getShownPage(),
      commands.query({ query: 'get_project' }),
      commands.query({ query: 'get_history' }),
    ])
    return {
      name,
      page: lastPageEvent && lastPageEvent !== beforePageEvent ? lastPageEvent.page : page,
      pages: (project as ProjectAnswer).pages,
      history: history as History,
      meta: (project as ProjectAnswer).meta,
      revisions: {},
    }
  },
})

const pageQuery = (name: string | null, page: PageId | null) =>
  queryOptions({
    queryKey: pageDataKey(name, page),
    queryFn: async (): Promise<Page | null> =>
      name === null || page === null
        ? null
        : ((await commands.query({ query: 'get_page', page })) as Page),
  })

const fontsQuery = queryOptions({
  queryKey: fontsKey,
  queryFn: () => commands.listFonts(),
})

/** The open project, with history and navigation supplied by desktop events. */
export function useProject(enabled = true) {
  return useQuery({ ...projectQuery, enabled })
}

/** The open project's pages, in order. */
export function usePages(enabled = true) {
  return { data: useProject(enabled).data?.pages }
}

/** The page the editor shows, with its layers. */
export function usePage(enabled = true) {
  const { data: shown } = useQuery({
    ...projectQuery,
    enabled,
    select: (project) => [project?.name ?? null, project?.page ?? null] as const,
  })
  const [name, page] = shown ?? [null, null]
  return useQuery({ ...pageQuery(name, page), enabled: enabled && name !== null && page !== null })
}

/** A page with its layers, and its texts in the scene's reading order, as Story lists them. */
const selectStory = (page: Page | null) => (page ? { page, story: storyOrder(page.layers) } : null)

export function usePageStory(page: PageId, enabled = true) {
  const { data: name = null } = useQuery({
    ...projectQuery,
    enabled,
    select: (project) => project?.name ?? null,
  })
  return useQuery({
    ...pageQuery(name, page),
    enabled: enabled && name !== null,
    select: selectStory,
  })
}

export function useFonts(enabled = true) {
  return useQuery({ ...fontsQuery, enabled })
}

/** The preferences as the desktop last read or saved them, which a failed save shows again: a
 * file that can't be written may not read either. */
let stored: Preferences | undefined

export function usePreferences() {
  return useQuery({
    queryKey: preferencesKey,
    queryFn: async () => (stored = await commands.getPreferences()),
    // The cache keeps the very object a save sent, which the save is known by.
    structuralSharing: false,
  })
}

/** Saves the preferences one save after another. Each save shows at once; what the file holds
 * after it, or held before it if it failed, replaces it only while the cache still holds that
 * save, so an answer never undoes a newer edit, saved or still waiting to be. */
export function useSavePreferences() {
  return useMutation({
    mutationKey: preferencesKey,
    scope: { id: 'preferences' },
    mutationFn: (preferences: Preferences) => commands.savePreferences(preferences),
    onMutate: async (preferences) => {
      await queryClient.cancelQueries({ queryKey: preferencesKey })
      queryClient.setQueryData(preferencesKey, preferences)
    },
    onSettled: (saved, _, preferences) => {
      stored = saved ?? stored
      if (queryClient.getQueryData(preferencesKey) === preferences) {
        queryClient.setQueryData(preferencesKey, stored)
      }
    },
  })
}

/** Edits the preferences as a settings page does: each edit shows at once, and saves once the
 * edits pause; `flush` saves one still waiting. */
export function useEditPreferences() {
  const { mutate } = useSavePreferences()
  const save = useDebouncedCallback(mutate, 260, { flushOnExit: true })
  const edit = (preferences: Preferences) => {
    void queryClient.cancelQueries({ queryKey: preferencesKey })
    queryClient.setQueryData(preferencesKey, preferences)
    save(preferences)
  }
  return { edit, flush: save.flush }
}

/** The models the translator and the agent can use. */
export function useModels() {
  return useQuery({ queryKey: modelsKey, queryFn: () => commands.listModels() })
}

/** The projects the start view lists, read again each time it shows. */
export function useProjects() {
  return useQuery({
    queryKey: projectsKey,
    queryFn: () => commands.listProjects(),
    refetchOnMount: 'always',
  })
}

export function useFontPreview(font: FontFamily | undefined, enabled = true) {
  return useQuery({
    queryKey: ['font-preview', font?.name],
    queryFn: async () => {
      if (!font) return null
      try {
        return new Uint8Array(await commands.getFontPreview(font.name))
      } catch {
        return null
      }
    },
    enabled: enabled && font !== undefined,
    gcTime: 5 * 60 * 1000,
  })
}

/** A command the activity center lists by `label` while it runs, busy wherever it's used. */
export function useCommand<Args extends unknown[], Result>(
  key: QueryKey,
  command: (...args: Args) => Promise<Result>,
  label: ParseKeys,
) {
  const busy = useIsMutating({ mutationKey: key }) > 0
  const mutation = useMutation({
    mutationKey: key,
    mutationFn: (args: Args) => command(...args),
    meta: { activity: label },
  })
  return { run: (...args: Args) => mutation.mutate(args), busy }
}

/** Imports pages; the project's change arrives as an event. */
export function useImportPages() {
  const { run, busy } = useCommand(['import-pages'], commands.import, 'navigator.importing')
  return { importPages: run, importing: busy }
}

/** Adds the clipboard's image as a page and shows it, as Photoshop shows what it pastes. */
export function usePaste() {
  return useCommand(
    ['import-pages'],
    async () => {
      const page = await commands.import('clipboard')
      if (page === null) return
      const { selectPages, selectLayers } = useKoharuStore.getState()
      selectPages([page])
      selectLayers([])
      await commands.show(page, null)
    },
    'navigator.importing',
  )
}

/** Joins a read already under way and waits for any newer read of the edited page. */
export async function readPage(): Promise<void> {
  const project = queryClient.getQueryData<ProjectView | null>(projectKey)
  if (!project?.page) return
  const filters = { queryKey: pageDataKey(project.name, project.page), exact: true }
  do await queryClient.refetchQueries(filters, { cancelRefetch: false })
  while (queryClient.isFetching(filters) > 0)
}

export async function refresh(...keys: QueryKey[]): Promise<void> {
  await Promise.all(keys.map((queryKey) => queryClient.invalidateQueries({ queryKey })))
}
