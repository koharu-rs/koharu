'use client'

import { useMutationState } from '@tanstack/react-query'
import { ChevronDown, CircleAlert, Download, LoaderCircle, Square, X } from 'lucide-react'
import { useState } from 'react'
import { useTranslation } from 'react-i18next'

import { Downloads, ProgressRow } from '@/components/controls/Downloads'
import { send, usePages } from '@/lib/queries'
import { useKoharuStore, type Job } from '@/lib/store'
import { commands, type Transfer } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@koharu/ui/components/collapsible'
import { cn } from '@koharu/ui/lib/utils'

export function ActivityCenter() {
  const { t } = useTranslation()
  const jobs = useKoharuStore((state) => state.jobs)
  const downloads = useKoharuStore((state) => state.downloads)
  const dismissDownload = useKoharuStore((state) => state.dismissDownload)
  // A chapter's pages still coming; a failure stops it, and its toast says why.
  const loading = useKoharuStore((state) => state.loading)
  const chapter = loading && !loading.error && loading.loaded < loading.total ? loading : null
  const activities = useMutationState({
    filters: { status: 'pending' },
    select: (mutation) => ({ id: mutation.mutationId, label: mutation.meta?.activity }),
  }).flatMap(({ id, label }) => (label ? [{ id, label }] : []))
  const visibleJobs = Object.values(jobs).filter(
    (job) => job.state === 'running' || job.state === 'failed',
  )
  const runningDownloads = Object.values(downloads).filter(
    (download) => download.state === 'Running',
  )
  const failedDownloads = Object.values(downloads).filter((download) => failure(download) !== null)
  const visibleDownloads = [...runningDownloads, ...failedDownloads]
  // Collapsed to its title, which then says whether work runs or failed, so it covers less of
  // the canvas and the panel beside it; like other open things it starts open again next time.
  const [open, setOpen] = useState(true)
  if (
    activities.length === 0 &&
    visibleJobs.length === 0 &&
    visibleDownloads.length === 0 &&
    !chapter
  )
    return null
  const running =
    activities.length > 0 ||
    chapter !== null ||
    runningDownloads.length > 0 ||
    visibleJobs.some((job) => job.state === 'running')
  const failing = failedDownloads.length > 0 || visibleJobs.some((job) => job.state === 'failed')

  return (
    <Collapsible
      open={open}
      onOpenChange={setOpen}
      render={<aside />}
      aria-label={t('activity.title')}
      className={cn(
        'absolute right-3 bottom-9 z-30 flex max-h-[calc(100%-3rem)] max-w-[calc(100%-1.5rem)] flex-col rounded-2xl border border-border/50 bg-popover shadow-md',
        open && 'w-72',
      )}
    >
      <CollapsibleTrigger className='group flex w-full items-center gap-2 rounded-2xl px-3 py-2 outline-none focus-visible:ring-2 focus-visible:ring-ring/40'>
        <span className='text-[10px] font-semibold tracking-[0.1em] uppercase'>
          {t('activity.title')}
        </span>
        {!open && running && (
          <LoaderCircle
            className='size-3 animate-spin text-primary motion-reduce:animate-none'
            aria-hidden='true'
          />
        )}
        {!open && failing && <CircleAlert className='size-3 text-destructive' aria-hidden='true' />}
        <ChevronDown
          className='ml-auto size-3 rotate-180 text-muted-foreground transition-transform group-data-[panel-open]:rotate-0'
          aria-hidden='true'
        />
      </CollapsibleTrigger>
      {/* Kept mounted while collapsed, so a download's speed keeps its readings. */}
      <CollapsibleContent keepMounted className='min-h-0 overflow-y-auto border-t'>
        {activities.map((activity) => (
          <div
            key={activity.id}
            role='status'
            className='grid grid-cols-[1rem_minmax(0,1fr)] items-center gap-x-2.5 border-b p-3 last:border-b-0'
          >
            <LoaderCircle
              className='size-3.5 animate-spin justify-self-center text-primary motion-reduce:animate-none'
              aria-hidden='true'
            />
            <span className='truncate text-[11px] font-medium'>{t(activity.label)}</span>
          </div>
        ))}
        {chapter && (
          <ProgressRow
            icon={<Download className='mt-0.5 size-3.5 justify-self-center text-primary' />}
            label={t('activity.loadingPages', { loaded: chapter.loaded, total: chapter.total })}
            completed={chapter.loaded}
            total={chapter.total}
          />
        )}
        {runningDownloads.length > 0 && <Downloads downloads={runningDownloads} />}
        {failedDownloads.map((download) => (
          <Failure
            key={download.id}
            message={failure(download) || t('activity.downloadFailed')}
            onDismiss={() => dismissDownload(download.id)}
          />
        ))}
        {visibleJobs.map((job) => (
          <JobItem key={job.id} job={job} />
        ))}
      </CollapsibleContent>
    </Collapsible>
  )
}

