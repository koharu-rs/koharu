'use client'

import {
  DndContext,
  DragOverlay,
  PointerSensor,
  pointerWithin,
  useDraggable,
  useDroppable,
  useSensor,
  useSensors,
  type DragMoveEvent,
  type Modifier,
} from '@dnd-kit/core'
import { useMutation } from '@tanstack/react-query'
import type { TFunction } from 'i18next'
import {
  Brush,
  createLucideIcon,
  Eye,
  EyeOff,
  Folder,
  Image as ImageIcon,
  Lock,
  LockOpen,
  MessageCircle,
  PanelsTopLeft,
  Shapes,
  Trash2,
  Type,
  X,
} from 'lucide-react'
import { type MouseEvent, type Ref, useEffect, useMemo, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'

import {
  dropMoves,
  findLayer,
  isBlockLayer,
  isContainer,
  isRemovableLayer,
  isTextLayer,
  outermostLayers,
  plainText,
  type BlockLayer,
  type Drop,
  type Placed,
} from '@/lib/document'
import { send, usePage } from '@/lib/queries'
import { deleteLayers, moveLayers, setLocked, setVisibility, type Patched } from '@/lib/scene'
import { useKoharuStore } from '@/lib/store'
import { type Layer, type LayerId } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { ScrollArea } from '@koharu/ui/components/scroll-area'
import { Slider } from '@koharu/ui/components/slider'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

/** A row of Layers: a layer with its depth, or a block's clean-up, listed under its block as the
 * raster layer it is. */
interface Row {
  placed: Placed
  depth: number
  /** The block whose clean-up the row is. */
  block?: BlockLayer
}

/** The page's layers topmost first, as Photoshop's Layers panel lists them: the scene keeps them
 * in reading order and draws the last on top. Masks aren't listed: each shows beside the layer it
 * limits, as Photoshop shows a layer mask. */
function displayedLayers(layers: Layer[], ancestors: Layer[] = [], depth = 0): Row[] {
  return layers.toReversed().flatMap((layer): Row[] => {
    if (layer.kind === 'mask') return []
    const inside = [...ancestors, layer]
    const cleanup: Row[] =
      isBlockLayer(layer) && layer.cleanup
        ? [
            {
              placed: { layer: { ...layer.cleanup, kind: 'raster' }, ancestors: inside },
              depth: depth + 1,
              block: layer,
            },
          ]
        : []
    return [
      { placed: { layer, ancestors }, depth },
      ...cleanup,
      ...displayedLayers(layer.children ?? [], inside, depth + 1),
    ]
  })
}

/** The masks limiting a row's layer, each with where its patch goes: a layer's own, or a block's
 * mask beside its clean-up. */
function masksOf({ placed: { layer }, block }: Row): { mask: Layer; patched: Patched }[] {
  if (block) {
    return block.mask
      ? [{ mask: { ...block.mask, kind: 'mask' }, patched: { block: block.id, part: 'mask' } }]
      : []
  }
  return (layer.children ?? [])
    .filter((child) => child.kind === 'mask')
    .map((mask) => ({ mask, patched: mask.id }))
}

/** The shown page's layers topmost first, each a row to select, show, lock, fade, or delete, with
 * its masks beside it. */
export function LayersPanel() {
  const { t } = useTranslation()
  const page = usePage().data
  const selected = useKoharuStore((state) => state.selectedLayers)
  const selectLayers = useKoharuStore((state) => state.selectLayers)
  const [expandedLayer, setExpandedLayer] = useState<LayerId | null>(
    selected.length === 1 ? (selected[0] ?? null) : null,
  )
  const anchor = useRef<LayerId | null>(null)

  useEffect(() => {
    setExpandedLayer(selected.length === 1 ? (selected[0] ?? null) : null)
  }, [selected])

  const rows = useMemo(() => (page ? displayedLayers(page.layers) : []), [page])
  // The topmost selected row scrolls into view; selecting more below it, as a range does, scrolls
  // nothing.
  const topmost = rows.find(
    (row) =>
      selected.includes(row.placed.layer.id) ||
      masksOf(row).some(({ mask }) => selected.includes(mask.id)),
  )?.placed.layer.id
  const topmostRow = useRef<HTMLDivElement>(null)
  useEffect(() => {
    topmostRow.current?.scrollIntoView({ block: 'nearest' })
  }, [topmost])
  // A drag of rows: the layers it carries, in the scene's order, and where it would put them now.
  const [drag, setDrag] = useState<{ layers: LayerId[]; drop: Drop | null } | null>(null)
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 4 } }))

  const deletion = useMutation({
    mutationFn: (layer: LayerId) => deleteLayers([layer]),
    onSuccess: (_, layer) => {
      if (selected.includes(layer)) {
        selectLayers(selected.filter((selectedLayer) => selectedLayer !== layer))
      }
      setExpandedLayer((current) => (current === layer ? null : current))
    },
  })

  if (!page) return <EmptyInspector>{t('inspector.selectPage')}</EmptyInspector>

  /** What a drag shows under the pointer: its top row's name, and how many more it carries. */
  const draggedName = (layers: LayerId[]) => {
    const index = rows.findIndex((row) => layers.includes(row.placed.layer.id))
    const first = rows[index]?.placed.layer
    const name = first ? localizedLayerName(first, index, t) : ''
    return layers.length > 1 ? `${name} +${layers.length - 1}` : name
  }

  /** A drag carries every selected layer, with those inside it, when it starts on a selected row,
   * else that row's. */
  const carried = (layer: LayerId) =>
    selected.includes(layer) ? outermostLayers(page.layers, selected) : [layer]

  /** Where the pointer is over the row under it: its top or bottom quarter puts the layers above
   * or below it, and a container's middle into it; another row's halves, above or below. Above is
   * after it in the scene, which draws later layers on top. Only a place the scene allows. */
  const follow = ({ active, over, activatorEvent, delta }: DragMoveEvent) => {
    const layers = drag?.layers ?? carried(String(active.id))
    const target = over ? findLayer(page.layers, String(over.id))?.layer : undefined
    const start = activatorEvent as PointerEvent
    let drop: Drop | null = null
    if (over && target && 'clientY' in start) {
      const at = (start.clientY + delta.y - over.rect.top) / over.rect.height
      const zone: Drop['zone'] = isContainer(target)
        ? at < 0.25
          ? 'after'
          : at > 0.75
            ? 'before'
            : 'inside'
        : at < 0.5
          ? 'after'
          : 'before'
      const candidate = { target: target.id, zone }
      if (dropMoves(page.layers, layers, candidate)) drop = candidate
    }
    setDrag({ layers, drop })
  }

  // Modifier semantics mirror the page rail: ctrl/meta toggles, shift selects a display range.
  const selectLayer = (layer: LayerId, additive: boolean, range: boolean) => {
    if (!additive && !range) {
      anchor.current = layer
      if (selected.length === 1 && selected[0] === layer) {
        setExpandedLayer((current) => (current === layer ? null : layer))
        return
      }
      selectLayers([layer])
      setExpandedLayer(layer)
      return
    }
    // A range spans the tree's layers, not a block's clean-up.
    const order = rows.filter((row) => !row.block).map((row) => row.placed.layer.id)
    const anchorIndex = anchor.current ? order.indexOf(anchor.current) : -1
    if (range && anchorIndex >= 0) {
      const targetIndex = order.indexOf(layer)
      const span = order.slice(
        Math.min(anchorIndex, targetIndex),
        Math.max(anchorIndex, targetIndex) + 1,
      )
      selectLayers(additive ? [...selected, ...span] : span)
      return
    }
    anchor.current = layer
    selectLayers(
      selected.includes(layer)
        ? selected.filter((selectedLayer) => selectedLayer !== layer)
        : [...selected, layer],
    )
  }

  return (
    <div className='flex min-h-0 flex-1 flex-col'>
      <DndContext
        sensors={sensors}
        collisionDetection={pointerWithin}
        onDragStart={({ active }) => setDrag({ layers: carried(String(active.id)), drop: null })}
        onDragMove={follow}
        onDragCancel={() => setDrag(null)}
        onDragEnd={() => {
          const moves = drag?.drop ? dropMoves(page.layers, drag.layers, drag.drop) : null
          setDrag(null)
          if (moves?.length) send(moveLayers, moves)
        }}
      >
        <ScrollArea className='min-h-0 flex-1'>
          <div className='py-0.5'>
            {rows.map((row, index) => {
              const { placed, depth, block } = row
              const { layer } = placed
              // A block's clean-up goes where its block goes, so it's selected alone.
              const patched: Patched = block ? { block: block.id, part: 'cleanup' } : layer.id
              return (
                <LayerRow
                  key={layer.id}
                  ref={layer.id === topmost ? topmostRow : undefined}
                  layer={layer}
                  name={block ? t('layers.parts.cleanup') : localizedLayerName(layer, index, t)}
                  patched={patched}
                  depth={depth}
                  selected={selected.includes(layer.id)}
                  masks={masksOf(row).map(({ mask, patched }) => ({
                    mask,
                    picked: selected.includes(mask.id),
                    // A click picks it for the brush, and Shift turns it off or on, as on a
                    // Photoshop layer mask's thumbnail.
                    onPick: (toggle) => {
                      if (toggle) {
                        send(setVisibility, [patched], !mask.visible, null)
                        return
                      }
                      anchor.current = layer.id
                      selectLayers([mask.id])
                    },
                  }))}
                  expanded={expandedLayer === layer.id}
                  movable={!block}
                  onSelect={(event) =>
                    block
                      ? selectLayer(layer.id, false, false)
                      : selectLayer(layer.id, event.ctrlKey || event.metaKey, event.shiftKey)
                  }
                  onToggle={() => send(setVisibility, [patched], !layer.visible, null)}
                  onLock={() => send(setLocked, [patched], !layer.locked)}
                  lockedAbove={placed.ancestors.some((ancestor) => ancestor.locked)}
                  carried={[...placed.ancestors, layer].some(({ id }) => drag?.layers.includes(id))}
                  drop={drag?.drop?.target === layer.id ? drag.drop.zone : undefined}
                  onDelete={
                    !block && isRemovableLayer(placed) ? () => deletion.mutate(layer.id) : undefined
                  }
                />
              )
            })}
            {rows.length === 0 && <EmptyInspector>{t('layers.empty')}</EmptyInspector>}
          </div>
        </ScrollArea>
        <DragOverlay dropAnimation={null} modifiers={[besidePointer]}>
          {drag && (
            <div className='w-fit max-w-56 truncate rounded-md border border-border bg-popover px-2 py-1 text-[11px] font-medium shadow-sm'>
              {draggedName(drag.layers)}
            </div>
          )}
        </DragOverlay>
      </DndContext>
    </div>
  )
}

