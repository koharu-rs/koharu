import { describe, expect, it } from 'vitest'

import { dropMoves, layerActions, removableLayers } from '@/lib/document'
import type { Layer } from '@koharu/ipc/protocol'

/** A shown, unlocked layer of `kind` holding `children`, with only what dropping reads. */
function layer(id: string, kind: Layer['kind'], children: Layer[] = []): Layer {
  return { id, kind, visible: true, locked: false, opacity: 1, children } as unknown as Layer
}

const locked = (layer: Layer): Layer => ({ ...layer, locked: true })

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

describe('removableLayers', () => {
  it('leaves what the scene refuses to delete: a lock on the layer, above it, or inside it', () => {
    const page = [
      layer('free', 'raster'),
      locked(layer('held', 'raster')),
      locked(layer('sfx', 'group', [layer('boom', 'raster')])),
      layer('art', 'group', [locked(layer('sketch', 'raster')), layer('flats', 'raster')]),
      layer('panel', 'group', [layer('inner', 'raster')]),
    ]
    const selected = ['free', 'held', 'boom', 'art', 'flats', 'panel', 'inner']
    expect(removableLayers(page, selected)).toEqual(['free', 'flats', 'panel'])
  })
})

describe('layerActions', () => {
  const hidden = (layer: Layer): Layer => ({ ...layer, visible: false })

  it('leaves out what a lock would make the scene refuse the whole edit for', () => {
    const page = [
      locked(layer('panel', 'panel', [locked(layer('held', 'block')), layer('inner', 'block')])),
      layer('balloon', 'balloon', [layer('said', 'block'), hidden(layer('aside', 'block'))]),
    ]
    expect(layerActions(page, ['held', 'inner'])).toEqual({
      blocks: [],
      show: [],
      hide: ['held', 'inner'],
      lock: [],
      unlock: [],
      remove: [],
    })
    expect(layerActions(page, ['aside', 'said', 'balloon', 'inner', 'held', 'panel'])).toEqual({
      blocks: ['said', 'aside'],
      show: ['aside'],
      hide: ['panel', 'balloon'],
      lock: ['balloon'],
      unlock: ['panel', 'held'],
      remove: ['balloon'],
    })
  })
})
