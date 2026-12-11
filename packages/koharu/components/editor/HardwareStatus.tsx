'use client'

import { Gpu as GpuIcon, LoaderCircle, TriangleAlert } from 'lucide-react'
import { useTranslation } from 'react-i18next'

import { BackendBadge } from '@/components/controls/BackendBadge'
import {
  describeMemory,
  describeProblem,
  hasUsableGpu,
  listedGpus,
  needsAttention,
} from '@/lib/hardware'
import { hardwareKey, refresh, useHardware } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { Button } from '@koharu/ui/components/button'
import { HoverCard, HoverCardContent, HoverCardTrigger } from '@koharu/ui/components/hover-card'

/** The GPU models run on, beside Settings in the page rail: a warning when none runs them or the
 * runtime found one it can't use, the GPUs on hover, and Settings → Hardware on a click. */
export function HardwareStatus() {
  const { t } = useTranslation()
  const gpus = useHardware().data
  const setSettingsOpen = useKoharuStore((state) => state.setSettingsOpen)

  return (
    <HoverCard
      onOpenChange={(open) => {
        // The memory free as the card opens.
        if (open) void refresh(hardwareKey)
      }}
    >
      <HoverCardTrigger
        delay={200}
        render={
          <Button
            type='button'
            variant='ghost'
            size='icon'
            className='size-6 text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground'
            aria-label={t('settings.hardware.gpus')}
            onClick={() => setSettingsOpen(true, 'hardware')}
          />
        }
      >
        {gpus !== undefined && needsAttention(gpus) ? (
          <TriangleAlert className='size-3.5 text-yellow-500' />
        ) : (
          <GpuIcon className='size-3.5' />
        )}
      </HoverCardTrigger>
      <HoverCardContent side='right' align='end' className='grid w-64 gap-2.5 text-[11px]'>
        {gpus === undefined ? (
          <p className='flex items-center gap-2 text-muted-foreground'>
            <LoaderCircle className='size-3.5 animate-spin' />
            {t('settings.hardware.preparing')}
          </p>
        ) : (
          <>
            {!hasUsableGpu(gpus) && (
              <p className='text-muted-foreground'>{t('settings.hardware.none')}</p>
            )}
            {listedGpus(gpus).map((gpu, index) => (
              <div
                key={index}
                className='flex gap-2 border-border/70 not-first:border-t not-first:pt-2.5'
              >
                {gpu.status.kind === 'running' ? (
                  <GpuIcon className='mt-px size-3.5 shrink-0 text-muted-foreground' />
                ) : (
                  <TriangleAlert className='mt-px size-3.5 shrink-0 text-yellow-500' />
                )}
                <div className='grid min-w-0 gap-0.5'>
                  <div className='flex flex-wrap items-center gap-x-1.5 gap-y-0.5'>
                    <p className='font-medium break-words'>{gpu.device.description}</p>
                    <BackendBadge backend={gpu.device.backend} />
                  </div>
                  {gpu.status.kind === 'running' ? (
                    <>
                      <p className='text-muted-foreground'>{t('settings.hardware.running')}</p>
                      <p className='text-muted-foreground tabular-nums'>
                        {describeMemory(gpu.status.memory, t)}
                      </p>
                    </>
                  ) : (
                    gpu.status.kind !== 'usable' && (
                      <p className='break-words text-muted-foreground'>
                        {describeProblem(gpu.status, t)}
                      </p>
                    )
                  )}
                </div>
              </div>
            ))}
          </>
        )}
      </HoverCardContent>
    </HoverCard>
  )
}
