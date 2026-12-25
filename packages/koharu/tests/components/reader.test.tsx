import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { beforeEach, expect, it, vi } from 'vitest'

import { Reader } from '@/components/editor/Reader'
import { projectKey, queryClient } from '@/lib/queries'
import { commands } from '@koharu/ipc/protocol'

function renderReader(region: object | null) {
  const page = (id: string) => ({
    id,
    size: { width: 800, height: 1200 },
    background: { region },
    texts: 0,
    translated: 0,
  })
  queryClient.setQueryDefaults(projectKey, { staleTime: Number.POSITIVE_INFINITY })
  queryClient.setQueryData(projectKey, {
    name: 'Manhwa',
    page: 'one',
    pages: [page('one'), page('two')],
    revisions: {},
  })
  render(
    <QueryClientProvider client={queryClient}>
      <Reader />
    </QueryClientProvider>,
  )
}

beforeEach(() => {
  window.localStorage.removeItem('koharu.reader.strip')
  window.localStorage.removeItem('koharu.reader.smooth')
  // jsdom lays nothing out: the first page observed is near the window, and no other.
  let near = true
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      constructor(private report: (entries: { isIntersecting: boolean }[]) => void) {}
      observe() {
        this.report([{ isIntersecting: near }])
        near = false
      }
      disconnect() {}
    },
  )
  for (const command of ['show', 'fit', 'setViewport'] as const)
    vi.spyOn(commands, command).mockResolvedValue(null)
})

it('joins separate pages once asked, drawing only those near the window', async () => {
  const image = vi.spyOn(commands, 'getPageImage').mockResolvedValue(new ArrayBuffer(1))
  renderReader(null)
  expect(screen.queryByRole('region')).toBeNull()
  fireEvent.click(screen.getByRole('button', { name: 'Long strip' }))
  expect(screen.getByRole('region', { name: 'Long strip' }).children).toHaveLength(2)
  await waitFor(() => expect(image).toHaveBeenCalledWith('one'))
  expect(image).toHaveBeenCalledTimes(1)
  fireEvent.click(screen.getByRole('button', { name: 'Long strip' }))
  expect(screen.queryByRole('region')).toBeNull()
})

it('leaves scrolling to the webview until smooth scrolling is turned on', () => {
  vi.spyOn(commands, 'getPageImage').mockResolvedValue(new ArrayBuffer(1))
  renderReader({ x: 0, y: 0, width: 800, height: 1200 })
  const strip = screen.getByRole('region', { name: 'Long strip' })
  // An event nothing cancels returns true, and the webview scrolls.
  expect(fireEvent.wheel(strip, { deltaY: 100 })).toBe(true)
  fireEvent.click(screen.getByRole('button', { name: 'Smooth scrolling' }))
  expect(fireEvent.wheel(strip, { deltaY: 100 })).toBe(false)
  expect(fireEvent.keyDown(strip, { code: 'Space' })).toBe(false)
  fireEvent.click(screen.getByRole('button', { name: 'Smooth scrolling' }))
  expect(fireEvent.wheel(strip, { deltaY: 100 })).toBe(true)
})

it('scrolls through whole pages, rather than turning them, once asked to scroll smoothly', () => {
  vi.spyOn(commands, 'getPageImage').mockResolvedValue(new ArrayBuffer(1))
  renderReader(null)
  expect(screen.getByRole('button', { name: 'Next page' })).toBeInTheDocument()
  fireEvent.click(screen.getByRole('button', { name: 'Smooth scrolling' }))
  const pages = screen.getByRole('region', { name: 'Read' })
  expect(screen.queryByRole('button', { name: 'Next page' })).toBeNull()
  expect(fireEvent.wheel(pages, { deltaY: 100 })).toBe(false)
  fireEvent.click(screen.getByRole('button', { name: 'Long strip' }))
  expect(screen.getByRole('region', { name: 'Long strip' })).toBeInTheDocument()
})

it('reads a long image cut into pages as a strip from the start', () => {
  vi.spyOn(commands, 'getPageImage').mockResolvedValue(new ArrayBuffer(1))
  renderReader({ x: 0, y: 0, width: 800, height: 1200 })
  expect(screen.getByRole('region', { name: 'Long strip' })).toBeInTheDocument()
  expect(screen.queryByRole('button', { name: 'Long strip' })).toBeNull()
})
