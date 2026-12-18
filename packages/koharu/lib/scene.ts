'use client'

import {
  commands,
  type Bounds,
  type Change,
  type CharStyle,
  type Face,
  type Kernel,
  type Layer,
  type LayerId,
  type NewLayer,
  type Op,
  type Page,
  type PageId,
  type PathFit,
  type TextStyle,
  type Value,
} from '@koharu/ipc/protocol'

import {
  isBlockLayer,
  isTextLayer,
  letteringOf,
  plainText,
  removableLayers,
  type BlockLayer,
  type Move,
  type Part,
  type TextLayer,
} from './document'
import type { Faces } from './styles'

/** The panels' edits, each one undo step through the scene's own `edit`, labelled by a key the
 * History panel translates. */

function edit(label: string, ops: Op[]): Promise<Change> {
  return commands.edit({ label, ops })
}

/** Shows, hides, or fades layers. */
export function setVisibility(
  layers: LayerId[],
  visible: boolean | null,
  opacity: number | null,
): Promise<Change> {
  const patch: { [key in string]: Value } = {}
  if (visible !== null) patch.visible = visible
  if (opacity !== null) patch.opacity = opacity
  return edit(
    'set_visibility',
    layers.map((layer) => ({ op: 'update_layer', layer, patch })),
  )
}

/** Shows or hides a block's part: a hidden mask stops limiting the clean-up, and a hidden clean-up
 * shows the original. */
export function setPartVisibility(block: LayerId, part: Part, visible: boolean): Promise<Change> {
  return edit('set_visibility', [
    { op: 'update_layer', layer: block, patch: { [part]: { visible } } },
  ])
}

export function setLocked(layers: LayerId[], locked: boolean): Promise<Change> {
  return edit(
    'set_locked',
    layers.map((layer) => ({ op: 'update_layer', layer, patch: { locked } })),
  )
}

export function deleteLayers(layers: LayerId[]): Promise<Change> {
  return edit(
    'delete_layers',
    layers.map((layer) => ({ op: 'remove_layer', layer })),
  )
}

/** What Delete does when the page has the keys: deletes the selected layers with those inside
 * them, leaving the locked ones, since the scene refuses a whole edit that removes one. A block's
 * selected part goes only with its block; the eraser clears a clean-up, and hiding a mask stops it
 * limiting the clean-up. */
export async function deleteSelection(selected: LayerId[], layers: Layer[]): Promise<void> {
  const removable = removableLayers(layers, selected)
  if (removable.length) await deleteLayers(removable)
}

// Keep the snapshot here, not in untrusted clipboard data. The custom format distinguishes
// this copy from another app subsequently copying exactly the same plain text.
const boxFormat = 'web application/x-koharu-text-boxes'
let copied:
  | {
      token: string
      boxes: NewLayer[]
      bounds: Bounds | null
      steps: Map<PageId, number>
    }
  | undefined

export async function copyTextBoxes(
  page: PageId,
  layers: (TextLayer | BlockLayer)[],
  bounds: Bounds | null,
) {
  const token = crypto.randomUUID()
  const text = layers
    .map((layer) => plainText(isBlockLayer(layer) ? (layer.translation ?? layer.source) : layer))
    .join('\n')
  await navigator.clipboard.write([
    new ClipboardItem({
      [boxFormat]: token,
      'text/plain': text,
    }),
  ])
  const boxes = layers.map(({ id: _id, children: _children, ...box }) => {
    // A block's mask and clean-up belong to the scan, not its lettering.
    if (box.kind === 'block') {
      delete box.mask
      delete box.cleanup
    }
    return { ...box, locked: false }
  })
  copied = { token, boxes, bounds, steps: new Map([[page, 1]]) }
}

/** Paste in drawing order. The scene composes the move with each text's transform, including
 * perspective, just as it does for an Alt-drag on the canvas. */
export async function pasteTextBoxes(page: Page): Promise<LayerId[] | null> {
  if (!copied) return null
  const { token, boxes, bounds, steps } = copied
  const [item] = await navigator.clipboard.read()
  if (!item?.types.includes(boxFormat)) return null
  const marker = await item.getType(boxFormat)
  if ((await marker.text()) !== token) return null

  // Keep the first paste on another page in place. Stagger repeats towards the page centre
  // and bring a selection outside a smaller page back into view.
  const step = steps.get(page.id) ?? 0
  const shift = (at: number, length: number, size: number) => {
    const center = (size - length) / 2 - at
    const start = at + length <= 0 || at >= size ? center : 0
    return start + (center < 0 ? -1 : 1) * step * 16
  }
  const x = bounds ? shift(bounds.x, bounds.width, page.size.width) : step * 16
  const y = bounds ? shift(bounds.y, bounds.height, page.size.height) : step * 16
  const ids: LayerId[] = []
  const ops: Op[] = []
  for (const [i, layer] of boxes.entries()) {
    const id = crypto.randomUUID()
    ids.push(id)
    ops.push({ op: 'add_layer', id, page: page.id, index: page.layers.length + i, layer })
    if (x || y)
      ops.push({
        op: 'transform_layer',
        layer: id,
        transform: [
          [1, 0, x],
          [0, 1, y],
        ],
      })
  }
  await edit('duplicate_layers', ops)
  steps.set(page.id, step + 1)
  return ids
}

