import { QueryClientProvider } from '@tanstack/react-query'
import { act, fireEvent, render } from '@testing-library/react'
import { beforeEach, describe, expect, it, vi } from 'vitest'

import { CanvasWorkspace } from '@/components/editor/CanvasWorkspace'
import { queryClient } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'

vi.mock('@/components/editor/CanvasCommandBar', () => ({ CanvasCommandBar: () => null }))
vi.mock('@/components/editor/ToolBar', () => ({ ToolBar: () => null }))
vi.mock('@/components/editor/StatusBar', () => ({ StatusBar: () => null }))
vi.mock('@/components/editor/TypeBar', () => ({ TypeBar: () => null }))
vi.mock('@/components/editor/FillBar', () => ({ FillBar: () => null }))
vi.mock('@/components/editor/HistoryWindow', () => ({ HistoryWindow: () => null }))
vi.mock('@/lib/queries', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/lib/queries')>()),
  send: vi.fn(),
  usePage: () => ({ data: undefined }),
  useProject: () => ({ data: undefined }),
  usePaste: () => ({ run: vi.fn() }),
}))

const key = { key: '\\', code: 'Backslash' }
const original = () => useKoharuStore.getState().original

describe('Show Original shortcut', () => {
  let now = 0
  beforeEach(() => {
    now = 0
    vi.spyOn(performance, 'now').mockImplementation(() => now)
    vi.spyOn(commands, 'getKeyboard').mockResolvedValue({})
  })

  const mount = () =>
    render(
      <QueryClientProvider client={queryClient}>
        <CanvasWorkspace />
      </QueryClientProvider>,
    )

  it('toggles on quick presses and returns to the translation after a hold', () => {
    mount()
    fireEvent.keyDown(document, key)
    expect(original()).toBe(true)
    now = 100
    fireEvent.keyUp(document, key)
    expect(original()).toBe(true)
    fireEvent.keyDown(document, key)
    now = 200
    fireEvent.keyUp(document, key)
    expect(original()).toBe(false)

    fireEvent.keyDown(document, key)
    now = 600
    fireEvent.keyDown(document, { ...key, repeat: true })
    expect(original()).toBe(true)
    fireEvent.keyUp(document, key)
    expect(original()).toBe(false)
  })

  it('releases a remapped chord after its modifiers or focus change', () => {
    useKoharuStore.setState({ shortcuts: { original: 'mod+q' } })
    const view = mount()
    fireEvent.keyDown(document, { key: 'q', code: 'KeyQ', ctrlKey: true })
    expect(original()).toBe(true)
    now = 400
    const input = document.createElement('input')
    view.container.append(input)
    input.focus()
    fireEvent.keyUp(input, { key: 'q', code: 'KeyQ' })
    expect(original()).toBe(false)
  })

  it('leaves fields, editable content, and canvas typing alone', () => {
    const view = mount()
    for (const tag of ['input', 'textarea', 'select', 'div']) {
      const field = document.createElement(tag)
      // jsdom does not implement HTMLElement.isContentEditable.
      if (tag === 'div') Object.defineProperty(field, 'isContentEditable', { value: true })
      view.container.append(field)
      field.focus()
      fireEvent.keyDown(field, key)
      fireEvent.keyUp(field, key)
      expect(original()).toBe(false)
    }
    act(() =>
      useKoharuStore.setState({
        typing: {} as NonNullable<ReturnType<typeof useKoharuStore.getState>['typing']>,
      }),
    )
    fireEvent.keyDown(document, key)
    fireEvent.keyUp(document, key)
    expect(original()).toBe(false)
  })

  it.each([false, true])('restores %s on blur or unmount during a hold', (initial) => {
    useKoharuStore.setState({ original: initial })
    const view = mount()
    fireEvent.keyDown(document, key)
    now = 400
    fireEvent.blur(window)
    expect(original()).toBe(initial)
    fireEvent.keyUp(document, key)
    expect(original()).toBe(initial)
    fireEvent.keyDown(document, key)
    view.unmount()
    expect(original()).toBe(initial)
  })
})
