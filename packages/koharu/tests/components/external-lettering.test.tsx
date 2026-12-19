import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'

import { useExternalLettering } from '@/components/app/ExternalLettering'
import { queryClient } from '@/lib/queries'
import type { PageId } from '@koharu/ipc/protocol'
import { Menubar, MenubarContent, MenubarMenu, MenubarTrigger } from '@koharu/ui/components/menubar'

const ask = vi.hoisted(() => vi.fn<(key: string, args?: unknown) => Promise<unknown>>())
vi.mock('@tauri-apps/api/core', async (original) => ({
  ...(await original<typeof import('@tauri-apps/api/core')>()),
  invoke: ask,
}))

const page = '01900000-0000-7000-8000-000000000001' as PageId
const preview = { token: 'token', page, matched: 3, total: 12, missing: [2, 4], resized: true }

function Workflow() {
  const actions = useExternalLettering(page)
  return (
    <>
      <Menubar>
        <MenubarMenu>
          <MenubarTrigger>File</MenubarTrigger>
          <MenubarContent>{actions.menu}</MenubarContent>
        </MenubarMenu>
      </Menubar>
      {actions.dialog}
    </>
  )
}

async function select(label: string) {
  const file = screen.getByRole('menuitem', { name: 'File' })
  const user = userEvent.setup()
  await user.click(file)
  const menu = await screen.findByRole('menuitem', { name: 'External lettering' })
  await user.hover(menu)
  const item = await screen.findByRole('menuitem', { name: label })
  fireEvent.click(item)
}

function show() {
  render(
    <QueryClientProvider client={queryClient}>
      <Workflow />
    </QueryClientProvider>,
  )
}

describe('external lettering menu', () => {
  beforeEach(() => {
    ask.mockReset().mockImplementation(async (key) => {
      if (key === 'import_lettering') return preview
      if (key === 'preview_lettering') return new Uint8Array([137, 80, 78, 71]).buffer
      return undefined
    })
  })

  it('exports through the current page command', async () => {
    show()
    await select('Export lettering on white')
    await waitFor(() => expect(ask).toHaveBeenCalledWith('export_lettering', { page }))
  })

  it('shows a preview and a missing-region notice before allowing apply', async () => {
    show()
    await select('Import translation for preview')
    const dialog = await screen.findByRole('dialog')
    expect(dialog).toHaveTextContent('Matched 3 of 12 areas')
    expect(dialog).toHaveTextContent('No lettering in areas 2, 4')
    expect(screen.getByRole('img', { name: 'Preview translated lettering' })).toBeVisible()
    expect(ask.mock.calls.some(([key]) => key === 'apply_lettering')).toBe(false)
    fireEvent.click(screen.getByRole('button', { name: 'Apply translated lettering' }))
    await waitFor(() =>
      expect(ask).toHaveBeenCalledWith('apply_lettering', { token: preview.token }),
    )
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument())
  })

  it('discards a preview on cancel without applying', async () => {
    show()
    await select('Import translation for preview')
    await screen.findByRole('dialog')
    fireEvent.click(screen.getByRole('button', { name: 'Cancel' }))
    await waitFor(() =>
      expect(ask).toHaveBeenCalledWith('cancel_lettering', { token: preview.token }),
    )
    expect(ask.mock.calls.some(([key]) => key === 'apply_lettering')).toBe(false)
  })

  it('does not open a preview when the native file picker is canceled', async () => {
    ask.mockResolvedValue(undefined).mockResolvedValueOnce(null)
    show()
    await select('Import translation for preview')
    await waitFor(() => expect(ask).toHaveBeenCalledTimes(1))
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  })
})