function LayerRow({
  ref,
  layer,
  name,
  patched,
  depth,
  selected,
  masks,
  expanded,
  movable,
  onSelect,
  onToggle,
  onLock,
  lockedAbove,
  carried,
  drop,
  onDelete,
}: {
  ref: Ref<HTMLDivElement> | undefined
  layer: Layer
  name: string
  /** Where its patches go. */
  patched: Patched
  depth: number
  selected: boolean
  /** The masks limiting it, shown beside its icon. */
  masks: { mask: Layer; picked: boolean; onPick: (toggle: boolean) => void }[]
  expanded: boolean
  /** Whether it can be dragged and dropped on, as a block's clean-up can't. */
  movable: boolean
  onSelect: (event: MouseEvent<HTMLElement>) => void
  onToggle: () => void
  onLock: () => void
  /** Whether a layer above it is locked, so it can't be dragged or faded, nor its lock changed. */
  lockedAbove: boolean
  /** Whether the drag in progress carries it. */
  carried: boolean
  /** Where the drag in progress would put its layers relative to this row's layer in the scene:
   * after it shows above the row, before it below. */
  drop: Drop['zone'] | undefined
  onDelete?: () => void
}) {
  const { t } = useTranslation()
  const detail = t(`layers.kinds.${layer.kind}`)
  const Icon = layerIcon(layer)
  const locked = layer.locked || lockedAbove
  const handle = useDraggable({ id: layer.id, disabled: locked || !movable })
  const target = useDroppable({ id: layer.id, disabled: !movable })
  const picked = masks.some((mask) => mask.picked)
  return (
    <div
      ref={ref}
      className='group min-w-0 px-1 py-px'
      style={{ paddingLeft: `${depth * 10 + 4}px` }}
    >
      <div
        data-selected={selected || picked}
        data-expanded={expanded}
        data-carried={carried}
        data-drop={drop === 'inside'}
        className='min-w-0 overflow-hidden rounded-lg transition-colors duration-150 data-[carried=true]:opacity-50 data-[drop=true]:bg-primary/10 data-[drop=true]:ring-1 data-[drop=true]:ring-primary data-[selected=true]:bg-accent motion-reduce:transition-none'
      >
        <div
          ref={(element) => {
            handle.setNodeRef(element)
            target.setNodeRef(element)
          }}
          {...handle.listeners}
          className='relative flex min-w-0 items-center gap-0.5'
        >
          {(drop === 'before' || drop === 'after') && (
            <span
              aria-hidden='true'
              className={`pointer-events-none absolute inset-x-1 z-10 h-0.5 rounded-full bg-primary ${drop === 'after' ? '-top-px' : '-bottom-px'}`}
            />
          )}
          {/* A click on its icon or its name selects it; the name is the button the keyboard
           * reaches. */}
          <div
            className='flex min-w-0 flex-1 items-center gap-0.5 rounded-lg pl-0.5 hover:bg-foreground/[0.05]'
            onClick={onSelect}
          >
            {/* Ringed while a layer with masks is painted, rather than one of them. */}
            <span data-picked={masks.length > 0 && selected} className={thumbnail}>
              <Icon className='size-3.5' />
            </span>
            {masks.map(({ mask, picked, onPick }) => (
              <MaskButton key={mask.id} mask={mask} name={name} picked={picked} onPick={onPick} />
            ))}
            <button
              type='button'
              aria-label={t('layers.edit', { name })}
              aria-expanded={expanded}
              className='min-w-0 flex-1 rounded-md py-1 pr-1.5 pl-1 text-left focus-visible:ring-2 focus-visible:ring-ring/25'
            >
              <span className='block truncate text-[11px] font-medium'>{name}</span>
              <span className='block truncate text-[9px] leading-3 text-muted-foreground'>
                {detail}
              </span>
            </button>
          </div>
          <Tooltip>
            <TooltipTrigger
              render={
                <button
                  type='button'
                  aria-label={
                    layer.locked ? t('layers.unlock', { name }) : t('layers.lock', { name })
                  }
                  aria-pressed={layer.locked}
                  disabled={lockedAbove}
                  className='grid size-6 shrink-0 place-items-center rounded-md text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/25 disabled:pointer-events-none disabled:opacity-50'
                  onClick={onLock}
                />
              }
            >
              {layer.locked ? (
                <Lock className='size-3.5' />
              ) : (
                <LockOpen className='size-3.5 opacity-40' />
              )}
            </TooltipTrigger>
            <TooltipContent side='left'>
              {layer.locked ? t('layers.locked') : t('layers.unlocked')}
            </TooltipContent>
          </Tooltip>
          <button
            type='button'
            aria-label={layer.visible ? t('layers.hide', { name }) : t('layers.show', { name })}
            className='grid size-6 shrink-0 place-items-center rounded-md text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/25'
            onClick={onToggle}
          >
            {layer.visible ? <Eye className='size-3.5' /> : <EyeOff className='size-3.5' />}
          </button>
        </div>
        {expanded && (
          <div className='animate-in duration-150 fade-in slide-in-from-top-1 motion-reduce:animate-none'>
            <LayerEditor
              layer={layer}
              name={name}
              patched={patched}
              locked={locked}
              onDelete={onDelete}
            />
          </div>
        )}
      </div>
    </div>
  )
}

