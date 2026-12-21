import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, expect, it, vi } from 'vitest'

import { TitleBar } from '@/components/app/TitleBar'
import { queryClient } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { commands, type Page } from '@koharu/ipc/protocol'

const callNative = vi.hoisted(() => vi.fn())
vi.mock('@tauri-apps/api/core', async (load) => ({ ...(await load<object>()), invoke: callNative }))

const pageId = 'page-1'
const touchupLayer = 'base-touchup'
const region = {
  id: 'detection-1',
  name: 'Bubble',
  x: 20,
  y: 20,
  width: 70,
  height: 70,
  enabled: true,
  dx: 0,
  dy: 0,
  scale: 1,
  fill: null,
  outline: null,
  outlineWidth: 0,
  whiteCore: 'preserve',
  polarity: 'auto',
}
const scene: Page = { id: pageId, size: { width: 400, height: 700 }, background: null, layers: [] }
const view = { width: 400, height: 700, preview: null, staged: true, regions: [region] }
beforeEach(() => {
  vi.spyOn(commands, 'getOpenProject').mockResolvedValue('Synthetic lettering project')
  vi.spyOn(commands, 'getShownPage').mockResolvedValue(pageId)
  vi.spyOn(commands, 'query').mockImplementation(async (query) => {
    switch (query.query) {
      case 'get_project':
        return {
          id: 'test-project',
          version: '1',
          pages: [{ ...scene, texts: 0, translated: 0 }],
          meta: {},
        }
      case 'get_page':
        return scene
      case 'get_history':
        return { current: 0, steps: [] }
      default:
        throw Error(query.query)
    }
  })
  callNative.mockReset().mockImplementation(async (command, args) => {
    if (command === 'lettering_workspace_state') return view
    if (command === 'lettering_workspace_apply') return { ...view, regions: args.regions }
    if (command === 'lettering_workspace_edit_base') return touchupLayer
    return null
  })
})
it('enters native Draw on the touched layer, saves first, and returns through a fresh page query', async () => {
  const user = userEvent.setup()
  useKoharuStore.getState().setOriginal(true)
  render(
    <QueryClientProvider client={queryClient}>
      <TitleBar />
    </QueryClientProvider>,
  )
  await screen.findByText('Synthetic lettering project')
  await user.click(screen.getByRole('menuitem', { name: 'File' }))
  const submenu = await screen.findByRole('menuitem', { name: 'External lettering' })
  await user.hover(submenu)
  fireEvent.click(await screen.findByRole('menuitem', { name: 'Lettering workbench' }))
  const edit = await screen.findByRole('button', { name: 'Edit page base' })
  await waitFor(() => expect(edit).toBeEnabled())
  const mode = screen.getByLabelText('Preview layer')
  fireEvent.change(mode, { target: { value: 'aligned' } })
  await waitFor(() =>
    expect(callNative).toHaveBeenCalledWith('lettering_workspace_reference', {
      pageId,
      translated: true,
      registered: true,
    }),
  )
  fireEvent.change(mode, { target: { value: 'result' } })
  fireEvent.click(screen.getByRole('checkbox', { name: 'Auto-apply' }))
  fireEvent.click(screen.getByRole('button', { name: 'Select none' }))
  fireEvent.click(edit)
  const back = await screen.findByRole('button', { name: 'Back to lettering' })
  const native = callNative.mock.calls.filter(([command]) =>
    command.startsWith('lettering_workspace_'),
  )
  expect(native.map(([command]) => command)).toEqual([
    'lettering_workspace_state',
    'lettering_workspace_reference',
    'lettering_workspace_apply',
    'lettering_workspace_edit_base',
  ])
  expect(native[2][1].regions[0].enabled).toBe(false)
  expect(native[3][1]).toEqual({ pageId, label: 'Lettering base touch-up' })
  expect(useKoharuStore.getState()).toMatchObject({
    selectedLayers: [touchupLayer],
    tool: 'draw',
    original: false,
  })
  fireEvent.click(back)
  await waitFor(() =>
    expect(
      callNative.mock.calls.filter(([command]) => command === 'lettering_workspace_state'),
    ).toHaveLength(2),
  )
  expect(screen.queryByRole('button', { name: 'Back to lettering' })).not.toBeInTheDocument()
})
