'use client'

import { invoke } from '@tauri-apps/api/core'
import { ChevronLeft, ChevronRight, Crosshair, Move, Scaling } from 'lucide-react'
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
} from 'react'
import { useTranslation } from 'react-i18next'

import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@koharu/ui/components/alert-dialog'
import { Button } from '@koharu/ui/components/button'
import { Checkbox } from '@koharu/ui/components/checkbox'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '@koharu/ui/components/dialog'
import { Input } from '@koharu/ui/components/input'
import { NativeSelect, NativeSelectOption } from '@koharu/ui/components/native-select'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@koharu/ui/components/number-field'
import { cn } from '@koharu/ui/lib/utils'

interface LetteringBounds {
  x: number
  y: number
  width: number
  height: number
}

export interface LetteringRegion extends LetteringBounds {
  id: string
  name: string
  donor?: LetteringBounds | null
  sourceIds?: string[]
  anchors?: LetteringBounds[]
  superseded?: boolean
  enabled: boolean
  dx: number
  dy: number
  scale: number
  fill: string | null
  outline: string | null
  outlineWidth: number
  whiteCore: 'preserve' | 'transparent' | 'whiteFill'
  polarity: 'auto' | 'darkOnLight' | 'lightOnDark'
}

interface LetteringView {
  width: number
  height: number
  preview: string | null
  staged: boolean
  regions: LetteringRegion[]
}

interface WorkbenchProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  pageId: string | null
  pages: readonly { id: string }[]
  onPageChange?: (id: string) => void
  onEditBase?: (pageId: string, layerId: string) => void
}

type Operation = 'loading' | 'choosing' | 'applying' | 'resetting' | 'editingBase'
type Geometry = Pick<LetteringRegion, 'dx' | 'dy' | 'scale'>
type GeometryDraft = Map<string, Geometry>
type Drag = {
  regions: LetteringRegion[]
  bounds: LetteringBounds
  pointerId: number
  mode: 'move' | 'scale'
  ratio: number
  startX: number
  startY: number
  centerX: number
  centerY: number
  values: GeometryDraft
}

const defaults: Pick<
  LetteringRegion,
  'dx' | 'dy' | 'scale' | 'fill' | 'outline' | 'outlineWidth' | 'whiteCore' | 'polarity'
> = {
  dx: 0,
  dy: 0,
  scale: 1,
  fill: null,
  outline: null,
  outlineWidth: 0,
  whiteCore: 'preserve',
  polarity: 'auto',
}

const clampOffset = (value: number) => Math.min(8192, Math.max(-8192, Math.round(value)))
const clampScale = (value: number) => Math.min(3, Math.max(0.25, value))
const round = (value: number, places = 1) => Number(value.toFixed(places))

function geometry(region: LetteringRegion, draft?: Geometry) {
  const { dx, dy, scale } = draft ?? region
  const anchor = region.donor ?? region
  const width = anchor.width * scale
  const height = anchor.height * scale
  return {
    x: anchor.x + dx + (anchor.width - width) / 2,
    y: anchor.y + dy + (anchor.height - height) / 2,
    width,
    height,
  }
}

function bounds(rects: readonly LetteringBounds[]): LetteringBounds {
  const x = Math.min(...rects.map((rect) => rect.x))
  const y = Math.min(...rects.map((rect) => rect.y))
  return {
    x,
    y,
    width: Math.max(...rects.map((rect) => rect.x + rect.width)) - x,
    height: Math.max(...rects.map((rect) => rect.y + rect.height)) - y,
  }
}

function translate(regions: LetteringRegion[], dx: number, dy: number): GeometryDraft {
  // Restrict the shared translation, rather than clamping each region and losing spacing.
  const x = Math.round(
    Math.min(
      Math.min(...regions.map((r) => 8192 - r.dx)),
      Math.max(Math.max(...regions.map((r) => -8192 - r.dx)), dx),
    ),
  )
  const y = Math.round(
    Math.min(
      Math.min(...regions.map((r) => 8192 - r.dy)),
      Math.max(Math.max(...regions.map((r) => -8192 - r.dy)), dy),
    ),
  )
  return new Map(regions.map(({ id, dx, dy, scale }) => [id, { dx: dx + x, dy: dy + y, scale }]))
}

function scaleGroup(
  regions: LetteringRegion[],
  group: LetteringBounds,
  factor: number,
): GeometryDraft {
  const centerX = group.x + group.width / 2
  const centerY = group.y + group.height / 2
  const offsets = regions.map((region) => {
    const box = geometry(region)
    return [box.x + box.width / 2 - centerX, box.y + box.height / 2 - centerY] as const
  })
  let min = Math.max(...regions.map((region) => 0.25 / region.scale))
  let max = Math.min(...regions.map((region) => 3 / region.scale))
  for (const [index, region] of regions.entries()) {
    const [x, y] = offsets[index]!
    for (const [d, offset] of [
      [region.dx, x],
      [region.dy, y],
    ] as const) {
      if (!offset) continue
      const low = 1 + (-8192 - d) / offset
      const high = 1 + (8192 - d) / offset
      min = Math.max(min, Math.min(low, high))
      max = Math.min(max, Math.max(low, high))
    }
  }
  const ratio = Math.max(min, Math.min(max, factor))
  return new Map(
    regions.map((region, index) => {
      const [x, y] = offsets[index]!
      return [
        region.id,
        {
          dx: clampOffset(region.dx + x * (ratio - 1)),
          dy: clampOffset(region.dy + y * (ratio - 1)),
          scale: clampScale(round(region.scale * ratio, 4)),
        },
      ]
    }),
  )
}

const nativeSources = (region: LetteringRegion) =>
  region.sourceIds ??
  (region.id === 'unassigned' || region.id.startsWith('manual-') ? [] : [region.id])

const samplingRect = ({ x, y, width, height }: LetteringBounds): LetteringBounds => ({
  x,
  y,
  width,
  height,
})

