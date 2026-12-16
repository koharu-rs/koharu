'use client'

import { ChevronDown, ChevronUp, Info, TriangleAlert } from 'lucide-react'
import { useEffect, useRef } from 'react'
import { useTranslation } from 'react-i18next'

import { Choice } from '@/components/controls/Choice'
import { useShowPage } from '@/components/editor/StoryPanel'
import { usePreflight, useProject } from '@/lib/queries'
import { useKoharuStore } from '@/lib/store'
import type { Finding } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { ScrollArea } from '@koharu/ui/components/scroll-area'

export function useReviewFinding() {
  const shown = useProject().data?.page
  const show = useShowPage()
  return ({ page, layer, issue }: Finding, filter = 'all') => {
    const { selectLayers, showPanel } = useKoharuStore.getState()
    // Review now must reveal the requested issue even if a different filter is active.
    useKoharuStore.setState({ preflight: { filter, issue } })
    showPanel('preflight')
    if (shown === page) selectLayers([layer])
    else show.mutate(page, { onSuccess: () => selectLayers([layer]) })
  }
}

/** Export lists the same findings, but only Review now changes the selection. */
export function Findings({
  findings,
  review,
  current,
}: {
  current?: Finding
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
  const active = useRef<HTMLButtonElement>(null)
  useEffect(() => {
    active.current?.scrollIntoView({ block: 'nearest' })
  }, [current])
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
              ref={current === item ? active : undefined}
              aria-pressed={current === item}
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
  const selected = useKoharuStore((state) => state.selectedLayers[0])
  const { issue, filter } = useKoharuStore((state) => state.preflight)
  if (isError || isFetching || !data?.length)
    return (
      <p className='p-3 text-xs text-muted-foreground'>
        {t(isError ? 'preflight.failed' : isFetching ? 'preflight.scanning' : 'preflight.clean')}
      </p>
    )
  const choices: Record<string, string> = { all: `${t('preflight.all')} · ${data.length}` }
  for (const severity of ['warning', 'info'] as const) {
    const count = data.filter((item) => item.severity === severity).length
    if (count)
      choices[severity] =
        `${t(severity === 'warning' ? 'preflight.warningLabel' : 'preflight.info')} · ${count}`
  }
  for (const [kind, items] of Map.groupBy(data, (item) => item.issue)) {
    choices[kind] = `${t(`preflight.${kind}`)} · ${items.length}`
  }
  const value = filter in choices ? filter : 'all'
  const visible =
    value === 'all' ? data : data.filter((item) => item.issue === value || item.severity === value)
  // One layer can have several findings. Keep the specific one selected.
  const exact = visible.findIndex((item) => item.layer === selected && item.issue === issue)
  const index = exact >= 0 ? exact : visible.findIndex((item) => item.layer === selected)
  const visit = (item: Finding) => review(item, value)
  const step = (delta: number) => {
    const start = index < 0 && delta < 0 ? 0 : index
    visit(visible[(start + delta + visible.length) % visible.length]!)
  }
  return (
    <>
      <div className='flex items-center gap-1 border-b p-1.5'>
        <Choice
          value={value}
          choices={choices}
          label={t('preflight.filter')}
          size='sm'
          className='min-w-0 flex-1 text-xs'
          onChange={(filter) => useKoharuStore.setState({ preflight: { filter, issue } })}
        />
        <span aria-live='polite' className='text-xs text-muted-foreground tabular-nums'>
          {index + 1}/{visible.length}
        </span>
        <Button
          size='icon-xs'
          variant='ghost'
          aria-label={t('preflight.previous')}
          onClick={() => step(-1)}
        >
          <ChevronUp />
        </Button>
        <Button
          size='icon-xs'
          variant='ghost'
          aria-label={t('preflight.next')}
          onClick={() => step(1)}
        >
          <ChevronDown />
        </Button>
      </div>
      <ScrollArea className='min-h-0 flex-1'>
        <Findings findings={visible} current={visible[index]} review={visit} />
      </ScrollArea>
    </>
  )
}
