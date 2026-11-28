import { describe, expect, it, vi } from 'vitest'

import { useFormatPainter, receivePainter } from '@/lib/formatPainter'
import { pageKey, queryClient } from '@/lib/queries'
import { pasteStyle } from '@/lib/scene'
import { commands, type Change, type Layer } from '@koharu/ipc/protocol'

const base = { visible: true, locked: false, opacity: 1, blend: 'normal', attributes: {} } as const
const red: [number, number, number, number] = [1, 0, 0, 1]

// Its characters share a fill and set no outline, but not a size.
const source: Layer = {
  ...base,
  id: 'source',
  name: 'source',
  kind: 'text',
  style: { chars: { fill: red }, align: 'center' },
  content: [
    { insert: 'Big', attributes: { size: 40 } },
    { insert: ' small', attributes: { size: 20 } },
  ],
}

// Its own outline, size, and orientation, and a marked word with ruby.
const target: Layer = {
  ...base,
  id: 'target',
  name: 'target',
  kind: 'text',
  style: { chars: { stroke: [1, 1, 1, 1], size: 30, orientation: 'upright' }, line_height: 1.4 },
  content: [{ insert: 'sword', ruby: 'Excalibur', attributes: { weight: 700 } }],
}

function copySource() {
  queryClient.setQueryData(pageKey, {
    id: 'p',
    size: { x: 0, y: 0, width: 80, height: 40 },
    background: null,
    layers: [source, target],
  })
  useFormatPainter.setState({ copied: null })
  receivePainter({ layer: 'source', reload: false })
  const copied = useFormatPainter.getState().copied
  if (!copied) throw new Error('nothing copied')
  return copied.style
}

describe('the Format Painter', () => {
  it('copies what every character shares, empties what the source leaves unset, and skips a mixed value', () => {
    const style = copySource()
    expect(style.chars).toEqual({
      family: null,
      weight: null,
      italic: null,
      fill: red,
      stroke: null,
      stroke_width: null,
      emphasis: null,
    })
    expect(style).toMatchObject({ align: 'center', line_height: null, kernel: null })
  })

  it('pastes it over the target own, keeping its size and orientation, which it leaves out, and ruby', async () => {
    const edit = vi.spyOn(commands, 'edit').mockResolvedValue({
      revision: '2',
      created: [],
      layers: [],
      pages: { added: [], removed: [], changed: [], reordered: false },
      history: { current: 1, steps: [] },
    } satisfies Change)
    await pasteStyle([target], copySource())
    const [{ label, ops }] = edit.mock.lastCall!
    expect(label).toBe('paste_style')
    expect(ops).toEqual([
      {
        op: 'update_layer',
        layer: 'target',
        patch: {
          style: {
            chars: {
              family: null,
              weight: null,
              italic: null,
              fill: red,
              stroke: null,
              stroke_width: null,
              emphasis: null,
            },
            align: 'center',
            line_height: null,
            kernel: null,
          },
        },
      },
      // The word's own weight goes, as the source sets none; its ruby stays.
      {
        op: 'set_rich_text',
        layer: 'target',
        spans: [{ insert: 'sword', ruby: 'Excalibur', attributes: {} }],
      },
    ])
  })
})
