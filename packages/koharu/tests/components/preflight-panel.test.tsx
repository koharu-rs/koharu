import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { expect, it, vi } from 'vitest'

import { PreflightPanel, useReviewFinding } from '@/components/editor/PreflightPanel'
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
  const note = screen.getByRole('button', { name: /Translation unchanged/ })
  const overflow = screen.getByRole('button', { name: /Text overflows/ })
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

it('filters findings and steps through distinct issues on one layer in both directions', async () => {
  const user = userEvent.setup()
  queryClient.setQueryData(projectKey, { name: 'Book', page: 'p1', pages: [{ id: 'p1' }] })
  const key = [...preflightKey, 'Book']
  const item = {
    page: 'p1',
    layer: 'a',
    number: 1,
    issue: 'overflow',
    severity: 'warning',
    scale: 1,
    role: 'text',
  }
  queryClient.setQueryData(key, [
    item,
    { ...item, issue: 'outsidePage' },
    { ...item, number: 2, layer: 'b', issue: 'unchangedTranslation', severity: 'info' },
  ])
  render(
    <QueryClientProvider client={queryClient}>
      <PreflightPanel />
    </QueryClientProvider>,
  )
  const next = screen.getByRole('button', { name: preflight.next })
  await user.click(next)
  expect(screen.getByText('1/3')).toBeVisible()
  await user.click(next)
  expect(screen.getByText('2/3')).toBeVisible()
  expect(screen.getByRole('button', { pressed: true })).toHaveTextContent(preflight.outsidePage)
  await user.click(screen.getByRole('combobox', { name: preflight.filter }))
  await user.click(await screen.findByRole('option', { name: /^Warning/ }))
  expect(screen.queryByRole('button', { name: /Translation unchanged/ })).toBeNull()
  expect(screen.getByText('2/2')).toBeVisible()
  await user.click(next)
  expect(screen.getByText('1/2')).toBeVisible()
  await user.click(screen.getByRole('button', { name: preflight.previous }))
  expect(screen.getByText('2/2')).toBeVisible()
  expect(useKoharuStore.getState().selectedLayers).toEqual(['a'])
})

it('reveals the requested issue when export returns to an already open filtered panel', async () => {
  const user = userEvent.setup()
  const first = {
    page: 'p1',
    layer: 'a',
    number: 1,
    issue: 'overflow',
    severity: 'warning',
    scale: 1,
    role: 'text',
  } as const
  queryClient.setQueryData(projectKey, { name: 'Book', page: 'p1', pages: [{ id: 'p1' }] })
  queryClient.setQueryData([...preflightKey, 'Book'], [first, { ...first, issue: 'outsidePage' }])
  function Review() {
    const review = useReviewFinding()
    return <button onClick={() => review(first)}>Review</button>
  }
  render(
    <QueryClientProvider client={queryClient}>
      <Review />
      <PreflightPanel />
    </QueryClientProvider>,
  )
  await user.click(screen.getByRole('combobox'))
  await user.click(await screen.findByRole('option', { name: /outside page/ }))
  await user.click(screen.getByRole('button', { name: /outside page/ }))
  await user.click(screen.getByRole('button', { name: 'Review' }))
  expect(screen.getByRole('button', { pressed: true })).toHaveTextContent(preflight.overflow)
  expect(screen.getByText('1/2')).toBeVisible()
})
