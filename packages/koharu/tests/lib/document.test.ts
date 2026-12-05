import { describe, expect, it } from 'vitest'

import { dropMoves, storyOrder } from '@/lib/document'
import type { Layer } from '@koharu/ipc/protocol'

/** A shown, unlocked layer of `kind` holding `children`, with only what dropping reads. */
function layer(id: string, kind: Layer['kind'], children: Layer[] = []): Layer {
  return { id, kind, visible: true, locked: false, opacity: 1, children } as unknown as Layer
}

it('lists visible block and text layers in the scene’s parent-first order', () => {
  const hidden = layer('hidden', 'group', [layer('hidden-child', 'block')])
  hidden.visible = false
  const block = layer('block', 'block', [layer('mask', 'mask')])
  const group = layer('group', 'group', [layer('text', 'text'), block])
  const page = [group, hidden, layer('raster', 'raster'), layer('last', 'block')]

  expect(storyOrder(page)).toEqual(['text', 'block', 'last'])
  group.children!.reverse()
  hidden.visible = true
  expect(storyOrder(page)).toEqual(['block', 'text', 'hidden-child', 'last'])
})

describe('dropMoves', () => {
  it('counts each move after the ones before it, so dragged layers keep their order', () => {
    const page = ['a', 'b', 'c', 'd'].map((id) => layer(id, 'raster'))
    expect(dropMoves(page, ['a', 'b'], { target: 'd', zone: 'after' })).toEqual([
      { layer: 'a', parent: null, index: 3 },
      { layer: 'b', parent: null, index: 3 },
    ])
    expect(dropMoves(page, ['a'], { target: 'b', zone: 'before' })).toEqual([])
  })

  it('puts a layer only where the scene lets it sit', () => {
    const page = [
      layer('panel', 'panel', [layer('balloon', 'balloon', [layer('text', 'block')])]),
      layer('raster', 'raster'),
      layer('free', 'block'),
    ]
    expect(dropMoves(page, ['raster'], { target: 'balloon', zone: 'inside' })).toBeNull()
    expect(dropMoves(page, ['free'], { target: 'text', zone: 'inside' })).toBeNull()
    expect(dropMoves(page, ['free'], { target: 'balloon', zone: 'inside' })).toEqual([
      { layer: 'free', parent: 'balloon', index: 1 },
    ])
    expect(dropMoves(page, ['panel'], { target: 'balloon', zone: 'after' })).toBeNull()
  })
})
