import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

import { StartView } from '@/components/start/StartView'
import { queryClient, useProject } from '@/lib/queries'
import { commands } from '@koharu/ipc/protocol'

function ProjectFlow() {
  const project = useProject().data
  return project ? <p>Opened {project.name}</p> : <StartView />
}

/** The desktop with `open` as its open project, empty. */
function desktop(open: () => string | null) {
  vi.spyOn(commands, 'getOpenProject').mockImplementation(async () => open())
  vi.spyOn(commands, 'getShownPage').mockResolvedValue(null)
  vi.spyOn(commands, 'query').mockImplementation(async (query) =>
    query.query === 'get_project'
      ? { id: 'project', version: '1', pages: [], meta: {} }
      : { steps: [], current: 0 },
  )
}

function renderProjectFlow() {
  return render(
    <QueryClientProvider client={queryClient}>
      <ProjectFlow />
    </QueryClientProvider>,
  )
}

describe('StartView', () => {
  // jsdom lays nothing out, so the project list, which shows only the rows its height holds,
  // would show none.
  beforeEach(() => {
    vi.spyOn(Element.prototype, 'clientHeight', 'get').mockReturnValue(400)
    vi.spyOn(Element.prototype, 'clientWidth', 'get').mockReturnValue(900)
    vi.spyOn(commands, 'getProjectCover').mockResolvedValue(new ArrayBuffer(0))
  })
  afterEach(() => vi.restoreAllMocks())

  it('creates a managed project by name', async () => {
    let opened = false
    desktop(() => (opened ? 'Volume 1' : null))
    vi.spyOn(commands, 'listProjects').mockResolvedValue([])
    const create = vi.spyOn(commands, 'create').mockImplementation(async () => {
      opened = true
      return null
    })
    renderProjectFlow()
    expect(await screen.findByRole('heading', { name: 'Projects' })).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'New project' }))
    fireEvent.change(await screen.findByRole('textbox', { name: 'Project name' }), {
      target: { value: 'Volume 1' },
    })
    const createButton = screen.getByRole('button', { name: 'Create' })
    await waitFor(() => expect(createButton).not.toHaveAttribute('aria-disabled', 'true'))
    fireEvent.click(createButton)
    await waitFor(() => expect(create).toHaveBeenCalledWith('Volume 1'))
    expect(await screen.findByText('Opened Volume 1')).toBeInTheDocument()
  })

  it('keeps the new project dialog open with the reason a name was refused', async () => {
    desktop(() => null)
    vi.spyOn(commands, 'listProjects').mockResolvedValue(['Volume 1'])
    vi.spyOn(commands, 'create').mockRejectedValue(new Error('Volume 1 already exists'))
    renderProjectFlow()
    fireEvent.click(await screen.findByRole('button', { name: 'New project' }))
    const input = await screen.findByRole('textbox', { name: 'Project name' })
    fireEvent.change(input, { target: { value: 'Volume 1' } })
    const createButton = screen.getByRole('button', { name: 'Create' })
    await waitFor(() => expect(createButton).not.toHaveAttribute('aria-disabled', 'true'))
    fireEvent.click(createButton)

    expect(await screen.findByRole('alert')).toHaveTextContent('Volume 1 already exists')
    expect(input).toHaveAttribute('aria-invalid', 'true')
    fireEvent.change(input, { target: { value: 'Volume 2' } })
    expect(screen.queryByRole('alert')).not.toBeInTheDocument()
  })

  it('opens a managed project without reloading the application', async () => {
    let opened = false
    desktop(() => (opened ? 'Blue Archive' : null))
    vi.spyOn(commands, 'listProjects').mockResolvedValue(['Blue Archive'])
    const open = vi.spyOn(commands, 'open').mockImplementation(async () => {
      opened = true
      return null
    })
    renderProjectFlow()

    const project = (await screen.findByText('Blue Archive')).closest('button')
    if (!project) throw new Error('project row is not interactive')
    await waitFor(() => expect(project).not.toHaveAttribute('aria-disabled', 'true'))
    fireEvent.click(project)

    await waitFor(() => expect(open).toHaveBeenCalledWith('Blue Archive'))
    expect(await screen.findByText('Opened Blue Archive')).toBeInTheDocument()
  })

  it('keeps the project search when switching layouts and reuses visible covers on zoom', async () => {
    vi.spyOn(commands, 'listProjects').mockResolvedValue(['Volume 1', 'Volume 2', 'Sketchbook'])
    vi.mocked(commands.getProjectCover).mockImplementation(async (name) => {
      if (name === 'Volume 2') throw new Error('busy')
      return new ArrayBuffer(16)
    })
    render(
      <QueryClientProvider client={queryClient}>
        <StartView />
      </QueryClientProvider>,
    )
    const search = await screen.findByRole('searchbox')
    await waitFor(() => expect(commands.getProjectCover).toHaveBeenCalledTimes(3))
    fireEvent.change(search, { target: { value: 'Volume' } })
    const cover = screen.getByText('Volume 1')
    fireEvent.wheel(cover, { ctrlKey: true, deltaY: -100 })
    expect(screen.getByRole('slider', { hidden: true })).toHaveAttribute('aria-valuenow', '120')
    expect(screen.getByText('Volume 2').closest('button')).not.toHaveAttribute(
      'aria-disabled',
      'true',
    )
    await waitFor(() => expect(cover.closest('button')?.querySelector('img')).toBeInTheDocument())
    fireEvent.click(screen.getByRole('button', { name: 'List view' }))
    expect(screen.queryByRole('slider', { hidden: true })).not.toBeInTheDocument()
    expect(screen.queryByText('Sketchbook')).not.toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Cover grid' }))
    expect(search).toHaveValue('Volume')
    expect(screen.getByRole('slider', { hidden: true })).toHaveAttribute('aria-valuenow', '120')
    expect(commands.getProjectCover).toHaveBeenCalledTimes(3)
  })

  it('keeps the same project in view across a long zoom gesture without requesting the whole library', async () => {
    const projects = Array.from({ length: 1000 }, (_, i) => `Book ${i + 1}`)
    vi.spyOn(commands, 'listProjects').mockResolvedValue(projects)
    render(
      <QueryClientProvider client={queryClient}>
        <StartView />
      </QueryClientProvider>,
    )
    const first = await screen.findByText('Book 1')
    const viewport = first.closest<HTMLElement>('[data-slot="scroll-area-viewport"]')!
    const firstRow = first.closest('li')!
    const nextRow = [...viewport.querySelectorAll('li')].find(
      (item) => item.style.transform !== firstRow.style.transform,
    )!
    const stride =
      Number.parseFloat(nextRow.style.transform.slice('translateY('.length)) -
      Number.parseFloat(firstRow.style.transform.slice('translateY('.length))
    const columns = Number(nextRow.getAttribute('aria-posinset')) - 1
    expect(columns).toBeGreaterThan(1)
    viewport.scrollTop = 19 * stride
    fireEvent.scroll(viewport)
    const name = projects[19 * columns]!
    expect(await screen.findByText(name)).toBeInTheDocument()
    await waitFor(() => expect(commands.getProjectCover).toHaveBeenCalledWith(name))
    const area = screen.getByRole('list')
    for (const deltaY of [-100, -100, -100, -100, 100, 100, 100, 100]) {
      fireEvent.wheel(area, { ctrlKey: true, deltaY })
      fireEvent.scroll(viewport)
      expect(screen.getByText(name)).toBeInTheDocument()
      await waitFor(() => expect(screen.getByText(name).closest('li')).toBeVisible())
    }
    expect(viewport.scrollTop).toBe(19 * stride)
    expect(vi.mocked(commands.getProjectCover).mock.calls.length).toBeLessThan(100)
  })

  it('confirms before deleting a managed project', async () => {
    vi.spyOn(commands, 'listProjects')
      .mockResolvedValueOnce(['Blue Archive'])
      .mockResolvedValueOnce([])
    const remove = vi.spyOn(commands, 'deleteProject').mockResolvedValue(null)
    render(
      <QueryClientProvider client={queryClient}>
        <StartView />
      </QueryClientProvider>,
    )

    const deleteButton = await screen.findByRole('button', { name: 'Delete Blue Archive' })
    await waitFor(() => expect(deleteButton).not.toHaveAttribute('aria-disabled', 'true'))
    fireEvent.click(deleteButton)

    expect(screen.getByRole('alertdialog')).toHaveTextContent(
      'This permanently deletes “Blue Archive” and all of its pages.',
    )
    expect(remove).not.toHaveBeenCalled()

    fireEvent.click(screen.getByRole('button', { name: 'Delete project' }))
    await waitFor(() => expect(remove).toHaveBeenCalledWith('Blue Archive'))
  })

  it('keeps a cached cover when a read fails and clears it when the project has no cover', async () => {
    const project = 'Cover Reset'
    const base = Date.now()
    let now = base
    vi.spyOn(Date, 'now').mockImplementation(() => now)
    vi.spyOn(commands, 'listProjects').mockResolvedValue([project])
    const getCover = vi.mocked(commands.getProjectCover)
    getCover.mockResolvedValueOnce(new ArrayBuffer(16))

    const first = render(
      <QueryClientProvider client={queryClient}>
        <StartView />
      </QueryClientProvider>,
    )
    const firstCard = (await screen.findByText(project)).closest('button')!
    await waitFor(() => expect(firstCard.querySelector('img')).toBeInTheDocument())
    expect(getCover).toHaveBeenCalledTimes(1)
    first.unmount()

    now = base + 1000
    getCover.mockRejectedValueOnce(new Error('busy'))
    const second = render(
      <QueryClientProvider client={queryClient}>
        <StartView />
      </QueryClientProvider>,
    )
    const secondCard = (await screen.findByText(project)).closest('button')!
    await waitFor(() => expect(getCover).toHaveBeenCalledTimes(2))
    await waitFor(() =>
      expect(queryClient.isFetching({ queryKey: ['project-cover', project] })).toBe(0),
    )
    expect(secondCard.querySelector('img')).toBeInTheDocument()
    second.unmount()

    now = base + 2000
    getCover.mockResolvedValueOnce(new ArrayBuffer(0))
    render(
      <QueryClientProvider client={queryClient}>
        <StartView />
      </QueryClientProvider>,
    )
    const thirdCard = (await screen.findByText(project)).closest('button')!
    await waitFor(() => expect(getCover).toHaveBeenCalledTimes(3))
    await waitFor(() => expect(thirdCard.querySelector('img')).not.toBeInTheDocument())
  })
})
