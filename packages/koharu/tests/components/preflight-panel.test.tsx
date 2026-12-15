import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { expect, it, vi } from 'vitest'

import { PreflightPanel } from '@/components/editor/PreflightPanel'
import { StatusBar } from '@/components/editor/StatusBar'
import { pageKey, preflightKey, projectKey, queryClient } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { preflight, story } from '@/public/locales/en-US/translation.json'
import { commands } from '@koharu/ipc/protocol'

it('only navigates on request and waits for the page before selecting its text', async () => {
  const shown = Promise.withResolvers<Awaited<ReturnType<typeof commands.show>>>()
  const show = vi.spyOn(commands, 'show').mockImplementation(() => shown.promise)
  queryClient.setQueryData(projectKey, {
    name: 'Book',
    page: 'p1',
    pages: [{ id: 'p1' }, { id: 'p2' }],
  })
  queryClient.setQueryData(
    [...preflightKey, 'Book'],
    [
      {
        page: 'p1',
        layer: 'punct',
        number: 1,
        issue: 'unchangedTranslation',
        severity: 'info',
        role: 'text',
        scale: null,
      },
      {
        page: 'p2',
        layer: 'block',
        number: 2,
        issue: 'overflow',
        severity: 'warning',
        role: 'sfx',
        scale: 0.5,
      },
    ],
  )
  render(
    <QueryClientProvider client={queryClient}>
      <PreflightPanel />
    </QueryClientProvider>,
  )
  expect(show).not.toHaveBeenCalled()
  const [note, overflow] = screen.getAllByRole('button')
  expect(note).toHaveAccessibleName(expect.stringContaining(preflight.info))
  expect(note).not.toHaveTextContent('%')
  expect(overflow).toHaveAccessibleName(expect.stringContaining(preflight.warningLabel))
  expect(overflow).toHaveTextContent(story.sfx)
  expect(overflow).toHaveTextContent('50%')
  fireEvent.click(overflow)
  await waitFor(() => expect(show).toHaveBeenCalledWith('p2', null))
  expect(useKoharuStore.getState().selectedLayers).toEqual([])
  shown.resolve(null)
  await waitFor(() => expect(useKoharuStore.getState().selectedLayers).toEqual(['block']))
  show.mockRestore()
})

it('counts only warnings but keeps notes accessible in the status bar', async () => {
  queryClient.setQueryData(projectKey, { name: 'Book', page: 'p1', pages: [{ id: 'p1' }] })
  queryClient.setQueryData(pageKey, { id: 'p1', size: { width: 100, height: 100 } })
  const key = [...preflightKey, 'Book']
  const note = {
    page: 'p1',
    layer: 'a',
    number: 1,
    issue: 'unchangedTranslation',
    severity: 'info',
    role: 'text',
    scale: null,
  }
  queryClient.setQueryData(key, [note, { ...note, layer: 'b', number: 2, severity: 'warning' }])
  render(
    <QueryClientProvider client={queryClient}>
      <StatusBar onZoomChange={vi.fn()} />
    </QueryClientProvider>,
  )
  expect(screen.getByRole('button', { name: `${preflight.title} · 1` })).toBeVisible()
  queryClient.setQueryData(key, [note])
  fireEvent.click(
    await screen.findByRole('button', { name: `${preflight.title} · ${preflight.info}` }),
  )
  expect(useKoharuStore.getState().panel).toBe('preflight')
  queryClient.setQueryData(key, [])
  await waitFor(() => expect(screen.queryByRole('button')).toBeNull())
})
