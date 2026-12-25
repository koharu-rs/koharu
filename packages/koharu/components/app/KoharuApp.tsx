'use client'

import { useEffect } from 'react'

import { TitleBar } from '@/components/app/TitleBar'
import { Editor } from '@/components/editor/Editor'
import { SettingsPage } from '@/components/preferences/SettingsPage'
import { StartView } from '@/components/start/StartView'
import { send, useProject } from '@/lib/queries'
import { useShortcut } from '@/lib/shortcuts'
import { uiZoomRange, useKoharuStore } from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'
import { cn } from '@koharu/ui/lib/utils'

/** The interface zooms from every view, but not from a text field or a control that took the key. A
 * slider keeps the focus after a drag, as Settings' zoom does, and types nothing. */
const zooming = {
  preventDefault: true,
  enableOnFormTags: ['input', 'menuitem'],
  ignoreEventWhen: ({ defaultPrevented, target }: KeyboardEvent) =>
    defaultPrevented || (target instanceof HTMLInputElement && target.type !== 'range'),
} as const

export function KoharuApp() {
  const project = useProject().data
  const selectedPages = useKoharuStore((state) => state.selectedPages)
  const selectPages = useKoharuStore((state) => state.selectPages)
  const selectLayers = useKoharuStore((state) => state.selectLayers)
  const settingsOpen = useKoharuStore((state) => state.settingsOpen)
  const uiZoom = useKoharuStore((state) => state.uiZoom)
  const setUiZoom = useKoharuStore((state) => state.setUiZoom)
  const activePage = project?.page
  const editorOpen = project && !settingsOpen

  useEffect(() => {
    if (selectedPages.length > 0) return
    selectPages(activePage ? [activePage] : [])
    selectLayers([])
  }, [activePage, selectLayers, selectPages, selectedPages.length])

  useEffect(() => send(commands.setUiZoom, uiZoom / 100), [uiZoom])
  useShortcut('uiZoomIn', () => setUiZoom(uiZoom + uiZoomRange.step), zooming)
  useShortcut('uiZoomOut', () => setUiZoom(uiZoom - uiZoomRange.step), zooming)

  return (
    <div
      className={cn(
        'relative flex h-screen w-screen flex-col overflow-hidden text-foreground',
        editorOpen ? 'bg-transparent' : 'bg-[var(--surface-titlebar)]',
      )}
    >
      <TitleBar />
      {settingsOpen ? <SettingsPage /> : project ? <Editor /> : <StartView />}
    </div>
  )
}
