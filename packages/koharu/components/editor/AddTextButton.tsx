'use client'

import { useMutation } from '@tanstack/react-query'
import { TextCursorInput } from 'lucide-react'
import { useTranslation } from 'react-i18next'

import { pipelineStages, useKoharuStore } from '@/lib/store'
import { commands, type Stage } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

/** The stages a block can run after detection. */
const AFTER_DETECTION: readonly Stage[] = pipelineStages.filter((stage) => stage !== 'detect')

/** Makes the marked area a text block, for text detection missed, measures it as detection
 * measures the text it finds, its size, colours, outline, and font, and runs the stages after
 * detection selected in the processing selector on that block alone, or all of them when none is
 * selected. */
export function AddTextButton() {
  const { t } = useTranslation()
  const add = useMutation({
    mutationFn: async () => {
      const block = await commands.addTextFromArea()
      if (block === null) return
      const ticked = useKoharuStore.getState().processingStages
      const after = ticked.length
        ? AFTER_DETECTION.filter((stage) => ticked.includes(stage))
        : AFTER_DETECTION
      await commands.runPipeline({ blocks: [block] }, ['detect', ...after])
    },
  })
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            type='button'
            size='sm'
            className='h-7 text-[11px]'
            disabled={add.isPending}
            onClick={() => add.mutate()}
          />
        }
      >
        <TextCursorInput />
        {t('area.addText')}
      </TooltipTrigger>
      <TooltipContent side='bottom'>{t('area.addTextHint')}</TooltipContent>
    </Tooltip>
  )
}
