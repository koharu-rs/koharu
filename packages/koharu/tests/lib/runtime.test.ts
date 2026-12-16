import { act, render, screen, waitFor } from '@testing-library/react'
import { createElement, StrictMode } from 'react'
import { beforeEach, describe, expect, it, vi } from 'vitest'

import Providers from '@/app/providers'
import { usePageStory, usePreflight, useProject } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { commands, events, type Change, type Page, type Preferences } from '@koharu/ipc/protocol'

vi.mock('@tauri-apps/api/core', () => ({
  Channel: class {},
  invoke: vi.fn(),
}))

/** Each event's handlers, as the interface listened. */
const handlers = new Map<string, ((payload: unknown) => void)[]>()

/** Tells `payload` as the desktop would. */
function tell(name: keyof typeof events, payload: unknown): void {
  for (const handler of handlers.get(name) ?? []) handler(payload)
}

const preferences: Preferences = {
  pipeline: {},
  renderer: { styles: { antique: { Latn: { family: 'CCWildWords' } } } },
  agent: {},
  providers: {},
}

/** The desktop with `open` as its open project, empty. */
function desktop(open: () => string | null) {
  vi.spyOn(commands, 'getOpenProject').mockImplementation(async () => open())
  vi.spyOn(commands, 'getShownPage').mockResolvedValue(null)
  vi.spyOn(commands, 'query').mockImplementation(async (query) =>
    query.query === 'get_project'
      ? { id: 'project', version: '1', pages: [], meta: {} }
      : { steps: [], current: 0 },
  )
}

beforeEach(() => {
  handlers.clear()
  for (const name of Object.keys(events) as (keyof typeof events)[]) {
    vi.spyOn(events, name).mockImplementation(async (handler: (payload: never) => void) => {
      handlers.set(name, [...(handlers.get(name) ?? []), handler as (payload: unknown) => void])
      return () => undefined
    })
  }
  vi.spyOn(commands, 'listModels').mockResolvedValue([])
  vi.spyOn(commands, 'getPreferences').mockResolvedValue(preferences)
  vi.spyOn(commands, 'getPipelineEvents').mockResolvedValue([])
})

function ProjectProbe() {
  const project = useProject().data
  return createElement(
    'span',
    null,
    project === undefined ? 'Loading' : (project?.name ?? 'Closed'),
  )
}

