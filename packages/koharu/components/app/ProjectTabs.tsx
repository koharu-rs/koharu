'use client'

import { Plus, X } from 'lucide-react'
import { useHotkeys } from 'react-hotkeys-hook'
import { useTranslation } from 'react-i18next'

import { send, useTabs } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { commands, type ProjectId } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { Tabs, TabsList, TabsTrigger } from '@koharu/ui/components/tabs'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

/** The open projects as tabs, as Photoshop's and Clip Studio Paint's document tabs: a click brings
 * a project forward, Ctrl+Tab and Ctrl+Shift+Tab move to the next and the one before, and the
 * button after the last shows the start view, to open another. No tab is the shown one while the
 * start view has the editor's place. */
export function ProjectTabs() {
  const { t } = useTranslation()
  const tabs = useTabs().data
  const startOpen = useKoharuStore((state) => state.startOpen)
  const setStartOpen = useKoharuStore((state) => state.setStartOpen)
  const open = tabs?.open ?? []
  const front = tabs?.front ?? null

  const bring = (project: ProjectId) => {
    setStartOpen(false)
    if (project !== front) send(commands.bringForward, project)
  }
  // Ctrl on macOS too, as in Photoshop there. It types nothing, so it works from a field too.
  useHotkeys(
    ['ctrl+tab', 'ctrl+shift+tab'],
    (event) => {
      const at = open.findIndex((tab) => tab.id === front)
      const next = open[(at + (event.shiftKey ? -1 : 1) + open.length) % open.length]
      if (next) bring(next.id)
    },
    { enabled: open.length > 1, preventDefault: true, enableOnFormTags: true },
  )

  if (open.length === 0) return null
  return (
    <Tabs
      value={startOpen ? null : front}
      onValueChange={(project) => bring(project as ProjectId)}
      className='shrink-0 items-center gap-0 bg-[var(--surface-titlebar)] px-1 pb-1 data-horizontal:flex-row'
    >
      <TabsList
        aria-label={t('tabs.label')}
        className='min-w-0 shrink justify-start gap-0.5 bg-transparent p-0'
      >
        {open.map((tab) => (
          <div
            key={tab.id}
            className='group/tab relative flex h-full max-w-56 min-w-0 items-center'
          >
            <TabsTrigger
              value={tab.id}
              title={tab.name}
              className='h-7 min-w-0 justify-start pr-7 pl-2.5 text-[11px]'
            >
              <span className='truncate'>{tab.name}</span>
            </TabsTrigger>
            <Button
              type='button'
              variant='ghost'
              size='icon-sm'
              aria-label={t('tabs.close', { name: tab.name })}
              className='absolute right-1 size-5 text-muted-foreground opacity-0 group-hover/tab:opacity-100 group-has-[[data-active]]/tab:opacity-100 hover:text-foreground focus-visible:opacity-100'
              onClick={() => send(commands.close, tab.id)}
            >
              <X className='size-3' />
            </Button>
          </div>
        ))}
      </TabsList>
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              type='button'
              variant='ghost'
              size='icon-sm'
              aria-label={t('tabs.open')}
              aria-pressed={startOpen}
              className='ml-1 size-6 shrink-0 text-muted-foreground hover:text-foreground aria-pressed:bg-[var(--surface-panel)] aria-pressed:text-foreground'
              onClick={() => setStartOpen(!startOpen)}
            />
          }
        >
          <Plus className='size-3.5' />
        </TooltipTrigger>
        <TooltipContent side='bottom'>{t('tabs.open')}</TooltipContent>
      </Tooltip>
    </Tabs>
  )
}
