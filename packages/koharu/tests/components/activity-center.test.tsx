import { QueryClientProvider } from '@tanstack/react-query'
import { act, render, screen } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { ActivityCenter } from '@/components/editor/ActivityCenter'
import { queryClient } from '@/lib/queries'
import { receiveDownload } from '@/lib/store'
import translations from '@/public/locales/en-US/translation.json'

const model = { id: 1, name: 'model.gguf', total: 6.8e9, state: 'Running' as const }
const waiting = translations.activity.waitingForConnection

function show() {
  render(
    <QueryClientProvider client={queryClient}>
      <ActivityCenter />
    </QueryClientProvider>,
  )
}

/** A second passes, in which each of `downloads` is told. */
function second(...downloads: Parameters<typeof receiveDownload>[0][]) {
  act(() => downloads.forEach(receiveDownload))
  act(() => void vi.advanceTimersByTime(1000))
}

describe('a download under way', () => {
  beforeEach(() => {
    vi.useFakeTimers()
  })
  afterEach(() => {
    vi.useRealTimers()
  })

  it('takes turns between the amount and the time left, and waits once nothing arrives', () => {
    receiveDownload({ ...model, completed: 1.4e9 })
    show()
    let completed = 1.4e9
    const amount = () => screen.getByText(/6\.8 GB/)
    const left = () => amount().nextElementSibling

    for (let passed = 0; passed < 5; passed++) second({ ...model, completed: (completed += 3.2e6) })
    expect(screen.getByText('3.2 MB/s')).toBeInTheDocument()
    expect(amount()).toHaveAttribute('aria-hidden', 'false')
    expect(left()).toHaveAttribute('aria-hidden', 'true')

    second({ ...model, completed: (completed += 3.2e6) })
    expect(amount()).toHaveAttribute('aria-hidden', 'true')
    expect(left()).toHaveAttribute('aria-hidden', 'false')
    expect(left()).toHaveTextContent(/28 min/)

    for (let idle = 0; idle < 3; idle++) second()
    expect(screen.getByText(waiting)).toBeInTheDocument()
    expect(screen.queryByText('3.2 MB/s')).not.toBeInTheDocument()
    expect(amount()).toHaveAttribute('aria-hidden', 'true')
    expect(left()).toHaveAttribute('aria-hidden', 'true')

    second({ ...model, completed: (completed += 3.2e6) })
    expect(screen.queryByText(waiting)).not.toBeInTheDocument()
  })

  it('counts the last bytes of a file that finishes beside another', () => {
    const other = { id: 2, name: 'other.gguf', total: 1e9, state: 'Running' as const }
    receiveDownload({ ...model, completed: 0 })
    receiveDownload({ ...other, completed: 1e9 - 2e6 })
    show()
    second({ ...model, completed: 1e6 }, { ...other, completed: 1e9, state: 'Finished' })
    expect(screen.getByText('3.0 MB/s')).toBeInTheDocument()
  })
})
