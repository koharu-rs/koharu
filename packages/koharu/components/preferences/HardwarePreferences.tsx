'use client'

import { openUrl } from '@tauri-apps/plugin-opener'
import {
  CircleAlert,
  ExternalLink,
  Gpu as GpuIcon,
  LoaderCircle,
  TriangleAlert,
  type LucideIcon,
} from 'lucide-react'
import { useTranslation } from 'react-i18next'

import { BackendBadge } from '@/components/controls/BackendBadge'
import { PreferencePage, PreferenceSection } from '@/components/preferences/PreferenceFields'
import { describeMemory, describeProblem, hasUsableGpu, listedGpus } from '@/lib/hardware'
import { useHardware } from '@/lib/queries'
import type { Gpu, Status } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { cn } from '@koharu/ui/lib/utils'

/** Each status's icon and its tile's tint. */
const tiles: Record<Status['kind'], [LucideIcon, string]> = {
  running: [GpuIcon, 'bg-muted text-foreground'],
  usable: [GpuIcon, 'bg-muted text-muted-foreground'],
  failed: [CircleAlert, 'bg-destructive/10 text-destructive'],
  unusable: [TriangleAlert, 'bg-yellow-500/15 text-yellow-600 dark:text-yellow-400'],
}

/** The GPU every model runs on, with its memory free as the page opens, and the GPUs the runtime
 * can't use, each with why. There's nothing to choose: the runtime takes the best GPU. */
export function HardwarePreferences() {
  const { t } = useTranslation()
  const gpus = useHardware().data

  return (
    <PreferencePage
      title={t('settings.hardware.title')}
      description={t('settings.hardware.description')}
    >
      <PreferenceSection title={t('settings.hardware.gpus')}>
        {gpus === undefined ? (
          <Row
            icon={<LoaderCircle className='animate-spin' />}
            tint='bg-muted text-muted-foreground'
          >
            <p className='text-[11px] text-muted-foreground'>{t('settings.hardware.preparing')}</p>
          </Row>
        ) : (
          <>
            {!hasUsableGpu(gpus) && (
              <Row icon={<CircleAlert />} tint='bg-destructive/10 text-destructive'>
                <p className='text-[11px] text-muted-foreground'>{t('settings.hardware.none')}</p>
              </Row>
            )}
            {listedGpus(gpus).map((gpu, index) => (
              <GpuRow key={index} gpu={gpu} />
            ))}
          </>
        )}
      </PreferenceSection>
    </PreferencePage>
  )
}

/** A GPU, its API, and what the runtime makes of it: the memory free where models run on it, why
 * they can't otherwise, and where to get a newer driver when an old one is why. */
function GpuRow({ gpu }: { gpu: Gpu }) {
  const { t } = useTranslation()
  const { status } = gpu
  const [Icon, tint] = tiles[status.kind]

  return (
    <Row icon={<Icon />} tint={tint}>
      <div className='flex min-w-0 items-center gap-4'>
        <div className='min-w-0 flex-1'>
          <div className='flex flex-wrap items-center gap-x-2 gap-y-1'>
            <p className='text-[12px] font-medium break-words'>{gpu.device.description}</p>
            <BackendBadge backend={gpu.device.backend} />
          </div>
          {status.kind === 'running' ? (
            <p className='mt-1 text-[11px] text-muted-foreground'>
              {t('settings.hardware.running')}
            </p>
          ) : (
            status.kind !== 'usable' && (
              <p
                className={cn(
                  'mt-1 text-[11px] leading-4 break-words',
                  status.kind === 'failed'
                    ? 'text-destructive select-text'
                    : 'text-muted-foreground',
                )}
              >
                {describeProblem(status, t)}
              </p>
            )
          )}
        </div>
        {status.kind === 'running' && (
          <div className='grid w-40 shrink-0 gap-1.5'>
            <p className='text-right text-[11px] tabular-nums'>
              {describeMemory(status.memory, t)}
            </p>
            <div aria-hidden className='h-1 overflow-hidden rounded-full bg-muted'>
              <div
                className='h-full rounded-full bg-foreground/60'
                style={{ width: `${(1 - status.memory.free / status.memory.total) * 100}%` }}
              />
            </div>
          </div>
        )}
        {status.kind === 'unusable' && status.reason.kind === 'driver' && (
          <Button
            size='sm'
            variant='outline'
            className='h-8 shrink-0 gap-1.5 text-[11px]'
            onClick={() => void openUrl('https://www.nvidia.com/drivers').catch(() => undefined)}
          >
            <ExternalLink className='size-3.5' />
            {t('settings.hardware.getDrivers')}
          </Button>
        )}
      </div>
    </Row>
  )
}

/** A row of the section: a tinted tile holding `icon`, then what it's about. */
function Row({
  icon,
  tint,
  children,
}: {
  icon: React.ReactNode
  tint: string
  children: React.ReactNode
}) {
  return (
    <div className='flex items-center gap-3.5 py-3.5'>
      <div
        className={cn('grid size-9 shrink-0 place-items-center rounded-lg [&>svg]:size-4.5', tint)}
      >
        {icon}
      </div>
      <div className='min-w-0 flex-1'>{children}</div>
    </div>
  )
}