function intersect(a: LetteringBounds, b: LetteringBounds): LetteringBounds[] {
  const x = Math.max(a.x, b.x)
  const y = Math.max(a.y, b.y)
  const width = Math.min(a.x + a.width, b.x + b.width) - x
  const height = Math.min(a.y + a.height, b.y + b.height) - y
  return width > 0 && height > 0 ? [{ x, y, width, height }] : []
}

function reframeAnchors(old: LetteringRegion, next: LetteringBounds) {
  return old.anchors?.map((rect) => {
    const xScale = next.width / old.width
    const yScale = next.height / old.height
    const x = Math.min(next.x + next.width - 1, next.x + Math.round((rect.x - old.x) * xScale))
    const y = Math.min(next.y + next.height - 1, next.y + Math.round((rect.y - old.y) * yScale))
    return {
      x,
      y,
      width: Math.max(1, Math.min(next.x + next.width - x, Math.round(rect.width * xScale))),
      height: Math.max(1, Math.min(next.y + next.height - y, Math.round(rect.height * yScale))),
    }
  })
}

function visibleRegions(regions: LetteringRegion[]) {
  const superseded = new Set(regions.flatMap((region) => region.sourceIds ?? []))
  return regions.filter((region) => !superseded.has(region.id))
}

export function LetteringWorkbench({ open, onOpenChange, ...props }: WorkbenchProps) {
  const [auto, setAuto] = useState(true)
  const closeGuard = useRef<(() => Promise<boolean>) | null>(null)
  const { t } = useTranslation()
  const requestClose = async () => {
    if (!closeGuard.current || (await closeGuard.current())) onOpenChange(false)
  }
  return (
    <Dialog
      open={open}
      onOpenChange={(value) => {
        if (!value) void requestClose()
      }}
    >
      <DialogContent
        showCloseButton={false}
        className='flex h-[calc(100dvh-1rem)] w-[calc(100vw-1rem)] max-w-none flex-col gap-0 overflow-hidden p-0 sm:max-w-none'
      >
        {open && props.pageId ? (
          <WorkbenchPage
            key={props.pageId}
            {...props}
            pageId={props.pageId}
            auto={auto}
            setAuto={setAuto}
            closeGuard={closeGuard}
            requestClose={requestClose}
          />
        ) : (
          <div className='flex items-center justify-between gap-3 p-3'>
            <div>
              <DialogTitle>{t('lettering.title')}</DialogTitle>
              <DialogDescription>{t('lettering.noPage')}</DialogDescription>
            </div>
            <Button variant='outline' onClick={() => void requestClose()}>
              {t('lettering.close')}
            </Button>
          </div>
        )}
      </DialogContent>
    </Dialog>
  )
}

