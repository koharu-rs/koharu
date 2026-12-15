'use client'

import { Info, TriangleAlert } from 'lucide-react'
import { useTranslation } from 'react-i18next'

import { useShowPage } from '@/components/editor/StoryPanel'
import { usePreflight, useProject } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import type { Finding } from '@koharu/ipc/protocol'
import { ScrollArea } from '@koharu/ui/components/scroll-area'

export function useReviewFinding() {
  const shown = useProject().data?.page
  const show = useShowPage()
  return ({ page, layer }: Finding) => {
    const { selectLayers, showPanel } = useKoharuStore.getState()
    showPanel('preflight')
    if (shown === page) selectLayers([layer])
    else show.mutate(page, { onSuccess: () => selectLayers([layer]) })
  }
}

/** Export lists the same findings, but only Review now changes the selection. */
export function Findings({
  findings,
  review,
}: {
  findings: Finding[]
  review?: (finding: Finding) => void
}) {
  const { t, i18n } = useTranslation()
  const percent = new Intl.NumberFormat(i18n.language, {
    style: 'percent',
    maximumFractionDigits: 1,
  })
  const pages = useProject().data?.pages ?? []
  const groups = Map.groupBy(findings, (finding) => finding.page)
  const selected = useKoharuStore((state) => state.selectedLayers)
  return pages.map(({ id }, index) => {
    const items = groups.get(id)
    if (!items) return null
    return (
      <section key={id} className='pb-2 text-xs'>
        <h3 className='px-2 py-1 font-semibold text-muted-foreground'>
          {t('navigator.pageNumber', { number: index + 1 })} · {items.length}
        </h3>
        {items.map((item) => {
          const note = item.severity === 'info'
          const Icon = note ? Info : TriangleAlert
          const label = (
            <span className='flex items-start gap-1.5'>
              <Icon
                aria-hidden
                className={
                  note
                    ? 'mt-0.5 size-3 shrink-0 text-muted-foreground'
                    : 'mt-0.5 size-3 shrink-0 text-amber-600 dark:text-amber-400'
                }
              />
              <span className='min-w-0 wrap-anywhere'>
                <span className='sr-only'>
                  {t(note ? 'preflight.info' : 'preflight.warningLabel')}:{' '}
                </span>
                {item.number}. {t(`preflight.${item.issue}`)}
                {item.role === 'sfx' && (
                  <span className='text-muted-foreground'> · {t('story.sfx')}</span>
                )}
                {item.scale !== null &&
                  (item.issue === 'overflow' || item.issue === 'minimumSize') && (
                    <span className='block text-muted-foreground tabular-nums'>
                      {t('preflight.scale', { percent: percent.format(item.scale) })}
                    </span>
                  )}
              </span>
            </span>
          )
          const key = `${item.layer}-${item.issue}`
          return review ? (
            <button
              type='button'
              key={key}
              className='block w-full px-2 py-1 text-start hover:bg-accent aria-pressed:bg-primary/10 aria-pressed:text-primary'
              aria-pressed={selected.includes(item.layer)}
              onClick={() => review(item)}
            >
              {label}
            </button>
          ) : (
            <div key={key} className='px-2'>
              {label}
            </div>
          )
        })}
      </section>
    )
  })
}

export function PreflightPanel() {
  const { t } = useTranslation()
  const { data, isFetching, isError } = usePreflight()
  const review = useReviewFinding()
  if (isError || isFetching || !data?.length)
    return (
      <p className='p-3 text-xs text-muted-foreground'>
        {t(isError ? 'preflight.failed' : isFetching ? 'preflight.scanning' : 'preflight.clean')}
      </p>
    )
  return (
    <ScrollArea className='min-h-0 flex-1'>
      <Findings findings={data} review={review} />
    </ScrollArea>
  )
}
