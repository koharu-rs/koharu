'use client'

import { DndContext, PointerSensor, useDraggable, useSensor, useSensors } from '@dnd-kit/core'
import {
  autoUpdate,
  flip,
  offset,
  shift,
  useFloating,
  type MiddlewareState,
} from '@floating-ui/react-dom'
import { GripVertical, Pin } from 'lucide-react'
import { useLayoutEffect, type ComponentProps } from 'react'
import { useTranslation } from 'react-i18next'

import { useKoharuStore } from '@/lib/store'
import type { Bounds } from '@koharu/ipc/protocol'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'
import { cn } from '@koharu/ui/lib/utils'

/** The space between the bar and what it's beside, and the canvas's edges, in CSS pixels. */
const GAP = 8

/** A bar beside a selection on the canvas, as Photoshop's Contextual Task Bar sits by one: centred
 * below `bounds`, in page pixels the camera places, or above when there's no room below, kept
 * inside the canvas element, its parent. A bar the canvas is too narrow for starts at its left edge
 * and runs past its right one, which clips no fixed element. Dragged by its grip, it stays where
 * it's dropped, and so does every later one, as Photoshop pins its bar, until its pin is pressed. */
export function ContextBar({
  bounds,
  className,
  ...props
}: { bounds: Bounds } & ComponentProps<'div'>) {
  const camera = useKoharuStore((state) => state.camera)
  const place = useKoharuStore((state) => state.barPlace)
  const setPlace = useKoharuStore((state) => state.setBarPlace)
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 4 } }))
  const { refs, floatingStyles, isPositioned, x, y } = useFloating({
    placement: place ? 'bottom-start' : 'bottom',
    strategy: 'fixed',
    middleware: [
      !place && offset(GAP),
      !place && flip(inCanvas),
      shift((state) => ({ ...inCanvas(state), crossAxis: true })),
    ],
    whileElementsMounted: autoUpdate,
  })

  // Its corner's place, while it's pinned.
  useLayoutEffect(() => {
    const canvas = refs.floating.current?.parentElement
    if (!canvas || !place) return
    refs.setReference({
      contextElement: canvas,
      getBoundingClientRect: () => {
        const { left, top } = canvas.getBoundingClientRect()
        return new DOMRect(left + place.x, top + place.y, 0, 0)
      },
    })
  }, [place, refs])

  // The selection as the canvas shows it, which moves and resizes with the canvas: the box around
  // its corners, turned with the view.
  useLayoutEffect(() => {
    const canvas = refs.floating.current?.parentElement
    if (!canvas || !camera || place) return
    // A page point where the canvas shows it: placed by the camera, then turned about its middle.
    const turn = (camera.turn * Math.PI) / 180
    const [cos, sin] = [Math.cos(turn), Math.sin(turn)]
    const shown = (x: number, y: number) => {
      const dx = x * camera.zoom + camera.x - camera.about_x
      const dy = y * camera.zoom + camera.y - camera.about_y
      return { x: camera.about_x + dx * cos - dy * sin, y: camera.about_y + dx * sin + dy * cos }
    }
    const { x, y, width, height } = bounds
    const corners = [
      shown(x, y),
      shown(x + width, y),
      shown(x, y + height),
      shown(x + width, y + height),
    ]
    const [xs, ys] = [corners.map((corner) => corner.x), corners.map((corner) => corner.y)]
    const [x0, y0, x1, y1] = [Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys)]
    refs.setReference({
      contextElement: canvas,
      getBoundingClientRect: () => {
        const { left, top } = canvas.getBoundingClientRect()
        return new DOMRect(left + x0, top + y0, x1 - x0, y1 - y0)
      },
    })
  }, [bounds, camera, place, refs])

  return (
    <div
      ref={refs.setFloating}
      className='z-20'
      style={{ ...floatingStyles, visibility: isPositioned ? 'visible' : 'hidden' }}
    >
      <DndContext
        sensors={sensors}
        onDragEnd={({ delta }) => {
          const canvas = refs.floating.current?.parentElement?.getBoundingClientRect()
          if (canvas) setPlace({ x: x + delta.x - canvas.left, y: y + delta.y - canvas.top })
        }}
      >
        <Bar className={className} pinned={place !== null} {...props} />
      </DndContext>
    </div>
  )
}

/** The bar itself, where a drag takes it, behind its grip and, once pinned, its pin. */
function Bar({ pinned, className, ...props }: { pinned: boolean } & ComponentProps<'div'>) {
  const { t } = useTranslation()
  const setPlace = useKoharuStore((state) => state.setBarPlace)
  const { attributes, listeners, setNodeRef, transform, isDragging } = useDraggable({ id: 'bar' })
  return (
    <div
      ref={setNodeRef}
      className='flex w-max rounded-xl border border-border bg-[var(--surface-floating)] shadow-[var(--shadow-toolrail)]'
      style={transform ? { transform: `translate(${transform.x}px, ${transform.y}px)` } : undefined}
    >
      <div className='flex w-4 flex-col items-center py-1.5 pl-0.5 text-muted-foreground/70'>
        {pinned && (
          <Tooltip>
            <TooltipTrigger
              aria-label={t('canvas.unpinBar')}
              className='grid size-4 shrink-0 place-items-center rounded-sm text-primary outline-none hover:bg-foreground/[0.06] focus-visible:ring-[3px] focus-visible:ring-ring/50'
              onClick={() => setPlace(null)}
            >
              <Pin className='size-3 fill-current' />
            </TooltipTrigger>
            <TooltipContent>{t('canvas.unpinBar')}</TooltipContent>
          </Tooltip>
        )}
        <Tooltip>
          <TooltipTrigger
            {...attributes}
            {...listeners}
            aria-label={t('canvas.moveBar')}
            data-dragging={isDragging}
            className='grid min-h-0 w-full flex-1 cursor-grab place-items-center rounded-sm outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 active:cursor-grabbing'
          >
            <GripVertical className='size-3' />
          </TooltipTrigger>
          <TooltipContent>{t('canvas.moveBar')}</TooltipContent>
        </Tooltip>
      </div>
      <div
        role='toolbar'
        className={cn('flex items-center gap-1 py-1.5 pr-1.5 pl-0.5', className)}
        {...props}
      />
    </div>
  )
}

/** The canvas, which a fixed bar's own clipping ancestors leave out. */
function inCanvas({ elements }: MiddlewareState) {
  return { boundary: elements.floating.parentElement ?? undefined, padding: GAP }
}