function WorkbenchPage({
  pageId,
  pages,
  onPageChange,
  onEditBase,
  auto,
  setAuto,
  closeGuard,
  requestClose,
}: Omit<WorkbenchProps, 'open' | 'onOpenChange' | 'pageId'> & {
  pageId: string
  auto: boolean
  setAuto: (auto: boolean) => void
  closeGuard: { current: (() => Promise<boolean>) | null }
  requestClose: () => Promise<void>
}) {
  const { t } = useTranslation()
  const [view, setView] = useState<LetteringView | null>(null)
  const [regions, setRegions] = useState<LetteringRegion[]>([])
  const [selection, setSelection] = useState<string[]>([])
  const [error, setError] = useState<string | null>(null)
  const [busy, setBusy] = useState<Operation | null>('loading')
  const [dirty, setDirty] = useState(false)
  const [resetOpen, setResetOpen] = useState(false)
  const resetGuard = useRef(false)
  const [zoom, setZoom] = useState(1)
  const [pictureMode, setPictureMode] = useState<'result' | 'source' | 'donor' | 'aligned'>(
    'result',
  )
  const [reference, setReference] = useState<string | null>(null)
  const [loadingReference, setLoadingReference] = useState(false)
  const picture = pictureMode === 'result' ? view?.preview : reference
  const [canvas, setCanvas] = useState({ width: 0, height: 0 })
  const [ghost, setGhost] = useState<GeometryDraft | null>(null)
  const viewport = useRef<HTMLDivElement>(null)
  const imageSurface = useRef<HTMLDivElement>(null)
  const rows = useRef<Record<string, HTMLButtonElement | null>>({})
  const boxes = useRef<Record<string, HTMLDivElement | null>>({})
  const active = useRef(true)
  const draft = useRef<LetteringRegion[]>([])
  const revision = useRef(0)
  const savedRevision = useRef(0)
  const task = useRef<Operation | null>('loading')
  const dragging = useRef<Drag | null>(null)
  const pageIndex = pages.findIndex((page) => page.id === pageId)
  const [pageInput, setPageInput] = useState(String(pageIndex + 1))

  useEffect(() => {
    let current = true
    if (pictureMode !== 'result') {
      void invoke<string | null>('lettering_workspace_reference', {
        pageId,
        translated: pictureMode === 'donor' || pictureMode === 'aligned',
        ...(pictureMode === 'aligned' ? { registered: true } : {}),
      })
        .then((reference) => {
          if (current) setReference(reference)
        })
        .catch((cause: unknown) => {
          if (current) setError(String(cause))
        })
        .finally(() => {
          if (current) setLoadingReference(false)
        })
    }
    return () => {
      current = false
    }
  }, [pictureMode, pageId, view])

  const accept = useCallback((next: LetteringView, replaceEdits: boolean) => {
    setView(next)
    if (!replaceEdits) return
    draft.current = next.regions
    setRegions(next.regions)
    setSelection((value) => {
      const ids = visibleRegions(next.regions).map(({ id }) => id)
      const keep = value.filter((id) => ids.includes(id))
      return keep.length || !ids[0] ? keep : [ids[0]]
    })
  }, [])

  useEffect(() => {
    let current = true
    active.current = true
    void invoke<LetteringView>('lettering_workspace_state', { pageId })
      .then((next) => {
        if (current) accept(next, true)
      })
      .catch((cause: unknown) => {
        if (current) setError(String(cause))
      })
      .finally(() => {
        if (!current) return
        task.current = null
        setBusy(null)
      })
    return () => {
      current = false
      active.current = false
    }
  }, [accept, pageId])

  useEffect(() => {
    const el = viewport.current
    if (!el) return
    const observer = new ResizeObserver(([entry]) => {
      if (!entry) return
      const { width, height } = entry.contentRect
      setCanvas({ width, height })
    })
    observer.observe(el)
    return () => observer.disconnect()
  }, [])

  const apply = useCallback(
    async (force = false) => {
      if (!view?.staged || task.current || dragging.current || resetGuard.current) return false
      if (!force && revision.current === savedRevision.current) return true
      const submittedRevision = revision.current
      const payload = draft.current
      task.current = 'applying'
      setBusy('applying')
      setError(null)
      try {
        const next = await invoke<LetteringView>('lettering_workspace_apply', {
          pageId,
          regions: payload,
        })
        if (!active.current) return false
        savedRevision.current = submittedRevision
        const isLatest = revision.current === submittedRevision
        // A completed preview can update while edits continue, but only its own revision is saved.
        accept(next, isLatest)
        setDirty(!isLatest)
        return isLatest
      } catch (cause) {
        if (active.current) setError(String(cause))
        return false
      } finally {
        task.current = null
        if (active.current) setBusy(null)
      }
    },
    [accept, pageId, view?.staged],
  )

  useEffect(() => {
    if (!auto || !dirty || busy || error || ghost || resetOpen) return
    const timeout = window.setTimeout(() => void apply(), 260)
    return () => window.clearTimeout(timeout)
  }, [apply, auto, busy, dirty, error, ghost, regions, resetOpen])

  const leave = useCallback(async () => {
    if (task.current || dragging.current || resetGuard.current) return false
    if (revision.current === savedRevision.current) return true
    if (auto) return apply()
    setError(t('lettering.unapplied'))
    return false
  }, [apply, auto, t])

  useEffect(() => {
    closeGuard.current = leave
    return () => {
      closeGuard.current = null
    }
  }, [closeGuard, leave])

  const replace = (next: LetteringRegion[]) => {
    if (
      !view?.staged ||
      resetGuard.current ||
      task.current === 'loading' ||
      task.current === 'choosing' ||
      task.current === 'resetting' ||
      task.current === 'editingBase'
    )
      return
    revision.current += 1
    draft.current = next
    setRegions(next)
    setDirty(true)
    setError(null)
  }

  const patch = (id: string, update: Partial<LetteringRegion>) => {
    replace(draft.current.map((region) => (region.id === id ? { ...region, ...update } : region)))
  }

  const discard = () => {
    if (task.current || dragging.current || !view || resetGuard.current) return
    // The most recent backend view is the authoritative saved revision.
    accept(view, true)
    revision.current = savedRevision.current
    setDirty(false)
    setError(null)
  }

  const choose = async () => {
    if (!(await leave()) || task.current) return
    task.current = 'choosing'
    setBusy('choosing')
    setError(null)
    try {
      const next = await invoke<LetteringView | null>('lettering_workspace_choose', { pageId })
      if (active.current && next) {
        accept(next, true)
        if (next.staged) {
          revision.current += 1
          setDirty(true)
        }
      }
    } catch (cause) {
      if (active.current) setError(String(cause))
    } finally {
      task.current = null
      if (active.current) setBusy(null)
    }
  }

  const changePage = async (index: number) => {
    const id = pages[index]?.id
    if (id && id !== pageId && onPageChange && (await leave())) onPageChange(id)
  }

  const selectFromList = (id: string, toggle = false) => {
    setSelection((value) =>
      !toggle
        ? [id]
        : value.includes(id)
          ? value.filter((selected) => selected !== id)
          : [...value, id],
    )
    boxes.current[id]?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' })
  }

  const askReset = (value: boolean) => {
    if (task.current || dragging.current) return
    resetGuard.current = value
    setResetOpen(value)
  }

  const reset = async () => {
    if (!resetGuard.current || task.current || dragging.current) return
    task.current = 'resetting'
    setBusy('resetting')
    setError(null)
    try {
      const next = await invoke<LetteringView>('lettering_workspace_reset', { pageId })
      if (!active.current) return
      accept(next, true)
      savedRevision.current = revision.current
      setDirty(false)
    } catch (cause) {
      if (active.current) setError(String(cause))
    } finally {
      task.current = null
      resetGuard.current = false
      if (active.current) {
        setResetOpen(false)
        setBusy(null)
      }
    }
  }

  const editBase = async () => {
    if (!onEditBase || !view || task.current || dragging.current || resetGuard.current) return
    if (revision.current !== savedRevision.current && !(await apply())) return
    if (!active.current || task.current || dragging.current || resetGuard.current) return
    task.current = 'editingBase'
    setBusy('editingBase')
    setError(null)
    try {
      const layerId = await invoke<string>('lettering_workspace_edit_base', {
        pageId,
        label: t('lettering.baseLayer'),
      })
      if (active.current) onEditBase(pageId, layerId)
    } catch (cause) {
      if (active.current) setError(String(cause))
    } finally {
      task.current = null
      if (active.current) setBusy(null)
    }
  }

  const editable =
    Boolean(view?.staged) &&
    busy !== 'loading' &&
    busy !== 'choosing' &&
    busy !== 'resetting' &&
    busy !== 'editingBase' &&
    !resetOpen
  const visible = visibleRegions(regions)
  const targets = visible.filter(({ id }) => selection.includes(id))
  const focusId = selection.at(-1)
  const focused = targets.find(({ id }) => id === focusId)
  const multiple = targets.length > 1
  const manual = focused?.id.startsWith('manual-')
  const regionName = (region: LetteringRegion) =>
    region.id.startsWith('manual-') ? t('lettering.manualRegion') : region.name

  const addManualRegion = () => {
    if (!view || !editable || dragging.current || view.width < 1 || view.height < 1) return
    const width = Math.max(1, Math.round(view.width / 5))
    const height = Math.max(1, Math.round(view.height / 5))
    const id = `manual-${crypto.randomUUID()}`
    replace([
      ...draft.current,
      {
        ...defaults,
        id,
        name: t('lettering.manualRegion'),
        x: Math.floor((view.width - width) / 2),
        y: Math.floor((view.height - height) / 2),
        width,
        height,
        enabled: true,
      },
    ])
    setSelection([id])
    // The newly appended row doesn't exist until React has rendered it.
    requestAnimationFrame(() =>
      rows.current[id]?.scrollIntoView?.({ block: 'nearest', inline: 'nearest' }),
    )
  }

  const deleteManualRegion = (id: string) => {
    if (!editable || dragging.current || !id.startsWith('manual-')) return
    const index = draft.current.findIndex((region) => region.id === id)
    if (index < 0) return
    const next = draft.current.filter((region) => region.id !== id)
    replace(next)
    const restored = visibleRegions(next)
    const nextId = restored[Math.min(index, restored.length - 1)]?.id
    setSelection(nextId ? [nextId] : [])
  }

  const [splitAt, setSplitAt] = useState(50)
  const splitRegion = (axis: 'x' | 'y') => {
    if (!focused || multiple || focused.id === 'unassigned' || !editable || dragging.current) return
    const extent = axis === 'x' ? 'width' : 'height'
    if (focused[extent] < 2) return
    const pivot = Math.min(
      focused[extent] - 1,
      Math.max(1, Math.round((focused[extent] * splitAt) / 100)),
    )
    const sourceIds = nativeSources(focused)
    const half = (start: number, length: number): LetteringRegion => ({
      id: `manual-${crypto.randomUUID()}`,
      name: t('lettering.manualRegion'),
      x: focused.x,
      y: focused.y,
      width: focused.width,
      height: focused.height,
      enabled: focused.enabled,
      dx: focused.dx,
      dy: focused.dy,
      scale: focused.scale,
      fill: focused.fill,
      outline: focused.outline,
      outlineWidth: focused.outlineWidth,
      whiteCore: focused.whiteCore,
      polarity: focused.polarity,
      [axis]: focused[axis] + start,
      [extent]: length,
      ...(sourceIds.length ? { sourceIds } : {}),
    })
    const halves = [half(0, pivot), half(pivot, focused[extent] - pivot)]
    if (focused.anchors?.length) {
      for (const child of halves) {
        child.anchors = focused.anchors.flatMap((rect) => intersect(rect, child))
        if (!child.anchors.length) {
          setError(t('lettering.splitEmpty'))
          return
        }
      }
    }
    replace(
      draft.current.flatMap((region) =>
        region.id !== focused.id
          ? [region]
          : [...(region.id.startsWith('manual-') ? [] : [region]), ...halves],
      ),
    )
    setSelection(halves.map(({ id }) => id))
  }

  const mergeAnchors = [
    ...new Map(
      targets
        .flatMap((region) => region.anchors ?? [samplingRect(region)])
        .map((rect) => [`${rect.x}:${rect.y}:${rect.width}:${rect.height}`, rect]),
    ).values(),
  ]
  const mergeSources = [...new Set(targets.flatMap(nativeSources))]
  const exceedMergeLimit = mergeAnchors.length > 32 || mergeSources.length > 32
  const mergeRegions = () => {
    if (
      !multiple ||
      !editable ||
      dragging.current ||
      targets.some((region) => region.id === 'unassigned') ||
      exceedMergeLimit
    )
      return
    const sourceIds = mergeSources
    const appearance = focused ?? targets[0]!
    const merged: LetteringRegion = {
      ...defaults,
      ...bounds(mergeAnchors),
      anchors: mergeAnchors,
      id: `manual-${crypto.randomUUID()}`,
      name: t('lettering.manualRegion'),
      enabled: targets.some((region) => region.enabled),
      fill: appearance.fill,
      outline: appearance.outline,
      outlineWidth: appearance.outlineWidth,
      whiteCore: appearance.whiteCore,
      polarity: appearance.polarity,
      ...(sourceIds.length ? { sourceIds } : {}),
    }
    replace([
      ...draft.current.filter(
        (region) => !region.id.startsWith('manual-') || !selection.includes(region.id),
      ),
      merged,
    ])
    setSelection([merged.id])
  }

  const updateTransform = (values: GeometryDraft) => {
    if (
      !draft.current.some((region) => {
        const value = values.get(region.id)
        return (
          value &&
          (value.dx !== region.dx || value.dy !== region.dy || value.scale !== region.scale)
        )
      })
    )
      return
    replace(
      draft.current.map((region) => {
        const value = values.get(region.id)
        return value ? { ...region, ...value } : region
      }),
    )
  }

  const fit = view
    ? Math.min((canvas.width - 20) / view.width, (canvas.height - 20) / view.height)
    : 0
  const ratio = Math.max(0, fit) * zoom

  const startDrag = (
    event: ReactPointerEvent<HTMLButtonElement>,
    moving: LetteringRegion[],
    mode: Drag['mode'],
  ) => {
    if (!editable || !moving.length || event.button !== 0 || dragging.current || !ratio) return
    const rect = imageSurface.current?.getBoundingClientRect()
    if (!rect) return
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    const group = bounds(moving.map((region) => geometry(region)))
    const drag = {
      regions: moving,
      bounds: group,
      pointerId: event.pointerId,
      mode,
      ratio,
      startX: event.clientX,
      startY: event.clientY,
      centerX: rect.left + (group.x + group.width / 2) * ratio,
      centerY: rect.top + (group.y + group.height / 2) * ratio,
      values: new Map(),
    }
    dragging.current = drag
    setGhost(drag.values)
  }

  const updateDrag = (event: ReactPointerEvent<HTMLButtonElement>) => {
    const drag = dragging.current
    if (!drag || event.pointerId !== drag.pointerId) return
    const dx = event.clientX - drag.startX
    const dy = event.clientY - drag.startY
    if (drag.mode === 'move') {
      drag.values = translate(drag.regions, dx / drag.ratio, dy / drag.ratio)
    } else {
      const vx = drag.startX - drag.centerX
      const vy = drag.startY - drag.centerY
      const projection = (vx * dx + vy * dy) / Math.max(1, vx * vx + vy * vy)
      drag.values = scaleGroup(drag.regions, drag.bounds, 1 + projection)
    }
    setGhost(drag.values)
  }

  const stopDrag = (event: ReactPointerEvent<HTMLButtonElement>, commit: boolean) => {
    const drag = dragging.current
    if (!drag || event.pointerId !== drag.pointerId) return
    if (commit) updateDrag(event)
    dragging.current = null
    setGhost(null)
    if (commit) updateTransform(drag.values)
  }

  const dragHandlers = {
    onPointerMove: updateDrag,
    onPointerUp: (event: ReactPointerEvent<HTMLButtonElement>) => stopDrag(event, true),
    onPointerCancel: (event: ReactPointerEvent<HTMLButtonElement>) => stopDrag(event, false),
    onLostPointerCapture: (event: ReactPointerEvent<HTMLButtonElement>) => stopDrag(event, false),
  }

  const transformHandles = (moving: LetteringRegion[]) => (
    <>
      <Button
        size='icon-sm'
        type='button'
        variant='secondary'
        className='pointer-events-auto absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 cursor-move touch-none shadow'
        aria-label={t('lettering.move')}
        title={t('lettering.move')}
        onPointerDown={(event) => startDrag(event, moving, 'move')}
        {...dragHandlers}
      >
        <Move />
      </Button>
      <Button
        size='icon-sm'
        type='button'
        variant='secondary'
        className='pointer-events-auto absolute right-0 bottom-0 cursor-nwse-resize touch-none shadow'
        aria-label={t('lettering.resize')}
        title={t('lettering.resize')}
        onPointerDown={(event) => startDrag(event, moving, 'scale')}
        {...dragHandlers}
      >
        <Scaling />
      </Button>
    </>
  )
  const group = multiple
    ? bounds(targets.map((region) => geometry(region, ghost?.get(region.id))))
    : null

  return (
    <>
      <header className='flex shrink-0 flex-wrap items-center justify-between gap-2 border-b px-3 py-2'>
        <div className='min-w-40'>
          <DialogTitle>{t('lettering.title')}</DialogTitle>
          <DialogDescription className='sr-only'>{t('lettering.description')}</DialogDescription>
        </div>
        <form
          className='flex items-center gap-1'
          onSubmit={(event) => {
            event.preventDefault()
            const index = Number(pageInput) - 1
            if (!Number.isInteger(index) || index < 0 || index >= pages.length) {
              setPageInput(String(pageIndex + 1))
              return
            }
            void changePage(index)
          }}
        >
          <Button
            type='button'
            size='icon-sm'
            variant='outline'
            aria-label={t('lettering.previousPage')}
            disabled={!onPageChange || pageIndex <= 0 || !!busy}
            onClick={() => void changePage(pageIndex - 1)}
          >
            <ChevronLeft />
          </Button>
          <Input
            type='number'
            min={1}
            max={pages.length}
            step={1}
            value={pageInput}
            aria-label={t('lettering.pageNumber')}
            disabled={!onPageChange || !!busy}
            className='w-16'
            onChange={(event) => setPageInput(event.currentTarget.value)}
          />
          <span className='text-xs tabular-nums'>/ {pages.length}</span>
          <Button type='submit' size='sm' variant='ghost' disabled={!onPageChange || !!busy}>
            {t('lettering.go')}
          </Button>
          <Button
            type='button'
            size='icon-sm'
            variant='outline'
            aria-label={t('lettering.nextPage')}
            disabled={!onPageChange || pageIndex < 0 || pageIndex >= pages.length - 1 || !!busy}
            onClick={() => void changePage(pageIndex + 1)}
          >
            <ChevronRight />
          </Button>
        </form>
        <div className='flex flex-wrap items-center gap-2'>
          {onEditBase && (
            <Button
              variant='outline'
              disabled={!view || !!busy || !!ghost}
              title={t('lettering.editBaseHint')}
              onClick={() => void editBase()}
            >
              {t('lettering.editBase')}
            </Button>
          )}
          <Button variant='outline' disabled={!!busy} onClick={() => void choose()}>
            {t('lettering.choose')}
          </Button>
          <label className='flex items-center gap-2 whitespace-nowrap'>
            <Checkbox checked={auto} onCheckedChange={(checked) => setAuto(checked === true)} />
            {t('lettering.autoApply')}
          </label>
          <Button disabled={!editable || !!busy || !!ghost} onClick={() => void apply(true)}>
            {t('lettering.apply')}
          </Button>
          {dirty && (
            <Button variant='ghost' disabled={!!busy || !!ghost} onClick={discard}>
              {t('lettering.discard')}
            </Button>
          )}
          <Button
            variant='outline'
            disabled={!!busy || !!ghost || !view?.staged}
            onClick={() => askReset(true)}
          >
            {t('lettering.resetPage')}
          </Button>
          <Button variant='ghost' disabled={!!busy || !!ghost} onClick={() => void requestClose()}>
            {t('lettering.close')}
          </Button>
        </div>
      </header>
      <AlertDialog open={resetOpen} onOpenChange={askReset}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t('lettering.resetPage')}</AlertDialogTitle>
            <AlertDialogDescription>
              {t('lettering.resetPageDescription')}
              {dirty && (
                <>
                  <br />
                  {t('lettering.resetPendingDescription')}
                </>
              )}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel disabled={busy === 'resetting'}>
              {t('lettering.cancel')}
            </AlertDialogCancel>
            <AlertDialogAction variant='destructive' disabled={!!busy} onClick={() => void reset()}>
              {t(busy === 'resetting' ? 'lettering.resetting' : 'lettering.resetPage')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
      {error && (
        <p role='alert' className='shrink-0 border-b bg-destructive/10 px-3 py-2 break-words'>
          {error}
        </p>
      )}
      <div className='grid min-h-0 flex-1 grid-cols-[minmax(0,1fr)_minmax(13rem,24rem)] max-lg:grid-cols-[minmax(0,1fr)_minmax(13rem,30%)]'>
        <section className='flex min-h-0 min-w-0 flex-col bg-muted/40'>
          <div className='flex h-10 shrink-0 items-center gap-1.5 border-b px-2'>
            <span className='text-xs text-muted-foreground'>{t('lettering.canvasZoom')}</span>
            <Button
              size='xs'
              variant='outline'
              aria-label={t('lettering.zoomOut')}
              disabled={zoom <= 0.5 || !!ghost}
              onClick={() => setZoom(Math.max(0.5, zoom - 0.25))}
            >
              −
            </Button>
            <Button
              size='xs'
              variant='outline'
              aria-label={t('lettering.fitPage')}
              disabled={!!ghost}
              onClick={() => setZoom(1)}
            >
              {Math.round(zoom * 100)}%
            </Button>
            <Button
              size='xs'
              variant='outline'
              aria-label={t('lettering.zoomIn')}
              disabled={zoom >= 4 || !!ghost}
              onClick={() => setZoom(Math.min(4, zoom + 0.25))}
            >
              +
            </Button>
            <NativeSelect
              aria-label={t('lettering.pictureMode')}
              className='h-7'
              value={pictureMode}
              disabled={!!ghost || !!busy}
              onChange={(event) => {
                const next = event.currentTarget.value
                if (
                  next !== 'result' &&
                  next !== 'source' &&
                  next !== 'donor' &&
                  next !== 'aligned'
                )
                  return
                setReference(null)
                setLoadingReference(next !== 'result')
                setPictureMode(next)
              }}
            >
              <NativeSelectOption value='result'>{t('lettering.pictureResult')}</NativeSelectOption>
              <NativeSelectOption value='source'>{t('lettering.pictureSource')}</NativeSelectOption>
              <NativeSelectOption value='donor' disabled={!view?.staged}>
                {t('lettering.pictureDonor')}
              </NativeSelectOption>
              <NativeSelectOption value='aligned' disabled={!view?.staged}>
                {t('lettering.pictureAligned')}
              </NativeSelectOption>
            </NativeSelect>
            <span role='status' className='text-xs text-muted-foreground'>
              {busy ? t(`lettering.${busy}` as const) : dirty ? t('lettering.pending') : ''}
            </span>
          </div>
          <div
            ref={viewport}
            className='min-h-0 flex-1 overflow-auto'
            aria-label={t('lettering.canvas')}
          >
            {view && ratio > 0 ? (
              <div
                className='grid min-h-full min-w-full place-items-center p-2.5'
                style={{
                  width: Math.max(canvas.width, view.width * ratio + 20),
                  height: Math.max(canvas.height, view.height * ratio + 20),
                }}
              >
                <div
                  ref={imageSurface}
                  className='relative shrink-0 overflow-hidden bg-white shadow-sm'
                  style={{ width: view.width * ratio, height: view.height * ratio }}
                >
                  {picture ? (
                    // The backend supplies an already encoded, local preview data URL.
                    // eslint-disable-next-line @next/next/no-img-element
                    <img
                      alt={t('lettering.preview')}
                      src={picture}
                      draggable={false}
                      className='pointer-events-none block size-full select-none'
                    />
                  ) : (
                    <p className='p-3 text-sm text-black'>
                      {t(loadingReference ? 'lettering.loading' : 'lettering.noPreview')}
                    </p>
                  )}
                  {pictureMode === 'result' && !multiple && manual && focused && (
                    <div
                      aria-hidden='true'
                      className='pointer-events-none absolute border border-dashed border-sky-600'
                      style={{
                        left: focused.x * ratio,
                        top: focused.y * ratio,
                        width: focused.width * ratio,
                        height: focused.height * ratio,
                      }}
                    />
                  )}
                  {pictureMode === 'result' &&
                    visible.map((region, index) => {
                      if (
                        region.id === 'unassigned' &&
                        !region.donor &&
                        region.width >= view.width &&
                        region.height >= view.height
                      )
                        return null
                      const isCurrent = selection.includes(region.id)
                      const box = geometry(region, ghost?.get(region.id))
                      const label = regionName(region) || String(index + 1)
                      return (
                        <div
                          key={region.id}
                          ref={(element) => {
                            boxes.current[region.id] = element
                          }}
                          className={cn(
                            'pointer-events-none absolute border border-violet-600',
                            isCurrent
                              ? 'z-10 border-2 border-violet-700 ring-1 ring-white'
                              : 'border-dashed',
                            !region.enabled && 'border-gray-600',
                          )}
                          style={{
                            left: box.x * ratio,
                            top: box.y * ratio,
                            width: box.width * ratio,
                            height: box.height * ratio,
                          }}
                        >
                          <Button
                            size='icon-sm'
                            type='button'
                            variant={region.enabled ? 'default' : 'outline'}
                            className='pointer-events-auto absolute inset-s-0 top-0 h-6 min-w-6 rounded-sm px-0.5 text-[10px]'
                            role='checkbox'
                            aria-checked={region.enabled}
                            aria-label={label}
                            title={label}
                            disabled={!editable}
                            onClick={() => {
                              patch(region.id, { enabled: !region.enabled })
                            }}
                          >
                            {region.enabled ? '✓' : '□'}
                            {index + 1}
                          </Button>
                          <Button
                            size='icon-xs'
                            type='button'
                            variant='secondary'
                            className='pointer-events-auto absolute end-0 top-0 shadow'
                            aria-label={t('lettering.focusRegion', { name: label })}
                            title={t('lettering.focusRegion', { name: label })}
                            aria-pressed={isCurrent}
                            disabled={!!ghost}
                            onClick={(event) => {
                              setSelection((value) =>
                                event.shiftKey || event.metaKey || event.ctrlKey
                                  ? value.includes(region.id)
                                    ? value.filter((id) => id !== region.id)
                                    : [...value, region.id]
                                  : [region.id],
                              )
                              rows.current[region.id]?.scrollIntoView?.({
                                block: 'nearest',
                                inline: 'nearest',
                              })
                            }}
                          >
                            <Crosshair />
                          </Button>
                          {isCurrent && !multiple && editable && transformHandles([region])}
                        </div>
                      )
                    })}
                  {group && pictureMode === 'result' && editable && (
                    <div
                      className='pointer-events-none absolute z-20 border-2 border-sky-700 ring-1 ring-white'
                      style={{
                        left: group.x * ratio,
                        top: group.y * ratio,
                        width: group.width * ratio,
                        height: group.height * ratio,
                      }}
                    >
                      {transformHandles(targets)}
                    </div>
                  )}
                </div>
              </div>
            ) : (
              !busy && <p className='p-3'>{t('lettering.noPreview')}</p>
            )}
          </div>
        </section>
        <aside className='flex min-h-0 min-w-0 flex-col border-s'>
          <div className='flex shrink-0 flex-wrap items-center gap-1 border-b p-2'>
            <span className='mr-auto text-xs font-medium'>{t('lettering.regions')}</span>
            <Button
              variant='outline'
              size='xs'
              disabled={!editable || !visible.some((region) => !region.enabled)}
              onClick={() =>
                replace(
                  draft.current.map((region) =>
                    visible.includes(region) ? { ...region, enabled: true } : region,
                  ),
                )
              }
            >
              {t('lettering.selectAll')}
            </Button>
            <Button
              variant='outline'
              size='xs'
              disabled={!editable || !visible.some((region) => region.enabled)}
              onClick={() =>
                replace(
                  draft.current.map((region) =>
                    visible.includes(region) ? { ...region, enabled: false } : region,
                  ),
                )
              }
            >
              {t('lettering.selectNone')}
            </Button>
            <Button
              variant='outline'
              size='xs'
              disabled={!editable || !!ghost}
              onClick={addManualRegion}
            >
              {t('lettering.addRegion')}
            </Button>
          </div>
          <div className='min-h-16 flex-1 overflow-auto p-1'>
            {visible.map((region, index) => (
              <div
                key={region.id}
                className={cn(
                  'flex min-w-0 items-center gap-2 rounded px-2',
                  selection.includes(region.id) &&
                    'bg-violet-500/15 ring-1 ring-violet-500 ring-inset',
                )}
              >
                <Checkbox
                  checked={region.enabled}
                  disabled={!editable}
                  aria-label={regionName(region) || String(index + 1)}
                  onCheckedChange={(checked) => {
                    patch(region.id, { enabled: checked === true })
                  }}
                />
                <Button
                  variant='ghost'
                  size='sm'
                  className='min-w-0 flex-1 justify-start'
                  ref={(element) => {
                    rows.current[region.id] = element
                  }}
                  aria-pressed={selection.includes(region.id)}
                  disabled={!!ghost}
                  onClick={(event) =>
                    selectFromList(region.id, event.shiftKey || event.metaKey || event.ctrlKey)
                  }
                >
                  <span className='truncate'>
                    {index + 1}. {regionName(region)}
                  </span>
                </Button>
                <Button
                  size='icon-xs'
                  variant='ghost'
                  type='button'
                  aria-label={t('lettering.groupTarget', {
                    name: regionName(region) || String(index + 1),
                  })}
                  title={t('lettering.groupTarget', {
                    name: regionName(region) || String(index + 1),
                  })}
                  aria-pressed={selection.includes(region.id)}
                  disabled={!!ghost}
                  onClick={() => selectFromList(region.id, true)}
                >
                  <Crosshair />
                </Button>
              </div>
            ))}
          </div>
          {group && (
            <div className='shrink-0 space-y-1 border-t p-2'>
              <div className='text-xs font-medium'>
                {t('lettering.groupSize', { count: targets.length })}
              </div>
              <div className='flex flex-wrap gap-1'>
                <Button
                  variant='outline'
                  size='xs'
                  disabled={!editable || !!ghost}
                  aria-label={t('lettering.groupSmaller')}
                  onClick={() => updateTransform(scaleGroup(targets, group, 0.95))}
                >
                  −
                </Button>
                <Button
                  variant='outline'
                  size='xs'
                  disabled={!editable || !!ghost}
                  aria-label={t('lettering.groupLarger')}
                  onClick={() => updateTransform(scaleGroup(targets, group, 1.05))}
                >
                  +
                </Button>
                <Button
                  variant='outline'
                  size='xs'
                  disabled={
                    !editable ||
                    !!ghost ||
                    targets.some(({ id }) => id === 'unassigned') ||
                    exceedMergeLimit
                  }
                  title={t('lettering.mergeHint')}
                  onClick={mergeRegions}
                >
                  {t('lettering.mergeRegions')}
                </Button>
              </div>
              {exceedMergeLimit && <div className='text-xs'>{t('lettering.mergeLimit')}</div>}
            </div>
          )}
          {focused && !multiple && (
            <div className='max-h-[57%] shrink-0 space-y-2 overflow-auto border-t p-2'>
              <div className='flex flex-wrap items-center justify-between gap-1'>
                <div
                  className='min-w-0 flex-1 truncate text-xs font-medium'
                  title={regionName(focused)}
                >
                  {regionName(focused)}
                </div>
                <Button
                  variant='outline'
                  size='xs'
                  disabled={!editable}
                  onClick={() => patch(focused.id, defaults)}
                >
                  {t('lettering.reset')}
                </Button>
                {manual && (
                  <Button
                    variant='destructive'
                    size='xs'
                    disabled={!editable || !!ghost}
                    onClick={() => deleteManualRegion(focused.id)}
                  >
                    {t('lettering.deleteRegion')}
                  </Button>
                )}
              </div>
              {focused.id !== 'unassigned' && (
                <div className='flex flex-wrap items-end gap-1 border-b pb-2'>
                  <label className='w-20 text-xs'>
                    {t('lettering.splitAt')}
                    <NumberField
                      step={1}
                      min={1}
                      max={99}
                      value={splitAt}
                      disabled={!editable || !!ghost}
                      onValueCommitted={(value) => {
                        if (value !== null) setSplitAt(Math.round(value))
                      }}
                    >
                      <NumberFieldGroup>
                        <NumberFieldInput />
                      </NumberFieldGroup>
                    </NumberField>
                  </label>
                  <Button
                    size='xs'
                    variant='outline'
                    disabled={!editable || !!ghost || focused.width < 2}
                    onClick={() => splitRegion('x')}
                  >
                    {t('lettering.splitColumns')}
                  </Button>
                  <Button
                    size='xs'
                    variant='outline'
                    disabled={!editable || !!ghost || focused.height < 2}
                    onClick={() => splitRegion('y')}
                  >
                    {t('lettering.splitRows')}
                  </Button>
                </div>
              )}
              {view && manual && (
                <div className='space-y-1 border-b pb-2'>
                  <div className='text-xs font-medium'>{t('lettering.sampleBounds')}</div>
                  <div className='grid grid-cols-4 gap-1'>
                    {(['x', 'y', 'width', 'height'] as const).map((key) => {
                      const origin = key === 'x' || key === 'y'
                      const min = origin ? 0 : 1
                      const max = {
                        x: view.width - focused.width,
                        y: view.height - focused.height,
                        width: view.width - focused.x,
                        height: view.height - focused.y,
                      }[key]
                      return (
                        <label key={key} className='block min-w-0 text-xs'>
                          {t(`lettering.${key}` as const)}
                          <NumberField
                            key={focused.id}
                            disabled={!editable || !!ghost}
                            min={min}
                            max={max}
                            step={1}
                            value={focused[key]}
                            onValueCommitted={(value) => {
                              if (value === null) return
                              const next = {
                                ...samplingRect(focused),
                                [key]: Math.min(max, Math.max(min, Math.round(value))),
                              }
                              const anchors = reframeAnchors(focused, next)
                              patch(focused.id, {
                                ...next,
                                donor: null,
                                ...(anchors ? { anchors } : {}),
                              })
                            }}
                          >
                            <NumberFieldGroup>
                              <NumberFieldInput />
                            </NumberFieldGroup>
                          </NumberField>
                        </label>
                      )
                    })}
                  </div>
                </div>
              )}
              <div className='grid grid-cols-3 gap-1'>
                {(['dx', 'dy', 'scale'] as const).map((key) => (
                  <label key={key} className='block text-xs'>
                    {t(`lettering.${key}` as const)}
                    <NumberField
                      key={focused.id}
                      disabled={!editable}
                      step={key === 'scale' ? 5 : 1}
                      min={key === 'scale' ? 25 : -8192}
                      max={key === 'scale' ? 300 : 8192}
                      value={key === 'scale' ? round(focused.scale * 100) : focused[key]}
                      onValueCommitted={(value) => {
                        if (value !== null)
                          patch(focused.id, {
                            [key]: key === 'scale' ? clampScale(value / 100) : clampOffset(value),
                          })
                      }}
                    >
                      <NumberFieldGroup>
                        <NumberFieldInput />
                      </NumberFieldGroup>
                    </NumberField>
                  </label>
                ))}
              </div>
              <div className='grid grid-cols-2 gap-2'>
                {(['fill', 'outline'] as const).map((key) => (
                  <div key={key} className='flex flex-wrap items-center gap-1'>
                    <label className='flex items-center gap-1 text-xs'>
                      <Checkbox
                        checked={focused[key] !== null}
                        disabled={!editable}
                        onCheckedChange={(checked) =>
                          patch(focused.id, {
                            [key]: checked ? (key === 'fill' ? '#000000' : '#ffffff') : null,
                            ...(key === 'outline'
                              ? { outlineWidth: checked ? focused.outlineWidth || 2 : 0 }
                              : {}),
                          })
                        }
                      />
                      {t(`lettering.${key}` as const)}
                    </label>
                    <Input
                      type='color'
                      aria-label={t(`lettering.${key}` as const)}
                      className='h-7 w-9 p-1'
                      disabled={!editable || !focused[key]}
                      value={focused[key] ?? (key === 'fill' ? '#000000' : '#ffffff')}
                      onChange={(event) => patch(focused.id, { [key]: event.currentTarget.value })}
                    />
                  </div>
                ))}
              </div>
              <label className='flex items-center gap-2 text-xs'>
                <span>{t('lettering.outlineWidth')}</span>
                <NumberField
                  key={focused.id}
                  className='w-20'
                  step={1}
                  min={0}
                  max={16}
                  value={focused.outlineWidth}
                  disabled={!editable || focused.outline === null}
                  onValueCommitted={(value) => {
                    if (value !== null)
                      patch(focused.id, {
                        outlineWidth: Math.max(0, Math.min(16, Math.round(value))),
                      })
                  }}
                >
                  <NumberFieldGroup>
                    <NumberFieldInput />
                  </NumberFieldGroup>
                </NumberField>
              </label>
              <label className='flex flex-wrap items-center gap-2 text-xs'>
                {t('lettering.whiteCore')}
                <NativeSelect
                  disabled={!editable}
                  value={focused.whiteCore}
                  onChange={(event) =>
                    patch(focused.id, {
                      whiteCore: event.currentTarget.value as LetteringRegion['whiteCore'],
                    })
                  }
                >
                  {(['preserve', 'transparent', 'whiteFill'] as const).map((mode) => (
                    <NativeSelectOption key={mode} value={mode}>
                      {t(`lettering.${mode}` as const)}
                    </NativeSelectOption>
                  ))}
                </NativeSelect>
              </label>
              <label className='flex flex-wrap items-center gap-2 text-xs'>
                {t('lettering.polarity')}
                <NativeSelect
                  disabled={!editable}
                  value={focused.polarity}
                  onChange={(event) =>
                    patch(focused.id, {
                      polarity: event.currentTarget.value as LetteringRegion['polarity'],
                    })
                  }
                >
                  {(['auto', 'darkOnLight', 'lightOnDark'] as const).map((mode) => (
                    <NativeSelectOption key={mode} value={mode}>
                      {t(`lettering.${mode}` as const)}
                    </NativeSelectOption>
                  ))}
                </NativeSelect>
              </label>
            </div>
          )}
        </aside>
      </div>
    </>
  )
}
