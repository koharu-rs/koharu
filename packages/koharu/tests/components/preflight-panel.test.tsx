import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { expect, it, vi } from 'vitest'

import { PreflightPanel } from '@/components/editor/PreflightPanel'
import { preflightKey, projectKey, queryClient } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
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
    [{ page: 'p2', layer: 'block', number: 2, issue: 'overflow' }],
  )
  render(
    <QueryClientProvider client={queryClient}>
      <PreflightPanel />
    </QueryClientProvider>,
  )
  expect(show).not.toHaveBeenCalled()
  fireEvent.click(screen.getByRole('button'))
  await waitFor(() => expect(show).toHaveBeenCalledWith('p2', null))
  expect(useKoharuStore.getState().selectedLayers).toEqual([])
  shown.resolve(null)
  await waitFor(() => expect(useKoharuStore.getState().selectedLayers).toEqual(['block']))
  show.mockRestore()
})