function JobItem({ job }: { job: Job }) {
  const { t } = useTranslation()
  const dismiss = useKoharuStore((state) => state.dismissJob)
  // Numbered by position in the rail, so the row says where in the run this is.
  const pages = usePages(job.page !== null).data
  const detail = (job.state === 'failed' ? job.failed : [job.page])
    .map((id) => pages?.findIndex((page) => page.id === id) ?? -1)
    .filter((index) => index >= 0)
    .map((index) => t('navigator.pageNumber', { number: index + 1 }))
    .join(', ')
  if (job.state === 'failed') {
    return (
      <Failure
        message={job.error || t('activity.processingFailed')}
        detail={detail}
        onDismiss={() => dismiss(String(job.id))}
      />
    )
  }
  return (
    <ProgressRow
      icon={<span className='mt-1.5 size-1.5 justify-self-center rounded-full bg-primary' />}
      label={
        job.stage ? t(`phase.${job.stage}`, { defaultValue: job.stage }) : t('activity.processing')
      }
      detail={detail}
      completed={job.completed}
      total={job.total}
      action={
        <Button
          size='icon-xs'
          variant='ghost'
          className='-mt-1'
          aria-label={t('activity.stop')}
          onClick={() => send(commands.stopPipeline)}
        >
          <Square className='size-2.5 fill-current' />
        </Button>
      }
    />
  )
}

/** A failure's row: why, and under it where, as a running row names its page. Its message copies
 * for a report from a button before the dismiss one, as an error's toast places its action. */
function Failure({
  message,
  detail,
  onDismiss,
}: {
  message: string
  detail?: string
  onDismiss: () => void
}) {
  const { t } = useTranslation()
  const [copied, setCopied] = useState(false)
  return (
    <div className='grid grid-cols-[1rem_minmax(0,1fr)_auto_1.5rem] items-start gap-x-2.5 border-b p-3 text-[11px] last:border-b-0'>
      <CircleAlert className='mt-0.5 size-3.5 justify-self-center text-destructive' />
      <div className='min-w-0'>
        <p className='max-h-60 overflow-y-auto wrap-anywhere text-destructive'>{message}</p>
        {detail ? (
          <p className='mt-0.5 truncate text-[10px] text-muted-foreground'>{detail}</p>
        ) : null}
      </div>
      <Button
        size='xs'
        variant='outline'
        className='-mt-1'
        onClick={() => void navigator.clipboard.writeText(message).then(() => setCopied(true))}
      >
        {t(copied ? 'common.copied' : 'common.copy')}
      </Button>
      <Button
        size='icon-xs'
        variant='ghost'
        className='-mt-1'
        aria-label={t('activity.dismiss')}
        onClick={onDismiss}
      >
        <X />
      </Button>
    </div>
  )
}

/** Why a download failed, or `null` while it hasn't. */
function failure(download: Transfer): string | null {
  return typeof download.state === 'object' ? download.state.Failed : null
}
