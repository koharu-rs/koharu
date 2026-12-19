'use client'

import { useEffect, useRef, type RefObject } from 'react'
import { useHotkeys } from 'react-hotkeys-hook'
import { useTranslation } from 'react-i18next'

import { useColorSampling } from '@/components/controls/ColorSampling'
import { CanvasCommandBar } from '@/components/editor/CanvasCommandBar'
import { FillBar } from '@/components/editor/FillBar'
import { HistoryWindow } from '@/components/editor/HistoryWindow'
import { StatusBar } from '@/components/editor/StatusBar'
import { ToolBar } from '@/components/editor/ToolBar'
import { TypeBar } from '@/components/editor/TypeBar'
import { toRgba } from '@/lib/color'
import { allLayers } from '@/lib/document'
import { send, usePage, usePaste, useProject } from '@/lib/queries'
import { deleteSelection } from '@/lib/scene'
import { pressesSpace, toolKeys, useShortcut } from '@/lib/shortcuts'
import { useKoharuStore, type CanvasTool } from '@/lib/store'
import { commands, type Rgba } from '@koharu/ipc/protocol'

/** A menu bar's button keeps the focus after its menu closes, and react-hotkeys-hook skips its
 * `menuitem` role as it skips a field's. A shortcut on a key the button doesn't use works there,
 * as Photoshop's do once its menu closes; an open menu or popover keeps the keys, and so does a
 * bar's grip while it's dragged, whose Escape cancels only the drag. */
const besideMenus = {
  enableOnFormTags: ['menuitem'],
  ignoreEventWhen: ({ target }: KeyboardEvent) =>
    target instanceof Element &&
    target.closest(
      '[role=menu], [data-slot=popover-content], [aria-expanded=true], [data-dragging=true]',
    ) !== null,
} as const
/** A command's shortcut keeps the key from the webview. */
const command = { ...besideMenus, preventDefault: true } as const
const tools = Object.keys(toolKeys) as CanvasTool[]

/** Photoshop's canvas colors besides the theme's and a custom one; the medium gray is the 50% gray
 * of its full screen mode with menus. */
const grays = {
  black: '#000000',
  darkGray: '#404040',
  mediumGray: '#808080',
  lightGray: '#c0c0c0',
} as const

/** Each arrow key's step in page pixels, y growing downward. */
const nudges: Record<string, [number, number] | undefined> = {
  arrowleft: [-1, 0],
  arrowright: [1, 0],
  arrowup: [0, -1],
  arrowdown: [0, 1],
}

/** Photoshop's zoom presets, which Zoom In and Zoom Out step through: below 100%, a screen pixel
 * to 48, 32, 24, 16, 12, 8, 6, 4, 3, 2, or 1.5 page pixels, and above it, whole multiples to 800%,
 * then 1200% and 1600%. The canvas keeps each within its own range. */
const zoomPresets = [48, 32, 24, 16, 12, 8, 6, 4, 3, 2, 1.5]
  .map((pixels) => 1 / pixels)
  .concat([1, 2, 3, 4, 5, 6, 7, 8, 12, 16])

/** Photoshop's Zoom In, `1`, and Zoom Out, `-1`: about the view's centre, to the next preset past
 * the zoom, which a fit, the slider, or the wheel may have left between two. */
export function zoomStep(direction: 1 | -1) {
  const zoom = useKoharuStore.getState().camera?.zoom
  if (zoom === undefined) return
  // A preset the zoom is at, but for rounding through the device's scale, is passed.
  const next =
    direction > 0
      ? zoomPresets.find((preset) => preset > zoom * (1 + 1e-9))
      : zoomPresets.findLast((preset) => preset < zoom * (1 - 1e-9))
  if (next !== undefined) send(commands.setZoom, next)
}

/** Tells the native canvas where `surface` lies in the window, for as long as it's mounted. */
export function useCanvasViewport(surface: RefObject<HTMLDivElement | null>) {
  useEffect(() => {
    const element = surface.current
    if (!element) return
    const report = () => {
      const { x, y, width, height } = element.getBoundingClientRect()
      send(commands.setViewport, { x, y, width, height })
    }
    report()
    const resize = new ResizeObserver(report)
    resize.observe(element)
    window.addEventListener('resize', report)
    window.visualViewport?.addEventListener('resize', report)
    return () => {
      resize.disconnect()
      window.removeEventListener('resize', report)
      window.visualViewport?.removeEventListener('resize', report)
      // Nothing to draw while the editor is away, as under the preferences.
      send(commands.setViewport, null)
      // The camera was this element's: the next one's comes with its layout.
      useKoharuStore.setState({ camera: null })
    }
  }, [surface])
}

/** The canvas's place in the window. The native canvas draws the page under the web interface
 * wherever this element and its ancestors paint nothing, and takes the pointer there; the
 * interface sets its tool, brush, and colours, and hears its camera and selection. */