function LayerEditor({
  layer,
  name,
  patched,
  locked,
  onDelete,
}: {
  layer: Layer
  name: string
  patched: Patched
  locked: boolean
  onDelete?: () => void
}) {
  const { t } = useTranslation()
  const [opacity, setOpacity] = useState(layer.opacity * 100)
  const editor = useRef<HTMLDivElement>(null)

  // It opens in view, under its row.
  useEffect(() => {
    editor.current?.scrollIntoView({ block: 'nearest' })
  }, [])

  useEffect(() => {
    setOpacity(layer.opacity * 100)
  }, [layer.id, layer.opacity])

  const fade = useMutation({
    mutationFn: (next: number) => setVisibility([patched], null, next / 100),
    onError: () => setOpacity(layer.opacity * 100),
  })

  return (
    <div ref={editor} className='grid min-w-0 gap-1.5 px-1.5 pt-0.5 pb-1.5'>
      <div className='flex min-w-0 items-center gap-1.5'>
        <span className='shrink-0 text-[8px] font-medium text-muted-foreground uppercase'>
          {t('inspector.opacity')}
        </span>
        <div className='flex min-w-0 flex-1 items-center gap-1.5'>
          <Slider
            aria-label={t('layers.opacityLabel', { name })}
            min={0}
            max={100}
            step={1}
            value={opacity}
            disabled={locked}
            className='[&_[data-slot=slider-thumb]]:size-2'
            onValueChange={setOpacity}
            onValueCommitted={(next) => fade.mutate(next)}
          />
          <span className='w-7 shrink-0 text-right text-[8px] text-muted-foreground tabular-nums'>
            {Math.round(opacity)}%
          </span>
        </div>
        {onDelete && (
          <Tooltip>
            <TooltipTrigger
              render={
                <Button
                  type='button'
                  variant='ghost'
                  size='icon-xs'
                  aria-label={t('layers.delete', { name })}
                  className='size-5 rounded-md text-muted-foreground hover:text-foreground'
                  onClick={onDelete}
                />
              }
            >
              <Trash2 className='size-3' />
            </TooltipTrigger>
            <TooltipContent side='left'>{t('layers.delete', { name })}</TooltipContent>
          </Tooltip>
        )}
      </div>
    </div>
  )
}

