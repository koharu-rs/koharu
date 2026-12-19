'use client'

import { invoke } from '@tauri-apps/api/core'
import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'

import { useCommand } from '@/lib/queries'
import type { PageId } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@koharu/ui/components/dialog'
import {
  MenubarItem,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
} from '@koharu/ui/components/menubar'

// The private test branch uses typed calls without changing the generated protocol file.
type Preview = {
  token: string
  page: PageId
  matched: number
  total: number
  missing: number[]
  resized: boolean
}

async function preparePreview(page: PageId, label: string) {
  const value = await invoke<Preview | null>('import_lettering', { page, label })
  if (value === null) return null
  try {
    const bytes = await invoke<ArrayBuffer>('preview_lettering', { token: value.token })
    return { ...value, url: URL.createObjectURL(new Blob([bytes], { type: 'image/png' })) }
  } catch (error) {
    await invoke('cancel_lettering', { token: value.token }).catch(() => undefined)
    throw error
  }
}

export function useExternalLettering(page: PageId | null) {
  const { t } = useTranslation()
  const [draft, setDraft] = useState<(Preview & { url: string }) | null>(null)

  useEffect(() => {
    if (draft === null) return
    return () => {
      URL.revokeObjectURL(draft.url)
      void invoke('cancel_lettering', { token: draft.token }).catch(() => undefined)
    }
  }, [draft])

  const exporting = useCommand(
    ['lettering', 'export'],
    (page: PageId) => invoke<boolean>('export_lettering', { page }),
    'lettering.export',
  )
  const importing = useCommand(
    ['lettering', 'import'],
    async (page: PageId) => {
      const preview = await preparePreview(page, t('lettering.apply'))
      if (preview !== null) setDraft(preview)
    },
    'lettering.import',
  )
  const applying = useCommand(
    ['lettering', 'apply'],
    async (token: string) => {
      try {
        await invoke('apply_lettering', { token })
      } finally {
        setDraft(null)
      }
    },
    'lettering.apply',
  )
  const disabled = page === null || importing.busy || exporting.busy || draft !== null
  const menu = (
    <MenubarSub>
      <MenubarSubTrigger disabled={disabled}>{t('lettering.menu')}</MenubarSubTrigger>
      <MenubarSubContent>
        <MenubarItem disabled={disabled} onClick={() => page && exporting.run(page)}>
          {t('lettering.export')}
        </MenubarItem>
        <MenubarItem disabled={disabled} onClick={() => page && importing.run(page)}>
          {t('lettering.import')}
        </MenubarItem>
      </MenubarSubContent>
    </MenubarSub>
  )
  const dialog = draft && (
    <Dialog open onOpenChange={(open) => !open && !applying.busy && setDraft(null)}>
      <DialogContent className='sm:max-w-4xl'>
        <DialogHeader>
          <DialogTitle>{t('lettering.preview')}</DialogTitle>
          <DialogDescription>{t('lettering.review')}</DialogDescription>
        </DialogHeader>
        <p className='text-sm'>
          {t('lettering.coverage', { matched: draft.matched, total: draft.total })}
        </p>
        {draft.missing.length > 0 && (
          <p className='text-sm' role='status'>
            {t('lettering.missing', { areas: draft.missing.join(', ') })}
          </p>
        )}
        {draft.resized && <p className='text-sm'>{t('lettering.resized')}</p>}
        {/* eslint-disable-next-line @next/next/no-img-element -- the preview is a local blob. */}
        <img
          src={draft.url}
          alt={t('lettering.preview')}
          className='mx-auto block max-h-[58vh] max-w-full object-contain'
        />
        <DialogFooter>
          <Button variant='outline' disabled={applying.busy} onClick={() => setDraft(null)}>
            {t('common.cancel')}
          </Button>
          <Button
            disabled={applying.busy || page !== draft.page}
            onClick={() => applying.run(draft.token)}
          >
            {t('lettering.apply')}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
  return { menu, dialog }
}