export function CanvasWorkspace() {
  const { t } = useTranslation()
  const surface = useRef<HTMLDivElement>(null)
  const page = usePage().data
  // The project says whether it shows a page: the page is read after it, and holds the closed
  // project's none until then.
  const empty = useProject().data?.page === null
  const tool = useKoharuStore((state) => state.tool)
  const brush = useKoharuStore((state) => state.brush)
  const colorSampling = useColorSampling()

  useCanvasViewport(surface)

  useEffect(() => send(commands.setTool, tool), [tool])
  // The canvas numbers the texts and outlines their frames while Story shows.
  const panel = useKoharuStore((state) => state.panel)
  const storyHover = useKoharuStore((state) => state.storyHover)
  useEffect(
    () => send(commands.setStory, { shown: panel === 'story', hovered: storyHover }),
    [panel, storyHover],
  )

  // The reader draws its pages on the same canvas, as they are.
  const original = useKoharuStore((state) => state.original)
  useEffect(() => {
    send(commands.setOriginal, original)
    return () => send(commands.setOriginal, false)
  }, [original])
  const rulers = useKoharuStore((state) => state.rulers)
  useEffect(() => {
    send(commands.setRulers, rulers)
    return () => send(commands.setRulers, false)
  }, [rulers])
  const grid = useKoharuStore((state) => state.grid)
  useEffect(() => {
    send(commands.setGrid, grid)
    return () => send(commands.setGrid, { ...grid, shown: false })
  }, [grid])

  useEffect(
    () =>
      send(commands.setBrush, {
        diameter: brush.diameter,
        color: toRgba(brush.color),
      }),
    [brush],
  )
  const wand = useKoharuStore((state) => state.wand)
  useEffect(() => send(commands.setWand, wand), [wand])
  const stamp = useKoharuStore((state) => state.stamp)
  useEffect(() => send(commands.setStamp, stamp), [stamp])

  // Around the page, the theme's surface or the color Settings → Canvas picks, so a dark or a light
  // page's edges show in either theme.
  const canvasColor = useKoharuStore((state) => state.canvasColor)
  const customCanvasColor = useKoharuStore((state) => state.customCanvasColor)
  useEffect(() => {
    const workspace = () => {
      switch (canvasColor) {
        case 'default':
          return themeColor('--surface-canvas')
        case 'custom':
          return toRgba(customCanvasColor)
        default:
          return toRgba(grays[canvasColor])
      }
    }
    const sendColors = () =>
      send(commands.setColors, {
        workspace: workspace(),
        selection: themeColor('--canvas-selection'),
        ruler: themeColor('--surface-toolbar'),
        ruler_ink: themeColor('--muted-foreground'),
      })
    sendColors()
    const theme = new MutationObserver(sendColors)
    theme.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })
    return () => theme.disconnect()
  }, [canvasColor, customCanvasColor])

  // A selection the interface made reaches the canvas; one the canvas published doesn't go back.
  useEffect(
    () =>
      useKoharuStore.subscribe((state, previous) => {
        if (state.selectedLayers === previous.selectedLayers) return
        if (sameLayers(state.selectedLayers, state.canvasSelection)) return
        useKoharuStore.setState({ canvasSelection: state.selectedLayers })
        send(commands.select, state.selectedLayers)
      }),
    [],
  )

  // Photoshop's shortcuts, which leave a focused field's or control's keys to it.
  const selectedLayers = useKoharuStore((state) => state.selectedLayers)
  const { selectLayers, setOriginal, setRulers, setGrid, setTool } = useKoharuStore.getState()
  const paste = usePaste()
  useShortcut('undo', () => send(commands.undo), command)
  useShortcut('redo', () => send(commands.redo), command)
  useShortcut('paste', () => paste.run(), command)
  useShortcut('selectAll', () => page && selectLayers(allLayers(page.layers)), command)
  useShortcut('deselect', () => send(commands.deselect), command)
  useShortcut('fit', () => send(commands.fit), command)
  useShortcut('actualSize', () => send(commands.setZoom, 1), command)
  useShortcut('zoomIn', () => zoomStep(1), command)
  useShortcut('zoomOut', () => zoomStep(-1), command)
  const originalPress = useRef<{ code: string; started: number; original: boolean } | null>(null)
  useShortcut(
    'original',
    (_, event) => {
      if (event.repeat || originalPress.current !== null) return
      originalPress.current = {
        code: event.code,
        started: performance.now(),
        original: useKoharuStore.getState().original,
      }
      setOriginal(true)
    },
    {
      ...command,
      ignoreEventWhen: (event) =>
        besideMenus.ignoreEventWhen(event) || useKoharuStore.getState().typing !== null,
    },
  )
  useEffect(() => {
    // Release follows the physical key even if focus or the chord's modifiers changed.
    const release = (event: KeyboardEvent) => {
      const press = originalPress.current
      if (press === null || event.code !== press.code) return
      originalPress.current = null
      setOriginal(performance.now() - press.started < 300 ? !press.original : false)
    }
    const cancel = () => {
      const press = originalPress.current
      originalPress.current = null
      if (press !== null) setOriginal(press.original)
    }
    window.addEventListener('keyup', release, true)
    window.addEventListener('blur', cancel)
    return () => {
      window.removeEventListener('keyup', release, true)
      window.removeEventListener('blur', cancel)
      cancel()
    }
  }, [setOriginal])
  useShortcut('rulers', () => setRulers(!rulers), command)
  useShortcut('grid', () => setGrid({ shown: !grid.shown }), command)
  // Photoshop snaps to the grid only while it shows.
  useShortcut('snap', () => setGrid({ snap: !grid.snap }), { ...command, enabled: grid.shown })
  // Backspace deletes too, the key macOS's keyboards call delete.
  const deleteLayers = () => {
    if (selectedLayers.length) send(deleteSelection, selectedLayers, page?.layers ?? [])
  }
  const deleting = { ...besideMenus, preventDefault: () => selectedLayers.length > 0 }
  useShortcut('delete', deleteLayers, deleting)
  useHotkeys('backspace', deleteLayers, deleting)
  // Photoshop's Move tool nudges the selection a pixel, and ten with Shift; the canvas moves what
  // a drag would. A focused control that took the key, such as a slider, keeps it.
  useHotkeys(
    Object.keys(nudges).flatMap((key) => [key, `shift+${key}`]),
    (_, { keys, shift }) => {
      const [dx, dy] = nudges[keys?.[0] ?? ''] ?? [0, 0]
      const distance = shift ? 10 : 1
      send(commands.nudge, dx * distance, dy * distance)
    },
    {
      enabled: tool === 'select' && selectedLayers.length > 0,
      preventDefault: true,
      ignoreEventWhen: (event) => event.defaultPrevented,
    },
  )
  useHotkeys(
    'escape',
    () => {
      colorSampling?.cancel()
      selectLayers([])
    },
    besideMenus,
  )
  useShortcut(tools, setTool, besideMenus)
  // Alt alone would hand the keys to the window's menu, wherever the focus is.
  useHotkeys('alt', () => undefined, {
    keydown: true,
    keyup: true,
    preventDefault: true,
    enableOnFormTags: true,
    enableOnContentEditable: true,
  })

  // Space holds the Hand tool, and letting it go puts back the tool before, as Photoshop's does.
  const held = useRef<CanvasTool | null>(null)
  useHotkeys(
    'space',
    (event) => {
      const { tool } = useKoharuStore.getState()
      if (event.type === 'keydown' && held.current === null && tool !== 'pan') {
        held.current = tool
        setTool('pan')
      } else if (event.type === 'keyup' && held.current !== null) {
        setTool(held.current)
        held.current = null
      }
    },
    {
      keydown: true,
      keyup: true,
      preventDefault: true,
      // Letting go of a hold puts the tool back wherever the focus went meanwhile.
      ignoreEventWhen: (event) => {
        const releases = event.type === 'keyup' && held.current !== null
        return pressesSpace(event) && !releases
      },
    },
  )
  // A window that loses the focus mid-hold never hears Space let go.
  useEffect(() => {
    const release = () => {
      if (held.current !== null) setTool(held.current)
      held.current = null
    }
    window.addEventListener('blur', release)
    return () => window.removeEventListener('blur', release)
  }, [setTool])

  return (
    <main className='relative flex h-full min-h-0 min-w-0 flex-col overflow-hidden rounded-tl-2xl'>
      <CanvasCommandBar />
      <div className='relative flex min-h-0 min-w-0 flex-1'>
        <ToolBar />
        <div
          ref={surface}
          data-testid='canvas-viewport'
          // Clipped, never scrolled: a focused control past its edge would scroll it, and every
          // overlay with it, off the canvas the overlays sit on.
          className='relative min-h-0 min-w-0 flex-1 overflow-clip'
        >
          {page && <TypeBar />}
          {page && <FillBar />}
          {page && <HistoryWindow />}
          {empty && (
            <div className='pointer-events-none absolute inset-0 grid place-items-center'>
              <p className='text-[12px] text-muted-foreground'>{t('canvas.empty')}</p>
            </div>
          )}
        </div>
      </div>
      <StatusBar onZoomChange={(zoom) => send(commands.setZoom, zoom)} />
    </main>
  )
}

function sameLayers(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((layer, index) => layer === b[index])
}

/** A theme colour, whatever CSS notation it's written in, as the canvas's RGBA. */
function themeColor(variable: string): Rgba {
  return toRgba(getComputedStyle(document.documentElement).getPropertyValue(variable))
}
