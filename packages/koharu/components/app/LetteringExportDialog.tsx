'use client'

import { invoke } from '@tauri-apps/api/core'
import { LoaderCircle } from 'lucide-react'
import { useId, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'

import { Button } from '@koharu/ui/components/button'
import { Checkbox } from '@koharu/ui/components/checkbox'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@koharu/ui/components/dialog'
import { NativeSelect, NativeSelectOption } from '@koharu/ui/components/native-select'

interface LetteringExportDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  pageId: string | null
  selectedIds: readonly string[]
  total: number
}

type Scope = 'current' | 'selected' | 'all'
type Format = 'white' | 'transparent'

interface ExportPage {
  pageId: string
  fileName: string
  status: 'written' | 'replaced' | 'skipped_existing' | 'skipped_no_editable_lettering' | 'failed'
  error?: string
}

interface ExportReport {
  requested: number
  written: number
  replaced: number
  skipped: number
  failed: number
  pages: ExportPage[]
}

type Result =
  | { type: 'report'; report: ExportReport }
  | { type: 'canceled' }
  | { type: 'error'; message: string }

export function LetteringExportDialog({ open, ...props }: LetteringExportDialogProps) {
  // Reopening always restores the safe defaults, including disabling overwrite.
  return open ? <LetteringExportOptions {...props} /> : null
}

function LetteringExportOptions({
  onOpenChange,
  pageId,
  selectedIds,
  total,
}: Omit<LetteringExportDialogProps, 'open'>) {
  const { t } = useTranslation()
  const id = useId()
  const [requestedScope, setScope] = useState<Scope>(pageId ? 'current' : 'all')
  const [format, setFormat] = useState<Format>('white')
  const [overwrite, setOverwrite] = useState(false)
  const [registrationMarks, setRegistrationMarks] = useState(false)
  const [pending, setPending] = useState(false)
  const [result, setResult] = useState<Result>()
  const inFlight = useRef(false)

  const selected = [...new Set(selectedIds)]
  const scope =
    (requestedScope === 'current' && !pageId) || (requestedScope === 'selected' && !selected.length)
      ? 'all'
      : requestedScope
  const available =
    scope === 'current' ? Boolean(pageId) : scope === 'selected' ? selected.length > 0 : total > 0

  const run = async () => {
    if (!available || inFlight.current) return
    inFlight.current = true
    setPending(true)
    setResult(undefined)
    try {
      const pageIds =
        scope === 'selected' ? selected : scope === 'current' && pageId ? [pageId] : []
      const report = await invoke<ExportReport | null>('export_lettering_batch', {
        options: { scope, pageIds, format, overwrite, registrationMarks },
      })
      setResult(report === null ? { type: 'canceled' } : { type: 'report', report })
    } catch (error) {
      setResult({ type: 'error', message: error instanceof Error ? error.message : String(error) })
    } finally {
      inFlight.current = false
      setPending(false)
    }
  }

  const close = () => {
    if (!inFlight.current) onOpenChange(false)
  }
  const report = result?.type === 'report' ? result.report : undefined
  const failures = report?.pages.filter((page) => page.status === 'failed') ?? []

  return (
    <Dialog open onOpenChange={(visible) => !visible && close()}>
      <DialogContent
        showCloseButton={!pending}
        className='max-h-[calc(100dvh-2rem)] overflow-y-auto sm:max-w-md'
      >
        <DialogHeader>
          <DialogTitle>{t('lettering.exportTitle')}</DialogTitle>
          <DialogDescription>{t('lettering.exportDescription')}</DialogDescription>
        </DialogHeader>
        <div className='grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-3'>
          <label htmlFor={`${id}-scope`}>{t('lettering.exportScope')}</label>
          <NativeSelect
            id={`${id}-scope`}
            className='w-full'
            value={scope}
            disabled={pending}
            onChange={(event) => setScope(event.currentTarget.value as Scope)}
          >
            <NativeSelectOption value='current' disabled={!pageId}>
              {t('lettering.exportCurrent')}
            </NativeSelectOption>
            <NativeSelectOption value='selected' disabled={!selected.length}>
              {t('lettering.exportSelected', { count: selected.length })}
            </NativeSelectOption>
            <NativeSelectOption value='all' disabled={!total && scope !== 'all'}>
              {t('lettering.exportAll', { count: total })}
            </NativeSelectOption>
          </NativeSelect>
          <label htmlFor={`${id}-format`}>{t('lettering.exportFormat')}</label>
          <NativeSelect
            id={`${id}-format`}
            className='w-full'
            value={format}
            disabled={pending}
            onChange={(event) => setFormat(event.currentTarget.value as Format)}
          >
            <NativeSelectOption value='white'>{t('lettering.exportWhite')}</NativeSelectOption>
            <NativeSelectOption value='transparent'>
              {t('lettering.exportTransparent')}
            </NativeSelectOption>
          </NativeSelect>
          <label className='col-span-2 flex items-center gap-2'>
            <Checkbox
              checked={registrationMarks}
              disabled={pending}
              onCheckedChange={(value) => setRegistrationMarks(value === true)}
            />
            {t('lettering.exportRegistrationMarks')}
          </label>
          <label className='col-span-2 flex items-center gap-2'>
            <Checkbox
              checked={overwrite}
              disabled={pending}
              onCheckedChange={(value) => setOverwrite(value === true)}
            />
            {t('lettering.exportOverwrite')}
          </label>
        </div>
        {result?.type === 'canceled' && (
          <p role='status' className='text-muted-foreground'>
            {t('lettering.exportCanceled')}
          </p>
        )}
        {result?.type === 'error' && (
          <p role='alert' className='wrap-anywhere text-destructive'>
            {t('lettering.exportError', { error: result.message })}
          </p>
        )}
        {report && (
          <section className='grid gap-2 rounded-lg border bg-muted/40 p-3'>
            <p
              role={report.failed ? 'alert' : 'status'}
              className={report.failed ? 'text-destructive' : undefined}
            >
              {t('lettering.exportReport', {
                requested: report.requested,
                written: report.written,
                replaced: report.replaced,
                skipped: report.skipped,
                failed: report.failed,
              })}
            </p>
            {!!failures.length && (
              <details open>
                <summary className='cursor-pointer font-medium'>
                  {t('lettering.exportFailures')}
                </summary>
                <ul className='mt-1 grid max-h-40 gap-2 overflow-y-auto text-xs'>
                  {failures.map((page) => (
                    <li key={page.pageId} className='wrap-anywhere'>
                      <strong>{page.fileName}</strong>
                      {page.error && <p className='text-muted-foreground'>{page.error}</p>}
                    </li>
                  ))}
                </ul>
              </details>
            )}
          </section>
        )}
        <DialogFooter>
          <Button variant='outline' disabled={pending} onClick={close}>
            {t(result ? 'common.close' : 'common.cancel')}
          </Button>
          <Button disabled={!available || pending} onClick={() => void run()}>
            {pending && <LoaderCircle aria-hidden='true' className='animate-spin' />}
            {t(pending ? 'lettering.exportRunning' : 'lettering.exportRun')}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
