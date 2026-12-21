import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import { LetteringExportDialog } from '@/components/app/LetteringExportDialog'

const invoke = vi.hoisted(() => vi.fn(async () => null))
vi.mock('@tauri-apps/api/core', () => ({ invoke }))

function draw() {
  return render(
    <LetteringExportDialog
      open
      onOpenChange={vi.fn()}
      pageId='page'
      selectedIds={['page']}
      total={1}
    />,
  )
}

describe('registration guide export', () => {
  it('keeps the original export unchanged unless the optional marks are chosen', async () => {
    draw()
    const marks = screen.getByRole('checkbox', { name: /Add four registration marks/ })
    expect(marks).not.toBeChecked()
    const button = screen.getByRole('button', { name: /Choose folder and export/i })
    fireEvent.click(button)
    await waitFor(() =>
      expect(invoke).toHaveBeenCalledWith('export_lettering_batch', {
        options: {
          scope: 'current',
          pageIds: ['page'],
          format: 'white',
          overwrite: false,
          registrationMarks: false,
        },
      }),
    )
    await waitFor(() => expect(button).toBeEnabled())
    fireEvent.click(marks)
    fireEvent.click(button)
    await waitFor(() =>
      expect(invoke).toHaveBeenLastCalledWith('export_lettering_batch', {
        options: {
          scope: 'current',
          pageIds: ['page'],
          format: 'white',
          overwrite: false,
          registrationMarks: true,
        },
      }),
    )
  })
})