/** Photoshop's layer mask symbol, a frame round a filled disc, drawn on lucide's grid so it sits
 * with its icons. The disc takes no stroke, which would grow it by a unit all round and outweigh the
 * row's other icons. */
const LayerMask = createLucideIcon('layer-mask', [
  ['rect', { x: '3', y: '3', width: '18', height: '18', rx: '2', key: 'frame' }],
  ['circle', { cx: '12', cy: '12', r: '4', fill: 'currentColor', stroke: 'none', key: 'disc' }],
])

/** A row's icon, or a mask beside it, as Photoshop's layer thumbnails: ringed while the brush
 * paints it. */
const thumbnail =
  'relative grid size-6 shrink-0 place-items-center rounded-md text-muted-foreground data-[picked=true]:bg-primary/15 data-[picked=true]:text-primary data-[picked=true]:ring-1 data-[picked=true]:ring-primary'

/** A mask beside the layer it limits, as Photoshop shows a layer mask's thumbnail: crossed out in
 * red while it's off. A click picks it for the brush, and Shift-click turns it off or on. */
function MaskButton({
  mask,
  name,
  picked,
  onPick,
}: {
  mask: Layer
  /** Its layer's name. */
  name: string
  picked: boolean
  onPick: (toggle: boolean) => void
}) {
  const { t } = useTranslation()
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <button
            type='button'
            aria-label={t('layers.parts.pick', { part: t('layers.parts.mask'), name })}
            aria-pressed={picked}
            data-picked={picked}
            className={`${thumbnail} hover:bg-foreground/[0.06] hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring/25`}
            onClick={(event) => {
              // The row would select its layer.
              event.stopPropagation()
              onPick(event.shiftKey)
            }}
          />
        }
      >
        <LayerMask className={mask.visible ? 'size-3.5' : 'size-3.5 opacity-40'} />
        {!mask.visible && (
          <X className='absolute inset-0 m-auto size-4 text-destructive' strokeWidth={2.5} />
        )}
      </TooltipTrigger>
      <TooltipContent side='left'>
        {t('layers.parts.mask')}
        <span className='ml-2 opacity-60'>{t('layers.parts.toggle')}</span>
      </TooltipContent>
    </Tooltip>
  )
}

