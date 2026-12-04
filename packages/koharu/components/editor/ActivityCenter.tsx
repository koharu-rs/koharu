'use client'

import { useMutationState } from '@tanstack/react-query'
import { ChevronDown, CircleAlert, Download, LoaderCircle, Square, X } from 'lucide-react'
import { useEffect, useState, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'

import { cldrLocales } from '@/lib/i18n'
import { send, usePages } from '@/lib/queries'
import { useKoharuStore, type Job } from '@/lib/store'
import { commands, type Transfer } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@koharu/ui/components/collapsible'
import { Progress, ProgressLabel, ProgressValue } from '@koharu/ui/components/progress'
import { cn } from '@koharu/ui/lib/utils'

/** The bytes from which a download's row says how fast it goes: a model or a runtime package
 * reaches them, and a font or a model's small files, done in a moment, don't. */
const MEASURED = 32e6
/** How long no bytes arrive before the row says it waits for the connection. */
const STALLED = 3000
/** How long the amount done and the time left each stay before the other takes its place. */
const TURN = 6000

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
        'absolute right-3 bottom-9 z-30 flex max-w-[calc(100%-1.5rem)] flex-col rounded-2xl border border-border/50 bg-popover shadow-md',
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
      <CollapsibleContent keepMounted className='border-t'>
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

/** The downloads under way, as one row, so what it measures carries on as files come and go. */
function Downloads({ downloads }: { downloads: Transfer[] }) {
  const { t } = useTranslation()
  const total = downloads.reduce((sum, download) => sum + download.total, 0)
  const completed = downloads.reduce((sum, download) => sum + download.completed, 0)
  const known = downloads.every((download) => download.total > 0)
  return (
    <ProgressRow
      icon={<Download className='mt-0.5 size-3.5 justify-self-center text-primary' />}
      label={
        downloads.length > 1
          ? t('activity.downloadingFiles', { count: downloads.length })
          : downloads[0].name || t('activity.modelDownload')
      }
      completed={known ? completed : null}
      total={total}
      footer={
        Math.max(total, completed) >= MEASURED && (
          <DownloadRate completed={completed} total={known ? total : 0} />
        )
      }
    />
  )
}

/** The line under a download's bar: on the right how fast it goes, and on the left how much is
 * done and how long is left, taking turns. While no bytes arrive it says only that it waits, so a
 * slow download doesn't look like a stuck one. `total` is 0 while the size isn't known. */
function DownloadRate({ completed, total }: { completed: number; total: number }) {
  const { t, i18n } = useTranslation()
  // The speed stays at its last reading while nothing arrives, so the time left fades out whole.
  const [rate, setRate] = useState({ speed: 0, stalled: false, turn: 0 })
  useEffect(() => {
    const start = performance.now()
    let received = 0
    let arrived = start
    // The last three seconds' readings, which the speed is averaged over.
    let samples = [{ at: start, received }]
    // Bytes are counted as each download tells of them, since the row's own sum falls when one
    // finishes, and a finished one is gone from the store with its last bytes.
    const unsubscribe = useKoharuStore.subscribe(({ downloads }, previous) => {
      if (downloads === previous.downloads) return
      let gained = 0
      for (const download of Object.values(downloads)) {
        // A file that starts over is at fewer bytes than before, which isn't an arrival.
        const was = previous.downloads[String(download.id)]?.completed ?? 0
        gained += Math.max(0, download.completed - was)
      }
      for (const [id, was] of Object.entries(previous.downloads)) {
        if (!(id in downloads) && was.state === 'Running')
          gained += Math.max(0, was.total - was.completed)
      }
      if (gained > 0) {
        received += gained
        arrived = performance.now()
      }
    })
    const timer = setInterval(() => {
      const now = performance.now()
      samples = [...samples.slice(-3), { at: now, received }]
      const speed = ((received - samples[0].received) * 1000) / (now - samples[0].at)
      setRate((rate) => ({
        speed: speed > 0 ? speed : rate.speed,
        stalled: now - arrived >= STALLED,
        turn: Math.floor((now - start) / TURN) % 2,
      }))
    }, 1000)
    return () => {
      unsubscribe()
      clearInterval(timer)
    }
  }, [])

  const left = total > completed && rate.speed > 0 ? (total - completed) / rate.speed : null
  const shown = rate.stalled ? null : left !== null && rate.turn === 1 ? 'left' : 'amount'
  const locale = cldrLocales[i18n.language] ?? i18n.language
  const amount = bytes(completed, locale)
  // Hours and minutes, minutes, or under a minute and a half seconds, as the language writes them.
  const minutes = Math.round((left ?? 0) / 60)
  const time =
    left === null
      ? null
      : new Intl.DurationFormat(locale, { style: 'short' }).format(
          minutes >= 60
            ? { hours: Math.floor(minutes / 60), minutes: minutes % 60 }
            : left >= 90
              ? { minutes }
              : { seconds: Math.max(1, Math.round(left)) },
        )
  // One side fades out before the other fades in.
  const side = (visible: boolean) =>
    cn(
      'col-start-1 row-start-1 truncate transition-opacity duration-400 motion-reduce:transition-none',
      visible ? 'opacity-100 delay-400' : 'opacity-0',
    )
  return (
    <div className='mt-1.5 flex gap-2 text-[10px] text-muted-foreground tabular-nums'>
      <div className='grid min-w-0'>
        <span aria-hidden={shown !== 'amount'} className={side(shown === 'amount')}>
          {total > 0
            ? t('activity.downloaded', {
                completed: amount,
                total: bytes(total, locale),
              })
            : amount}
        </span>
        <span aria-hidden={shown !== 'left'} className={side(shown === 'left')}>
          {time !== null && t('activity.timeLeft', { time })}
        </span>
      </div>
      <span className='ml-auto shrink-0'>
        {rate.stalled
          ? t('activity.waitingForConnection')
          : rate.speed > 0 && bytes(rate.speed, locale, '-per-second')}
      </span>
    </div>
  )
}

/** Bytes as `locale` writes them, in the largest decimal unit they fill. */
function bytes(count: number, locale: string, per = ''): string {
  const [unit, scale] =
    count >= 1e9 ? ['gigabyte', 1e9] : count >= 1e6 ? ['megabyte', 1e6] : ['kilobyte', 1e3]
  const digits = scale === 1e3 ? 0 : 1
  return new Intl.NumberFormat(locale, {
    style: 'unit',
    unit: unit + per,
    unitDisplay: 'short',
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  }).format(count / scale)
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

/** A row of work under way: its name and how far along it is, in the interface's language, over
 * its bar, which runs on its own while the total is unknown. */
function ProgressRow({
  icon,
  label,
  detail,
  completed,
  total,
  action,
  footer,
}: {
  icon: ReactNode
  label: string
  /** Where the work is, under its name. */
  detail?: string
  completed: number | null
  total: number
  action?: ReactNode
  /** Under the bar. */
  footer?: ReactNode
}) {
  const { i18n } = useTranslation()
  return (
    <div className='grid grid-cols-[1rem_minmax(0,1fr)_1.5rem] items-start gap-x-2.5 border-b p-3 last:border-b-0'>
      {icon}
      <div className='min-w-0'>
        <Progress
          value={completed !== null && total > 0 ? Math.min(completed, total) : null}
          max={total || 100}
          locale={i18n.language}
          className='min-w-0 gap-x-2 gap-y-1.5'
        >
          <ProgressLabel className='min-w-0 flex-1 truncate text-[11px] font-medium'>
            {label}
          </ProgressLabel>
          <ProgressValue className='text-[10px] text-foreground' />
          {detail && <p className='w-full truncate text-[10px] text-muted-foreground'>{detail}</p>}
        </Progress>
        {footer}
      </div>
      {action ?? <span aria-hidden='true' />}
    </div>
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
