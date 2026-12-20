'use client'

import { create } from 'zustand'
import { persist } from 'zustand/middleware'

import type { Keys } from '@/lib/shortcuts'
import type {
  Bounds,
  Grid,
  LayerId,
  Loading,
  PageId,
  PipelineEvent,
  RunId,
  Size,
  Stage,
  Stamp,
  Tool,
  Transfer,
  Typed,
  Wand,
} from '@koharu/ipc/protocol'

export type CanvasTool = Tool
export const MIN_BRUSH_DIAMETER = 1
export function maxBrushDiameter(size: Size): number {
  // Assume that for all sizes below 2048 width, 128 is sufficient.
  // For anything above, scale by percentage greater than 2048 width.
  return Math.round(Math.max(size.width / 2048, 1.0) * 128)
}

/** The color around the page, as Photoshop's canvas color: the theme's, a gray, or a custom one. */
export type CanvasColor = 'default' | 'black' | 'darkGray' | 'mediumGray' | 'lightGray' | 'custom'

export interface CanvasBrush {
  diameter: number
  color: string
}

/** Where the page shows: a page point `p` sits at `p * zoom + (x, y)` in CSS pixels from the
 * canvas element's corner, turned `turn` degrees clockwise about `(about_x, about_y)`, as the
 * native canvas publishes it. */
export interface Camera {
  zoom: number
  x: number
  y: number
  turn: number
  about_x: number
  about_y: number
}

/** The right pane's tabs. */
export type Panel = 'layers' | 'story' | 'agent'
export type PipelineScope = 'selected-pages' | 'project'
export const pipelineStages: readonly Stage[] = ['detect', 'recognize', 'inpaint', 'translate']

/** A pipeline run as the activity center shows it, from the pipeline's events. */
export interface Job {
  id: RunId
  state: 'running' | 'done' | 'failed' | 'stopped'
  /** The page stages done, of `total`. */
  completed: number
  total: number
  /** The stage started last, and its page. */
  stage: Stage | null
  page: PageId | null
  error: string | null
  /** The pages a stage failed on. */
  failed: PageId[]
}

interface KoharuStore {
  initialized: boolean
  jobs: Record<string, Job>
  downloads: Record<string, Transfer>
  /** None while the canvas element is new, until the native canvas places the page in it. */
  camera: Camera | null
  /** Where the canvas's selection lies on the page as it's laid out, a point text's lines
   * included. */
  selectionBounds: Bounds | null
  /** The scale the canvas fits the selection's text at, 1 at its set size; none while the
   * selection shares none. */
  fitScale: number | null
  /** Where the area the canvas's marquee, lasso, and magic wand marked lies on the page. */
  area: Bounds | null
  /** The text the canvas is typing into, and its selected characters' style. */
  typing: Typed | null
  /** The colour the canvas's picker picked last, numbered so a repeat counts. */
  picked: { color: string; serial: number } | null
  selectedLayers: LayerId[]
  /** The selection the canvas has, so one it published isn't sent back to it. */
  canvasSelection: LayerId[]
  selectedPages: PageId[]
  tool: CanvasTool
  brush: CanvasBrush
  wand: Wand
  stamp: Stamp
  /** The right pane's tab, which the canvas numbers the texts for while it's Story. */
  panel: Panel
  /** The text whose Story entry the pointer is over, outlined on the canvas. */
  storyHover: LayerId | null
  processingScope: PipelineScope
  processingStages: Stage[]
  settingsOpen: boolean
  /** The tab Settings opens on. */
  settingsTab: string
  /** Whether the canvas shows the page's scan alone. */
  original: boolean
  /** Whether the canvas shows its rulers, as Photoshop's View → Rulers. */
  rulers: boolean
  /** The grid over the page, and whether a drag snaps to it. */
  grid: Grid
  canvasColor: CanvasColor
  /** The custom color, kept while another is picked, as Photoshop keeps its last one. */
  customCanvasColor: string
  /** The keys the user gave commands and tools, as Settings → Keyboard sets them. */
  shortcuts: Keys
  /** Where the bars beside a selection are pinned, in CSS pixels from the canvas element's corner;
   * none while they follow it. */
  barPlace: { x: number; y: number } | null
  /** Whether the History window shows over the canvas. */
  historyOpen: boolean
  /** Whether the start view shows the gallery, not the projects. */
  galleryOpen: boolean
  projectGrid: boolean
  /** Whether the start view fills the window or keeps to a column of fixed width. */
  startWidth: 'full' | 'fixed'
  /** The fixed column's width in CSS pixels. */
  fixedWidth: number
  /** Cover size in percent, shared by the project grid and gallery. */
  coverZoom: number
  /** Whether the main window reads the open project, not edits it. */
  reading: boolean
  /** How far an extension's chapter loading into the open project went. */
  loading: Loading | null
  selectPages: (pages: PageId[]) => void
  showPanel: (panel: Panel) => void
  setStoryHover: (layer: LayerId | null) => void
  setProcessingScope: (scope: PipelineScope) => void
  setProcessingStages: (stages: Stage[]) => void
  setSettingsOpen: (open: boolean, tab?: string) => void
  setOriginal: (original: boolean) => void
  setRulers: (rulers: boolean) => void
  setGrid: (grid: Partial<Grid>) => void
  setCanvasColor: (color: CanvasColor) => void
  setCustomCanvasColor: (color: string) => void
  setShortcuts: (shortcuts: Keys) => void
  setBarPlace: (place: { x: number; y: number } | null) => void
  setHistoryOpen: (open: boolean) => void
  setGalleryOpen: (open: boolean) => void
  setProjectGrid: (grid: boolean) => void
  setStartWidth: (width: 'full' | 'fixed') => void
  setFixedWidth: (width: number) => void
  setCoverZoom: (zoom: number) => void
  setReading: (reading: boolean) => void
  selectLayers: (layers: LayerId[]) => void
  setTool: (tool: CanvasTool) => void
  setBrush: (brush: CanvasBrush) => void
  setWand: (wand: Partial<Wand>) => void
  setStamp: (stamp: Partial<Stamp>) => void
  dismissJob: (id: string) => void
  dismissDownload: (id: number) => void
}