describe('Tauri runtime', () => {
  it('reads the project that was open before the interface loaded', async () => {
    desktop(() => 'Book')
    const view = render(createElement(Providers, null, createElement(ProjectProbe)))

    expect(await screen.findByText('Book')).toBeInTheDocument()
    view.unmount()
  })

  it('listens once through Strict Mode effect replay', async () => {
    const runs = vi.spyOn(commands, 'getPipelineEvents').mockResolvedValue([])
    const view = render(
      createElement(StrictMode, null, createElement(Providers, null, createElement('div'))),
    )

    await waitFor(() => expect(runs).toHaveBeenCalledTimes(1))
    expect(handlers.get('pipeline')).toHaveLength(1)
    act(() => {
      tell('pipeline', { kind: 'queued', run: 1, steps: 4 })
      tell('pipeline', { kind: 'started', run: 1, page: 'page', stage: 'detect' })
    })

    expect(useKoharuStore.getState().jobs[1]).toMatchObject({
      state: 'running',
      total: 4,
      stage: 'detect',
    })
    view.unmount()
  })

  it('applies the canvas and download events directly to the store', async () => {
    useKoharuStore.setState({ downloads: {} })
    const view = render(createElement(Providers, null, createElement('div')))
    await waitFor(() => expect(commands.getPipelineEvents).toHaveBeenCalledTimes(1))

    act(() => {
      tell('download', { id: 7, state: 'Running', name: 'model.bin', completed: 25, total: 100 })
      tell('camera', { zoom: 0.5, x: 12, y: 34 })
      tell('selection', ['layer'])
    })
    expect(useKoharuStore.getState().downloads[7]).toMatchObject({ completed: 25, total: 100 })
    expect(useKoharuStore.getState().camera).toEqual({ zoom: 0.5, x: 12, y: 34 })
    expect(useKoharuStore.getState().selectedLayers).toEqual(['layer'])
    view.unmount()
  })

  it('shows a project the desktop tells it opened', async () => {
    let open: string | null = null
    desktop(() => open)
    const view = render(createElement(Providers, null, createElement(ProjectProbe)))
    expect(await screen.findByText('Closed')).toBeInTheDocument()

    open = 'Book'
    act(() => tell('project', 'Book'))

    expect(await screen.findByText('Book')).toBeInTheDocument()
    view.unmount()
  })

  it("drops a page's first Story read that started before a change named the page", async () => {
    desktop(() => 'Book')
    const page = (width: number): Page => ({
      id: 'a',
      size: { width, height: 100 },
      background: null,
      layers: [],
    })
    const stale = Promise.withResolvers<Page>()
    let reads = 0
    vi.mocked(commands.query).mockImplementation(async (request) => {
      if (request.query === 'get_page') return ++reads === 1 ? stale.promise : page(150)
      if (request.query === 'get_story') return []
      if (request.query === 'get_project') return { id: 'book', version: '1', meta: {}, pages: [] }
      return { current: 0, steps: [] }
    })
    function Probe() {
      return createElement('span', null, usePageStory('a').data?.page.size.width ?? 'Loading')
    }
    const view = render(createElement(Providers, null, createElement(Probe)))
    await waitFor(() => expect(reads).toBe(1))

    act(() =>
      tell('change', {
        revision: '2',
        created: [],
        layers: [],
        history: { current: 1, steps: ['resize'] },
        pages: { added: [], changed: ['a'], removed: [], reordered: false },
      } satisfies Change),
    )
    expect(await screen.findByText('150')).toBeInTheDocument()
    await act(async () => stale.resolve(page(100)))

    expect(screen.getByText('150')).toBeInTheDocument()
    expect(reads).toBe(2)
    view.unmount()
  })
})

it.each([
  { kind: 'done' },
  { kind: 'stopped' },
  { kind: 'failed', page: 'p2', stage: 'translate', reason: 'failed' },
])('refreshes Preflight after a $kind batch and ignores an older response', async (outcome) => {
  desktop(() => 'Book')
  const stale = Promise.withResolvers<Awaited<ReturnType<typeof commands.preflight>>>()
  const report = vi
    .spyOn(commands, 'preflight')
    .mockImplementationOnce(() => stale.promise)
    .mockResolvedValueOnce([
      {
        page: 'p1',
        layer: 'a',
        number: 1,
        role: 'text',
        issue: 'overflow',
        scale: 1,
        severity: 'warning',
      },
    ])
    .mockResolvedValue([])
  function Probe() {
    return createElement('span', null, usePreflight().data?.length ?? 'Loading')
  }
  const view = render(createElement(Providers, null, createElement(Probe)))
  await waitFor(() => expect(report).toHaveBeenCalledTimes(1))
  const change = (revision: string) =>
    tell('change', {
      revision,
      created: [],
      layers: [],
      history: { current: 0, steps: [] },
      pages: { added: [], changed: ['p1'], removed: [], reordered: false },
    } satisfies Change)
  act(() => {
    tell('pipeline', { kind: 'queued', run: 1, steps: 2 })
    if (outcome.kind === 'done') {
      change('1')
      change('2')
    }
    tell('pipeline', { kind: 'ended', run: 1, outcome })
  })
  expect(await screen.findByText('1')).toBeVisible()
  await act(async () => stale.resolve([]))
  expect(screen.getByText('1')).toBeVisible()
  act(() => change('3'))
  expect(await screen.findByText('0')).toBeVisible()
  expect(report).toHaveBeenCalledTimes(3)
  view.unmount()
})
