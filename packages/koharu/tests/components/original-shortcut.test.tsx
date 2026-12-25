import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render } from '@testing-library/react'
import { expect, it, vi } from 'vitest'

import { CanvasWorkspace } from '@/components/editor/CanvasWorkspace'
import { queryClient } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'

it('switches Show Original on a quick press and shows it only while held on a long one', () => {
  let now = 0
  vi.spyOn(performance, 'now').mockImplementation(() => now)
  render(
    <QueryClientProvider client={queryClient}>
      <CanvasWorkspace />
    </QueryClientProvider>,
  )
  const key = { key: '\\', code: 'Backslash' }
  const original = () => useKoharuStore.getState().original
  const press = (milliseconds: number, release: () => void) => {
    fireEvent.keyDown(document, key)
    now += milliseconds
    fireEvent.keyDown(document, key)
    expect(original()).toBe(true)
    release()
    return original()
  }
  const letGo = () => fireEvent.keyUp(document, key)
  expect(press(100, letGo)).toBe(true)
  expect(press(100, letGo)).toBe(false)
  expect(press(400, letGo)).toBe(false)
  expect(press(400, () => fireEvent.blur(window))).toBe(false)
})
