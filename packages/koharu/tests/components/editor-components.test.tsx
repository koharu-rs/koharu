import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render as testingRender, screen, waitFor } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { StrictMode, type ReactNode } from 'react'
import { describe, expect, it, vi } from 'vitest'

import { TitleBar } from '@/components/app/TitleBar'
import { WindowControls } from '@/components/app/WindowChrome'
import { pageKey, projectKey, queryClient } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'

const nativeWindow = vi.hoisted(() => ({
  close: vi.fn(async () => undefined),
  isMaximized: vi.fn(async () => false),
  minimize: vi.fn(async () => undefined),
  onResized: vi.fn(async () => () => undefined),
  startResizeDragging: vi.fn(async () => undefined),
  toggleMaximize: vi.fn(async () => undefined),
}))
const nativeOpenUrl = vi.hoisted(() => vi.fn(async () => undefined))
const nativeGetVersion = vi.hoisted(() => vi.fn(async () => '0.62.0'))

vi.mock('@tauri-apps/api/window', () => ({ getCurrentWindow: () => nativeWindow }))
vi.mock('@tauri-apps/api/app', () => ({ getVersion: nativeGetVersion }))
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: nativeOpenUrl }))

function render(ui: ReactNode) {
  return testingRender(<QueryClientProvider client={queryClient}>{ui}</QueryClientProvider>)
}

describe('window chrome', () => {
  it('registers one native resize listener in React strict mode', async () => {
    const unlisten = vi.fn()
    nativeWindow.onResized.mockClear()
    nativeWindow.onResized.mockResolvedValueOnce(unlisten)

    const view = render(
      <StrictMode>
        <WindowControls />
      </StrictMode>,
    )

    await waitFor(() => expect(nativeWindow.onResized).toHaveBeenCalledTimes(1))
    view.unmount()
    await waitFor(() => expect(unlisten).toHaveBeenCalledTimes(1))
  })

  it('starts native resize dragging from every frameless window edge', () => {
    nativeWindow.startResizeDragging.mockClear()
    const view = render(<WindowControls />)
    const directions = [
      'North',
      'South',
      'East',
      'West',
      'NorthEast',
      'NorthWest',
      'SouthEast',
      'SouthWest',
    ]

    for (const direction of directions) {
      fireEvent.pointerDown(
        view.container.querySelector(`[data-window-resize-handle="${direction}"]`)!,
        { button: 0 },
      )
    }

    expect(nativeWindow.startResizeDragging.mock.calls).toEqual(
      directions.map((direction) => [direction]),
    )
  })

  it('removes resize handles while the window is maximized', async () => {
    nativeWindow.isMaximized.mockResolvedValueOnce(true)
    const view = render(<WindowControls />)

    await waitFor(() =>
      expect(view.container.querySelector('[data-window-resize-handle]')).not.toBeInTheDocument(),
    )
  })

  it('opens community links through the Tauri opener plugin', async () => {
    nativeOpenUrl.mockClear()
    const user = userEvent.setup()
    render(<TitleBar />)

    await user.click(screen.getByRole('menuitem', { name: 'Help' }))
    fireEvent.click(await screen.findByRole('menuitem', { name: 'Discord' }))
    expect(nativeOpenUrl).toHaveBeenLastCalledWith('https://discord.gg/mHvHkxGnUY')

    await user.click(screen.getByRole('menuitem', { name: 'Help' }))
    fireEvent.click(await screen.findByRole('menuitem', { name: 'GitHub' }))
    expect(nativeOpenUrl).toHaveBeenLastCalledWith('https://github.com/koharu-rs/koharu')
  })

  it('shows the current version and author in About', async () => {
    const user = userEvent.setup()
    render(<TitleBar />)

    await user.click(screen.getByRole('menuitem', { name: 'Help' }))
    await user.click(await screen.findByRole('menuitem', { name: 'About' }))

    expect(await screen.findByRole('heading', { name: 'Koharu' })).toBeInTheDocument()
    expect(await screen.findByText('0.62.0')).toBeInTheDocument()
    expect(screen.getByText('Mayo Takanashi')).toBeInTheDocument()
    expect(nativeGetVersion).toHaveBeenCalledTimes(1)
  })
})

describe('title bar page box', () => {
  function open() {
    const pages = ['a', 'b', 'c', 'd', 'e'].map((id) => ({ id }))
    queryClient.setQueryData(projectKey, {
      name: 'Chapter',
      page: 'b',
      pages,
      history: { current: 0, steps: [] },
      meta: {},
      revisions: {},
    } as never)
    queryClient.setQueryData(pageKey, { id: 'b', layers: [] } as never)
    useKoharuStore.setState({ selectedPages: ['a', 'b'], selectedLayers: ['layer'] })
    return vi.spyOn(commands, 'show').mockResolvedValue(undefined as never)
  }

  it('shows the page number with the page count and goes to a typed page', async () => {
    const show = open()
    const user = userEvent.setup()
    render(<TitleBar />)

    await user.click(screen.getByRole('button', { name: 'Page 2 / 5' }))
    const input = screen.getByRole('textbox', { name: 'Go to page' })
    expect(input).toHaveFocus()
    expect(input).toHaveValue('2')
    await user.keyboard('4{Enter}')

    expect(show).toHaveBeenCalledWith('d', null)
    expect(useKoharuStore.getState().selectedPages).toEqual(['d'])
    expect(useKoharuStore.getState().selectedLayers).toEqual([])
    expect(screen.queryByRole('textbox', { name: 'Go to page' })).not.toBeInTheDocument()
  })

  it('goes to the last page for a number past the end', async () => {
    const show = open()
    const user = userEvent.setup()
    render(<TitleBar />)

    await user.click(screen.getByRole('button', { name: 'Page 2 / 5' }))
    await user.keyboard('99{Enter}')

    expect(show).toHaveBeenCalledWith('e', null)
  })

  it('keeps the page shown on Escape, on leaving the field, and for what is not a number', async () => {
    const show = open()
    const user = userEvent.setup()
    render(<TitleBar />)
    const box = () => screen.getByRole('button', { name: 'Page 2 / 5' })

    await user.click(box())
    await user.keyboard('4{Escape}')
    await user.click(box())
    await user.keyboard('4')
    await user.tab()
    await user.click(box())
    await user.keyboard('x{Enter}')
    await user.click(box())
    await user.keyboard('{Backspace}{Enter}')

    expect(show).not.toHaveBeenCalled()
    expect(useKoharuStore.getState().selectedPages).toEqual(['a', 'b'])
  })
})