/** Moves layers in one undo step, each under its parent, or to the page's top level, at its
 * index counted after it's taken out, in order, as a drop in the Layers panel places them. */
export function moveLayers(moves: Move[]): Promise<Change> {
  return edit(
    'move_layer',
    moves.map(({ layer, parent, index }) => ({ op: 'move_layer', layer, parent, index })),
  )
}

/** A text layer's text, or a block's translation. */
export function setText(layer: LayerId, text: string): Promise<Change> {
  return edit('set_text', [{ op: 'set_text', layer, text }])
}

/** A block's source text, as OCR would have read it. */
export function setSourceText(layer: LayerId, text: string): Promise<Change> {
  return edit('set_source_text', [
    { op: 'update_layer', layer, patch: { source: { content: text } } },
  ])
}

/** The ops merging `style`, a `TextStyle` patch, into each layer's lettering: a text's own style,
 * and a block's translation's, which is what it draws; with `marks`, the characters marked with a
 * value it sets drop it. */
function restyled(layers: Layer[], style: TextStyle, marks: boolean): Op[] {
  const keys = Object.keys(style.chars ?? {}) as (keyof CharStyle)[]
  return layers
    .filter((layer) => isTextLayer(layer) || isBlockLayer(layer))
    .flatMap((layer): Op[] => {
      const patch: Value = isBlockLayer(layer) ? { translation: { style } } : { style }
      const restyle: Op = { op: 'update_layer', layer: layer.id, patch }
      const spans = letteringOf(layer)?.content ?? []
      const marked = spans.some((span) => keys.some((key) => span.attributes?.[key] != null))
      if (!marks || !marked) return [restyle]
      const unmarked = spans.map(({ attributes, ...span }) => ({
        ...span,
        attributes: Object.fromEntries(
          Object.entries(attributes ?? {}).filter(
            ([key]) => !keys.includes(key as keyof CharStyle),
          ),
        ),
      }))
      return [restyle, { op: 'set_rich_text', layer: layer.id, spans: unmarked }]
    })
}

/** Merges `style` into each layer's lettering. A character value it sets is every character's, as
 * Photoshop styles a selected type layer, so the characters marked with their own drop it. A size
 * it sets is the size the text draws at, as in Photoshop and Clip Studio Paint, so a frame that
 * shrinks or grows its text stops fitting it, in the same step. */
export function setStyle(layers: Layer[], style: TextStyle): Promise<Change> {
  const sized = style.chars?.size != null
  return edit('set_style', [
    ...restyled(layers, style, true),
    ...(sized ? refitted(layers, 'none') : []),
  ])
}

/** Redefines this project's `kernel` in `script` as `face`, as Google Docs' Update 'Heading 1' to
 * match does: every text of that style takes it, and `layers`, which it was taken from, drop their
 * own font, weight, and italic, so they follow it. Their marked characters keep theirs. */
export function updateStyle(
  layers: Layer[],
  kernel: Kernel,
  script: string,
  face: Face,
): Promise<Change> {
  const own = { chars: { family: null, weight: null, italic: null } }
  return edit('update_style', [
    { op: 'update_meta', patch: { styles: { [kernel]: { [script]: face } } } },
    ...restyled(layers, own, false),
  ])
}

/** Replaces this project's styles with `styles`, Preferences', as Google Docs' Use my default
 * styles does. */
export function applyDefaultStyles(styles: Faces): Promise<Change> {
  return edit('use_default_styles', [
    { op: 'update_meta', patch: { styles: null } },
    { op: 'update_meta', patch: { styles } },
  ])
}

/** The ops of `setFit`. */
function refitted(layers: Layer[], fit: PathFit): Op[] {
  return layers.flatMap((layer): Op[] => {
    const frame = letteringOf(layer)?.frame
    if (typeof frame !== 'object' || (fit === 'none' && frame.box?.fit === 'grow')) return []
    const patch = { frame: { [frame.box ? 'box' : 'path']: { fit } } }
    return [
      {
        op: 'update_layer',
        layer: layer.id,
        patch: isBlockLayer(layer) ? { translation: patch } : patch,
      },
    ]
  })
}

/** Sets the fit of each layer's own frame, a box or a path: a text's, or a block's translation's.
 * Point text has no frame to fit, and a growing box draws its text at the set size already, so
 * `none` leaves it growing. */
export function setFit(layers: Layer[], fit: PathFit): Promise<Change> {
  return edit('update_layer', refitted(layers, fit))
}

/** Merges `patch`, a JSON Merge Patch, into each layer's lettering in one step: a text's own
 * values, a block's translation's. */
export function updateLettering(
  layers: Layer[],
  patch: { [key in string]: Value },
): Promise<Change> {
  return edit(
    'update_layer',
    layers.map((layer) => ({
      op: 'update_layer',
      layer: layer.id,
      patch: isBlockLayer(layer) ? { translation: patch } : patch,
    })),
  )
}

export function deletePages(pages: PageId[]): Promise<Change> {
  return edit(
    'delete_pages',
    pages.map((page) => ({ op: 'remove_page', page })),
  )
}

/** Moves a page to `index`, counted after it's taken out. */
export function movePage(page: PageId, index: number): Promise<Change> {
  return edit('move_page', [{ op: 'move_page', page, index }])
}
