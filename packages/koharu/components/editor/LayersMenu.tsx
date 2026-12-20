'use client'

import type { ReactNode } from 'react'
import { useTranslation } from 'react-i18next'

import type { LayerActions } from '@/lib/document'
import { send, useTranslatesBlocks } from '@/lib/queries'
import { deleteLayers, setLocked, setVisibility } from '@/lib/scene'
import { pipelineStages } from '@/lib/store'
import { commands } from '@koharu/ipc/protocol'
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuTrigger,
} from '@koharu/ui/components/context-menu'

/** The stages that run on text blocks: detection, which finds them, runs on whole pages. */
const blockStages = pipelineStages.filter((stage) => stage !== 'detect')

/** The Layers panel's right-click menu over its rows, `children`, with the items `actions` has layers
 * for: the pipeline's stages, then showing, hiding, and locking, then deleting. */
export function LayersMenu({
  actions,
  children,
}: {
  /** None until a right-click on a row reads them. */
  actions: LayerActions | null
  children: ReactNode
}) {
  return (
    <ContextMenu>
      <ContextMenuTrigger>{children}</ContextMenuTrigger>
      <ContextMenuContent className='w-auto min-w-20'>
        {actions && <Items actions={actions} />}
      </ContextMenuContent>
    </ContextMenu>
  )
}

function Items({ actions }: { actions: LayerActions }) {
  const { t } = useTranslation()
  const translatesBlocks = useTranslatesBlocks()
  const { blocks, show, hide, lock, unlock, remove } = actions
  const changes = [
    ['show', show, () => setVisibility(show, true, null)],
    ['hide', hide, () => setVisibility(hide, false, null)],
    ['lock', lock, () => setLocked(lock, true)],
    ['unlock', unlock, () => setLocked(unlock, false)],
  ] as const

  return (
    <>
      {blocks.length > 0 && (
        <>
          {blockStages.map((stage) => (
            <ContextMenuItem
              key={stage}
              disabled={stage === 'translate' && !translatesBlocks}
              onClick={() => send(commands.runPipeline, { blocks }, [stage])}
            >
              {t(`navigator.run.${stage}`)}
            </ContextMenuItem>
          ))}
          <ContextMenuSeparator />
        </>
      )}
      {changes
        .filter(([, layers]) => layers.length > 0)
        .map(([name, , change]) => (
          <ContextMenuItem key={name} onClick={() => send(change)}>
            {t(`layers.actions.${name}`)}
          </ContextMenuItem>
        ))}
      {remove.length > 0 && (
        <>
          <ContextMenuSeparator />
          <ContextMenuItem variant='destructive' onClick={() => send(deleteLayers, remove)}>
            {t('navigator.delete')}
          </ContextMenuItem>
        </>
      )}
    </>
  )
}
