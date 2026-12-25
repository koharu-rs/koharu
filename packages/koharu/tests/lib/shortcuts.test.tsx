import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor, within } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import { KoharuApp } from '@/components/app/KoharuApp'
import { queryClient } from '@/lib/queries'
import { useShortcut } from '@/lib/shortcuts'
import { useKoharuStore } from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'

function Undo({ onUndo }: { onUndo: () => void }) {
  useShortcut('undo', onUndo)
  return null
}

describe('the interface zoom', () => {
  it('is one value for its keys and its slider, and leaves a text field its keys', async () => {
    vi.spyOn(commands, 'getKeyboard').mockResolvedValue({})
    const zoomed = vi.spyOn(commands, 'setUiZoom').mockResolvedValue(null)
    useKoharuStore.setState({ settingsOpen: true })
    render(
      <QueryClientProvider client={queryClient}>
        <KoharuApp />
        <input aria-label='field' />
      </QueryClientProvider>,
    )
    const slider = within(screen.getByRole('group', { name: 'Interface zoom' })).getByRole(
      'slider',
      // Without a layout, as in jsdom, the thumb stays hidden.
      { hidden: true },
    )
    const press = (target: Element, code: string) => {
      const keys = { code, ctrlKey: true }
      fireEvent.keyDown(target, keys)
      fireEvent.keyUp(target, keys)
    }
    press(document.body, 'Equal')
    expect(slider).toHaveValue('110')
    await waitFor(() => expect(zoomed).toHaveBeenLastCalledWith(1.1))

    fireEvent.change(slider, { target: { value: '200' } })
    expect(useKoharuStore.getState().uiZoom).toBe(200)
    press(slider, 'Equal')
    expect(useKoharuStore.getState().uiZoom).toBe(200)
    press(screen.getByRole('textbox', { name: 'field' }), 'Minus')
    expect(useKoharuStore.getState().uiZoom).toBe(200)
    press(slider, 'Minus')
    expect(useKoharuStore.getState().uiZoom).toBe(190)
  })
})

describe('a letter shortcut', () => {
  it('takes the letter its key types, or its US key where that types no Latin letter', () => {
    vi.spyOn(commands, 'getKeyboard').mockResolvedValue({})
    const undo = vi.fn()
    render(
      <QueryClientProvider client={queryClient}>
        <Undo onUndo={undo} />
      </QueryClientProvider>,
    )
    const press = (key: string, code: string) => {
      fireEvent.keyDown(document, { key, code, ctrlKey: true })
      fireEvent.keyUp(document, { key, code, ctrlKey: true })
    }
    // Russian types Я on the US Z key.
    press('я', 'KeyZ')
    expect(undo).toHaveBeenCalledTimes(1)
    // AZERTY types W on the US Z key, and Z on the US W key.
    press('w', 'KeyZ')
    expect(undo).toHaveBeenCalledTimes(1)
    press('z', 'KeyW')
    expect(undo).toHaveBeenCalledTimes(2)
  })
})