export const useKoharuStore = create<KoharuStore>()(
  persist(
    (set) => ({
      initialized: false,
      jobs: {},
      downloads: {},
      camera: null,
      selectionBounds: null,
      fitScale: null,
      area: null,
      typing: null,
      picked: null,
      selectedLayers: [],
      canvasSelection: [],
      selectedPages: [],
      tool: 'select',
      brush: { diameter: 48, color: '#FFFFFF' },
      // Photoshop's defaults, as the canvas's.
      wand: { tolerance: 32, contiguous: true, antialias: true },
      stamp: { aligned: true },
      panel: 'layers',
      storyHover: null,
      processingScope: 'project',
      processingStages: [...pipelineStages],
      settingsOpen: false,
      settingsTab: 'appearance',
      original: false,
      rulers: false,
      grid: { shown: false, snap: true, every: 100, subdivisions: 4 },
      canvasColor: 'default',
      customCanvasColor: '#808080',
      shortcuts: {},
      barPlace: null,
      historyOpen: false,
      galleryOpen: false,
      projectGrid: true,
      startWidth: 'full',
      fixedWidth: 960,
      coverZoom: 100,
      reading: false,
      loading: null,
      selectPages: (selectedPages) => set({ selectedPages: [...new Set(selectedPages)] }),
      showPanel: (panel) => set({ panel, storyHover: null }),
      setStoryHover: (storyHover) => set({ storyHover }),
      setProcessingScope: (processingScope) => set({ processingScope }),
      setProcessingStages: (processingStages) => set({ processingStages }),
      setSettingsOpen: (settingsOpen, settingsTab = 'appearance') =>
        set({ settingsOpen, settingsTab }),
      setOriginal: (original) => set({ original }),
      setRulers: (rulers) => set({ rulers }),
      setGrid: (grid) => set((state) => ({ grid: { ...state.grid, ...grid } })),
      setCanvasColor: (canvasColor) => set({ canvasColor }),
      setCustomCanvasColor: (customCanvasColor) => set({ customCanvasColor }),
      setShortcuts: (shortcuts) => set({ shortcuts }),
      setBarPlace: (barPlace) => set({ barPlace }),
      setHistoryOpen: (historyOpen) => set({ historyOpen }),
      setGalleryOpen: (galleryOpen) => set({ galleryOpen }),
      setProjectGrid: (projectGrid) => set({ projectGrid }),
      setStartWidth: (startWidth) => set({ startWidth }),
      setFixedWidth: (fixedWidth) => set({ fixedWidth: Math.min(1920, Math.max(640, fixedWidth)) }),
      setCoverZoom: (coverZoom) => set({ coverZoom: Math.min(200, Math.max(50, coverZoom)) }),
      setReading: (reading) => set({ reading }),
      selectLayers: (selectedLayers) => set({ selectedLayers: [...new Set(selectedLayers)] }),
      setTool: (tool) => set({ tool }),
      setBrush: (brush) => set({ brush }),
      setWand: (wand) => set((state) => ({ wand: { ...state.wand, ...wand } })),
      setStamp: (stamp) => set((state) => ({ stamp: { ...state.stamp, ...stamp } })),
      dismissJob: (id) =>
        set((state) => {
          const jobs = { ...state.jobs }
          delete jobs[id]
          return { jobs }
        }),
      dismissDownload: (id) =>
        set((state) => {
          const downloads = { ...state.downloads }
          delete downloads[String(id)]
          return { downloads }
        }),
    }),
    {
      name: 'koharu.workspace',
      // The choices a user makes once and expects again next time, as Photoshop keeps its tool,
      // brush, tool options, rulers, grid, canvas color, keys, and where a bar is pinned; what's
      // selected, running, or open starts afresh.
      partialize: ({
        tool,
        brush,
        wand,
        stamp,
        rulers,
        grid,
        canvasColor,
        customCanvasColor,
        shortcuts,
        barPlace,
        processingScope,
        processingStages,
        galleryOpen,
        projectGrid,
        startWidth,
        fixedWidth,
        coverZoom,
      }) => ({
        tool,
        brush,
        wand,
        stamp,
        rulers,
        grid,
        canvasColor,
        customCanvasColor,
        shortcuts,
        barPlace,
        processingScope,
        processingStages,
        galleryOpen,
        projectGrid,
        startWidth,
        fixedWidth,
        coverZoom,
      }),
    },
  ),
)

