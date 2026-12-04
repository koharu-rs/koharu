import { QueryClientProvider } from '@tanstack/react-query'
import { act, fireEvent, render, screen } from '@testing-library/react'
import { expect, it, vi } from 'vitest'

import { CanvasWorkspace } from '@/components/editor/CanvasWorkspace'
import { queryClient } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'

vi.mock('@tauri-apps/api/core', () => ({ Channel: class {}, invoke: vi.fn(async () => null) }))

it('leaves Space to a focused button, and lets go of a hold wherever the focus went', () => {
  useKoharuStore.setState({ tool: 'draw' })
  render(
    <QueryClientProvider client={queryClient}>
      <CanvasWorkspace />
      <button>Other</button>
    </QueryClientProvider>,
  )
  const button = screen.getByRole('button', { name: 'Other' })
  const space = { key: ' ', code: 'Space' }

  fireEvent.keyDown(document.body, space)
  expect(useKoharuStore.getState().tool).toBe('pan')
  act(() => button.focus())
  fireEvent.keyUp(button, space)
  expect(useKoharuStore.getState().tool).toBe('draw')

  expect(fireEvent.keyDown(button, space)).toBe(true)
  expect(fireEvent.keyUp(button, space)).toBe(true)
  expect(useKoharuStore.getState().tool).toBe('draw')
})
