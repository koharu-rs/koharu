import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen } from '@testing-library/react'
import { describe, expect, it } from 'vitest'

import { StoryPanel } from '@/components/editor/StoryPanel'
import { pageDataKey, pagesKey, projectKey, queryClient, type ProjectView } from '@/lib/queries'
import type { PageSummary } from '@koharu/ipc/protocol'

function summary(id: string): PageSummary {
  return { id, size: { width: 100, height: 100 }, background: null, texts: 0, translated: 0 }
}

function project(ids: string[]): ProjectView {
  return {
    name: 'Book',
    page: ids[0] ?? null,
    pages: ids.map(summary),
    history: { steps: [], current: 0 },
    meta: {},
    revisions: {},
  }
}

function show(ids: string[]) {
  queryClient.setQueryData(projectKey, project(ids))
  for (const id of ids) {
    queryClient.setQueryData(pageDataKey('Book', id), {
      id,
      size: { width: 100, height: 100 },
      background: null,
      layers: [],
    })
    queryClient.setQueryData([...pagesKey, 'Book', id], [])
  }
}

function Panel({ ids }: { ids: string[] }) {
  show(ids)
  return <StoryPanel />
}

describe('StoryPanel', () => {
  it('stays up when a focused page is removed', () => {
    const view = render(
      <QueryClientProvider client={queryClient}>
        <Panel ids={['p1', 'p2', 'p3']} />
      </QueryClientProvider>,
    )

    fireEvent.focus(screen.getByRole('button', { name: 'Page 3' }))
    view.rerender(
      <QueryClientProvider client={queryClient}>
        <Panel ids={['p1', 'p2']} />
      </QueryClientProvider>,
    )

    expect(screen.getByRole('button', { name: 'Page 1' })).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Page 2' })).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Page 3' })).not.toBeInTheDocument()
  })
})