/** Every run's events so far, as the editor loads. */
export function receiveRuns(events: PipelineEvent[]): void {
  const jobs: Record<string, Job> = {}
  for (const event of events) jobs[String(event.run)] = fold(jobs[String(event.run)], event)
  useKoharuStore.setState({ initialized: true, jobs })
}

export function receivePipeline(event: PipelineEvent): void {
  useKoharuStore.setState((state) => ({
    jobs: { ...state.jobs, [String(event.run)]: fold(state.jobs[String(event.run)], event) },
  }))
}

/** `job` with a page a stage failed on, which shows once the run ends. */
function failed(job: Job, { page, reason }: { page: PageId; reason: string }): Job {
  return { ...job, error: reason, failed: [...job.failed, page] }
}

function fold(job: Job | undefined, event: PipelineEvent): Job {
  const current: Job = job ?? {
    id: event.run,
    state: 'running',
    completed: 0,
    total: 0,
    stage: null,
    page: null,
    error: null,
    failed: [],
  }
  switch (event.kind) {
    case 'queued':
      return { ...current, total: event.steps }
    case 'started':
      return { ...current, stage: event.stage, page: event.page }
    case 'finished':
      return { ...current, completed: current.completed + 1 }
    case 'failed':
      return { ...failed(current, event), completed: current.completed + 1 }
    case 'ended': {
      const { outcome } = event
      const ended = outcome.kind === 'failed' ? failed(current, outcome) : current
      return { ...ended, state: ended.failed.length > 0 ? 'failed' : outcome.kind }
    }
  }
}

export function receiveDownload(download: Transfer): void {
  useKoharuStore.setState((state) => {
    const downloads = { ...state.downloads }
    if (download.state === 'Finished') delete downloads[String(download.id)]
    else downloads[String(download.id)] = download
    return { downloads }
  })
}

/** A selection the canvas made. */
export function receiveCanvasSelection(layers: LayerId[]): void {
  useKoharuStore.setState({ selectedLayers: [...new Set(layers)], canvasSelection: layers })
}

export function receivePickedColor(color: string): void {
  useKoharuStore.setState((state) => ({
    picked: { color, serial: (state.picked?.serial ?? 0) + 1 },
  }))
}
