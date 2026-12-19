import { QueryClientProvider } from '@tanstack/react-query'
import { act, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'

import { TypeBar } from '@/components/editor/TypeBar'
import { fontsKey, pageKey, preferencesKey, queryClient } from '@/lib/queries'
import { setStyle } from '@/lib/scene'
import { useKoharuStore } from '@/lib/store'
import { commands, type Change, type Layer, type Op, type Value } from '@koharu/ipc/protocol'

const bounds = { x: 0, y: 0, width: 80, height: 40 }
const content = [{ insert: 'Hello' }]
const base = { visible: true, locked: false, opacity: 1, blend: 'normal', attributes: {} } as const
const changed = {
  revision: '2',
  created: [],
  layers: [],
  pages: { added: [], removed: [], changed: [], reordered: false },
  history: { current: 1, steps: [] },
} satisfies Change

/** Shows the type bar on `layers`, all selected, and spies on the edits it sends. */
function showBar(layers: Layer[]) {
  queryClient.setQueryData(pageKey, { id: 'p', size: bounds, background: null, layers })
  queryClient.setQueryData(preferencesKey, { renderer: {} })
  queryClient.setQueryData(fontsKey, [])
  useKoharuStore.setState({ selectedLayers: layers.map(({ id }) => id), selectionBounds: bounds })
  const edit = vi.spyOn(commands, 'edit').mockResolvedValue(changed)
  render(
    <QueryClientProvider client={queryClient}>
      <TypeBar />
    </QueryClientProvider>,
  )
  return edit
}

/** Whether `op` changes a frame: a text's own, or a block's translation's. */
function framed(op: Op): boolean {
  if (op.op !== 'update_layer') return false
  const patch = op.patch as { frame?: Value; translation?: { frame?: Value } }
  return patch.frame !== undefined || patch.translation?.frame !== undefined
}

/** Selects a balloon's translation in a path and one outside balloons in a box, both fitted by
 * `fit`, then a growing box, point text, and a block not translated yet, and picks `choice` in
 * the type bar's font size menu. Returns the frame ops of each edit it sent. */
async function chooseSize(fit: 'none' | 'best', choice: string): Promise<() => Op[][]> {
  const layers: Layer[] = [
    {
      ...base,
      id: 'balloon',
      name: 'balloon',
      kind: 'block',
      source: { content },
      translation: { content, frame: { path: { path: 'M0 0H80V40H0Z', fit } } },
    },
    {
      ...base,
      id: 'sign',
      name: 'sign',
      kind: 'block',
      source: { content },
      translation: { content, frame: { box: { bounds, fit } } },
    },
    {
      ...base,
      id: 'note',
      name: 'note',
      kind: 'text',
      content,
      frame: { box: { bounds, fit: 'grow' } },
    },
    { ...base, id: 'caption', name: 'caption', kind: 'text', content, frame: 'point' },
    {
      ...base,
      id: 'untranslated',
      name: 'untranslated',
      kind: 'block',
      source: { content, frame: { box: { bounds } } },
    },
  ]
  const edit = showBar(layers)
  fireEvent.click(screen.getByLabelText('Choose font size'))
  fireEvent.click(await screen.findByRole('menuitemradio', { name: choice }))
  return () => edit.mock.calls.map(([{ ops }]) => ops.filter(framed))
}

const translated = (layer: string, frame: 'box' | 'path', fit: string): Op => ({
  op: 'update_layer',
  layer,
  patch: { translation: { frame: { [frame]: { fit } } } },
})

describe('type bar font size', () => {
  it("stops each fitted frame, a box or a path, fitting a chosen size, in the size's step", async () => {
    const frameEdits = await chooseSize('best', '24')
    await waitFor(() =>
      expect(frameEdits()).toEqual([
        [
          translated('balloon', 'path', 'none'),
          translated('sign', 'box', 'none'),
          translated('untranslated', 'box', 'none'),
        ],
      ]),
    )
  })

  it('fits each frame, a box or a path, for Auto, leaving texts without one alone', async () => {
    const frameEdits = await chooseSize('none', 'Auto')
    await waitFor(() =>
      expect(frameEdits()).toEqual([
        [
          translated('balloon', 'path', 'best'),
          translated('sign', 'box', 'best'),
          { op: 'update_layer', layer: 'note', patch: { frame: { box: { fit: 'best' } } } },
          translated('untranslated', 'box', 'best'),
        ],
      ]),
    )
  })
})

describe('type bar on locked texts', () => {
  it('changes the selected texts not locked, themselves or by a group, in one step', async () => {
    const text = (id: string, locked = false): Layer => ({
      ...base,
      id,
      name: id,
      locked,
      kind: 'text',
      content,
      frame: 'point',
    })
    const group: Layer = {
      ...base,
      id: 'group',
      name: 'group',
      locked: true,
      kind: 'group',
      children: [text('grouped')],
    }
    const edit = showBar([text('free'), text('held', true), group])
    fireEvent.click(screen.getByLabelText('Vertical'))
    await waitFor(() => expect(edit).toHaveBeenCalledTimes(1))
    expect(edit.mock.calls[0][0].ops).toEqual([
      { op: 'update_layer', layer: 'free', patch: { direction: 'vertical' } },
    ])
  })

  it('takes no input when every selected text is locked', () => {
    showBar([{ ...base, id: 'held', name: 'held', locked: true, kind: 'text', content }])
    expect(screen.getByTestId('type-bar')).toHaveAttribute('inert')
  })
})

describe('restyling a text', () => {
  it('takes its characters own size off and keeps their ruby', async () => {
    const edit = vi.spyOn(commands, 'edit').mockResolvedValue(changed)
    const spans = [{ insert: 'sword', ruby: 'Excalibur', attributes: { size: 40, weight: 700 } }]
    const layer: Layer = { ...base, id: 't', name: 't', kind: 'text', content: spans }
    await setStyle([layer], { chars: { size: 24 } })
    expect(edit.mock.lastCall?.[0].ops[1]).toEqual({
      op: 'set_rich_text',
      layer: 't',
      spans: [{ insert: 'sword', ruby: 'Excalibur', attributes: { weight: 700 } }],
    })
  })
})

describe('type bar wheel', () => {
  it('makes one change of its notches, to the text it turned over', async () => {
    const layers: Layer[] = ['a', 'b'].map((id) => ({
      ...base,
      id,
      name: id,
      kind: 'text',
      content,
      frame: 'point',
      style: { chars: { size: 20 } },
    }))
    const edit = showBar(layers)
    const preview = vi.spyOn(commands, 'preview').mockResolvedValue(null)
    act(() => useKoharuStore.setState({ selectedLayers: ['a'] }))
    const field = screen.getByTestId('type-size')
    field.focus()
    for (let notch = 0; notch < 3; notch++) fireEvent.wheel(field, { deltaY: -100 })
    act(() => useKoharuStore.setState({ selectedLayers: ['b'] }))

    await waitFor(() => expect(edit).toHaveBeenCalled())
    expect(edit.mock.calls.map(([{ ops }]) => ops)).toEqual([
      [{ op: 'update_layer', layer: 'a', patch: { style: { chars: { size: 23 } } } }],
    ])
    expect(preview).toHaveBeenCalled()
  })
})