/** A drag's chip below and right of the pointer, as a system drag image sits, rather than over
 * its row's place, so the row under the pointer stays readable. */
const besidePointer: Modifier = ({ transform, activatorEvent, activeNodeRect }) =>
  activatorEvent instanceof PointerEvent && activeNodeRect
    ? {
        ...transform,
        x: transform.x + activatorEvent.clientX - activeNodeRect.left + 12,
        y: transform.y + activatorEvent.clientY - activeNodeRect.top + 12,
      }
    : transform

function EmptyInspector({ children }: { children: React.ReactNode }) {
  return (
    <div className='px-4 py-8 text-center text-[10px] leading-4 text-muted-foreground'>
      {children}
    </div>
  )
}

function layerIcon(layer: Layer): typeof Type {
  switch (layer.kind) {
    case 'group':
      return Folder
    case 'raster':
      return Brush
    case 'text':
    case 'block':
      return Type
    case 'panel':
      return PanelsTopLeft
    case 'balloon':
      return MessageCircle
    case 'shape':
      return Shapes
    default:
      return ImageIcon
  }
}

function localizedLayerName(layer: Layer, index: number, t: TFunction): string {
  if (layer.name) return layer.name
  if (isTextLayer(layer))
    return plainText(layer).trim() || t('layers.textName', { index: index + 1 })
  if (isBlockLayer(layer)) {
    return (
      plainText(layer.translation).trim() ||
      plainText(layer.source).trim() ||
      t('layers.textName', { index: index + 1 })
    )
  }
  return t(`layers.kinds.${layer.kind}`)
}
