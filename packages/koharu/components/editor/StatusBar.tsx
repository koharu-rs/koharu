'use client'

import { ClipboardCheck, Info } from 'lucide-react'
import { useTranslation } from 'react-i18next'

import { usePage, usePreflight } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import { Slider } from '@koharu/ui/components/slider'

interface StatusBarProps {
  onZoomChange: (zoom: number) => void
}

export function StatusBar({ onZoomChange }: StatusBarProps) {
  const { t } = useTranslation()
  const report = usePreflight()
  const warnings = report.data?.filter((item) => item.severity === 'warning').length
  const Indicator = warnings === 0 && !report.isError && !report.isFetching ? Info : ClipboardCheck
  const showPanel = useKoharuStore((state) => state.showPanel)
  const page = usePage().data
  // Selects the displayed percentage so translation-only camera changes do not re-render the bar.
  const zoom = useKoharuStore((state) => state.camera && Math.round(state.camera.zoom * 100))

  return (
    <footer className='flex h-7 shrink-0 items-center gap-3 border-t border-border/80 bg-[var(--surface-toolbar)] px-2.5 text-[10px] text-muted-foreground'>
      <div className='flex w-36 shrink-0 items-center gap-2'>
        {zoom !== null && (
          <>
            <Slider
              aria-label={t('status.zoom')}
              min={10}
              max={800}
              step={5}
              value={Math.min(800, Math.max(10, zoom))}
              className='w-24 shrink-0 [&_[data-slot=slider-thumb]]:size-2'
              onValueChange={(value) => onZoomChange(value / 100)}
            />
            <span className='w-9 shrink-0 text-right text-foreground tabular-nums'>{zoom}%</span>
          </>
        )}
      </div>
      <div className='flex-1' />
      {page && (report.isError || report.isFetching || Boolean(report.data?.length)) && (
        <button
          type='button'
          className='flex items-center gap-1 tabular-nums hover:text-primary'
          onClick={() => showPanel('preflight')}
        >
          <Indicator className='size-3' />
          {t('preflight.title')} ·{' '}
          {report.isError
            ? t('preflight.failed')
            : report.isFetching
              ? t('preflight.scanning')
              : warnings || t('preflight.info')}
        </button>
      )}
      {page && (
        <span className='tabular-nums'>
          {page.size.width} × {page.size.height} px
        </span>
      )}
    </footer>
  )
}
