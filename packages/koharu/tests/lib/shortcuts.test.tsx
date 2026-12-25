import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import { queryClient } from '@/lib/queries'
import { useShortcut } from '@/lib/shortcuts'
import { commands } from '@koharu/ipc/protocol'

function Undo({ onUndo }: { onUndo: () => void }) {
  useShortcut('undo', onUndo)
  return null
}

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
