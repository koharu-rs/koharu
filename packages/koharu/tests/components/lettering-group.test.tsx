import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { beforeEach, expect, it, vi } from 'vitest'

import { LetteringWorkbench, type LetteringRegion } from '@/components/app/LetteringWorkbench'

const callNative = vi.hoisted(() => vi.fn())
vi.mock('@tauri-apps/api/core', async (load) => ({ ...(await load<object>()), invoke: callNative }))

const defaults = {
  y: 80,
  width: 40,
  height: 60,
  enabled: true,
  dx: 0,
  dy: 0,
  scale: 1,
  fill: null,
  outline: null,
  outlineWidth: 0,
  whiteCore: 'preserve',
  polarity: 'auto',
} as const
const regions: LetteringRegion[] = [
  { ...defaults, id: 'first', name: 'First', x: 30, fill: '#123456' },
  { ...defaults, id: 'middle', name: 'Middle', x: 130 },
  { ...defaults, id: 'last', name: 'Last', x: 230, fill: '#ff0000' },
]
const view = { width: 400, height: 700, preview: null, staged: true, regions }
const updates = () =>
  callNative.mock.calls.filter(([command]) => command === 'lettering_workspace_apply')
const button = (name: string) => screen.getByRole<HTMLButtonElement>('button', { name })
const apply = async (number: number) => {
  fireEvent.click(button('Apply'))
  await waitFor(() => expect(updates()).toHaveLength(number))
  await waitFor(() => expect(button('Apply')).toBeEnabled())
  return updates()[number - 1]![1].regions as LetteringRegion[]
}
const open = async () => {
  render(
    <LetteringWorkbench open pageId='page-1' pages={[{ id: 'page-1' }]} onOpenChange={vi.fn()} />,
  )
  await screen.findByRole('button', { name: '1. First' })
  fireEvent.click(screen.getByRole('checkbox', { name: 'Auto-apply' }))
}
beforeEach(() => {
  callNative.mockReset().mockImplementation(async (command, args) => {
    if (command === 'lettering_workspace_state') return view
    if (command === 'lettering_workspace_apply') return { ...view, regions: args.regions }
    return null
  })
})

it('scales two independent targets around one center, in one apply and without changing inclusion', async () => {
  await open()
  fireEvent.click(button('Transform target: Last'))
  fireEvent.click(button('Enlarge group'))
  const edited = await apply(1)
  expect(edited).toEqual([
    { ...regions[0], dx: -5, scale: 1.05 },
    regions[1],
    { ...regions[2], dx: 5, scale: 1.05 },
  ])
})

it('splits a detection in place while keeping its native source row and source ownership', async () => {
  await open()
  fireEvent.click(button('Split left/right'))
  const edited = await apply(1)
  expect(edited).toHaveLength(5)
  expect(edited.find(({ id }) => id === 'first')).toEqual(regions[0])
  const children = edited.filter(({ id }) => id.startsWith('manual-'))
  expect(children).toMatchObject([
    { x: 30, y: 80, width: 20, height: 60, sourceIds: ['first'] },
    { x: 50, y: 80, width: 20, height: 60, sourceIds: ['first'] },
  ])
  expect(children[0]!.id).not.toBe(children[1]!.id)
  expect(screen.queryByRole('button', { name: /\. First$/ })).not.toBeInTheDocument()
})

it('merges disjoint samples without sampling the gap, then restores the native rows when deleted', async () => {
  await open()
  fireEvent.click(button('Transform target: Last'))
  fireEvent.click(button('Merge selected regions'))
  const edited = await apply(1)
  const merged = edited.find(({ id }) => id.startsWith('manual-'))!
  expect(merged).toMatchObject({
    x: 30,
    y: 80,
    width: 240,
    height: 60,
    sourceIds: ['first', 'last'],
    fill: '#ff0000',
    anchors: [
      { x: 30, y: 80, width: 40, height: 60 },
      { x: 230, y: 80, width: 40, height: 60 },
    ],
  })
  expect(edited.filter(({ id }) => !id.startsWith('manual-'))).toEqual(regions)
  expect(screen.getByRole('button', { name: '1. Middle' })).toBeInTheDocument()
  fireEvent.click(button('Remove manual region'))
  expect(await apply(2)).toEqual(regions)
  expect(screen.getByRole('button', { name: '1. First' })).toBeInTheDocument()
})
