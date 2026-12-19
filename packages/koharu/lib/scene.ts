'use client'

import {
  commands,
  type Change,
  type CharStyle,
  type Edit,
  type Face,
  type Kernel,
  type Layer,
  type LayerId,
  type Op,
  type PageId,
  type PathFit,
  type TextStyle,
  type Value,
} from '@koharu/ipc/protocol'

import {
  isBlockLayer,
  isTextLayer,
  letteringOf,
  removableLayers,
  type Move,
  type Part,
} from './document'
import type { Faces } from './styles'

/** The panels' edits, each one undo step through the scene's own `edit`, labelled by a key the
 * History panel translates. */

function edit(label: string, ops: Op[]): Promise<Change> {
  return keep({ label, ops })
}

/** The edit to show next, or none to show the page as it is, while `drawing` shows the last. */
let next: Edit | null | undefined
let drawing: Promise<void> | null = null

/** Shows the page as `edit` would leave it, or as it is without one, while its value is still being
 * chosen. Only the newest asked for while one draws is drawn after it. */
export function preview(edit: Edit | null): Promise<void> {
  next = edit
  drawing ??= (async () => {
    try {
      while (next !== undefined) {
        const shown = next
        next = undefined
        await commands.preview(shown)
      }
    } finally {
      drawing = null
    }
  })()
  return drawing
}

/** Makes `edit`, after the preview being drawn, which would show over it. */
async function keep(edit: Edit): Promise<Change> {
  next = undefined
  if (drawing) await drawing.catch(() => undefined)
  return commands.edit(edit)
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
  return edit('set_source_text', [sourced(layer, text)])
}

function sourced(layer: LayerId, text: string): Op {
  return { op: 'update_layer', layer, patch: { source: { content: text } } }
}

/** Rewords texts in one step, on whatever pages: a block's source, what a text draws, or both. */
export function replaceText(
  texts: { layer: LayerId; source?: string; lettering?: string }[],
): Promise<Change> {
  return edit(
    'replace_text',
    texts.flatMap(({ layer, source, lettering }): Op[] => [
      ...(source === undefined ? [] : [sourced(layer, source)]),
      ...(lettering === undefined ? [] : [{ op: 'set_text' as const, layer, text: lettering }]),
    ]),
  )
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
  return keep(styleEdit(layers, style))
}

/** The edit `setStyle` makes, for a preview to show first. */
export function styleEdit(layers: Layer[], style: TextStyle): Edit {
  const sized = style.chars?.size != null
  return {
    label: 'set_style',
    ops: [...restyled(layers, style, true), ...(sized ? refitted(layers, 'none') : [])],
  }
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
