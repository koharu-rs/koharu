'use client'

import * as Sentry from '@sentry/nextjs'
import { useIsMutating, useMutation } from '@tanstack/react-query'
import { invoke } from '@tauri-apps/api/core'
import { openUrl } from '@tauri-apps/plugin-opener'
import { ArrowLeft, BookOpen, FilePlus2, FolderOpen, LoaderCircle, PenLine } from 'lucide-react'
import Image from 'next/image'
import { useState, type ComponentProps } from 'react'
import { useTranslation } from 'react-i18next'

import { AboutDialog } from '@/components/app/AboutDialog'
import { LetteringExportDialog } from '@/components/app/LetteringExportDialog'
import { LetteringWorkbench } from '@/components/app/LetteringWorkbench'
import { checkForUpdates } from '@/components/app/Updater'
import { useMacOS, WindowControls } from '@/components/app/WindowChrome'
import { Choice } from '@/components/controls/Choice'
import { zoomStep } from '@/components/editor/CanvasWorkspace'
import { allLayers, removableLayers } from '@/lib/document'
import { openFind } from '@/lib/find'
import {
  send,
  showPage,
  useCommand,
  useImportPages,
  usePage,
  usePaste,
  usePreferences,
  useProject,
  useSavePreferences,
} from '@/lib/queries'
import { applyDefaultStyles, deleteSelection } from '@/lib/scene'
import { useKeyboard, type Shortcut } from '@/lib/shortcuts'
import { useKoharuStore } from '@/lib/store'
import { commands, type ExportFormat, type ImageFormat, type PageId } from '@koharu/ipc/protocol'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@koharu/ui/components/alert-dialog'
import { Button } from '@koharu/ui/components/button'
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@koharu/ui/components/dialog'
import {
  Menubar,
  MenubarCheckboxItem,
  MenubarContent,
  MenubarItem,
  MenubarMenu,
  MenubarSeparator,
  MenubarShortcut,
  MenubarSub,
  MenubarSubContent,
  MenubarSubTrigger,
  MenubarTrigger as UiMenubarTrigger,
} from '@koharu/ui/components/menubar'
import { Slider } from '@koharu/ui/components/slider'
import { ToggleGroup, ToggleGroupItem } from '@koharu/ui/components/toggle-group'
import { cn } from '@koharu/ui/lib/utils'

export function TitleBar() {
  const { t } = useTranslation()
  const [aboutOpen, setAboutOpen] = useState(false)
  const [letteringOpen, setLetteringOpen] = useState(false)
  const [letteringNativePage, setLetteringNativePage] = useState<{
    pageId: PageId
    projectName: string
  } | null>(null)
  const [letteringExportOpen, setLetteringExportOpen] = useState(false)
  // Kept once asked for, so the dialog closes in place.
  const [exportOptions, setExportOptions] = useState<ExportOptions>()
  const [exportOpen, setExportOpen] = useState(false)
  const askExportOptions = (options: ExportOptions) => {
    setExportOptions(options)
    setExportOpen(true)
  }
  const [replacing, setReplacing] = useState<Replacing>()
  const [replaceOpen, setReplaceOpen] = useState(false)
  const askReplace = (replacing: Replacing) => {
    setReplacing(replacing)
    setReplaceOpen(true)
  }
  const macOS = useMacOS()
  const project = useProject().data
  const preferences = usePreferences().data
  const savePreferences = useSavePreferences()
  const pageQuery = usePage(Boolean(project))
  const pages = project?.pages ?? []
  const page = project ? (pageQuery.data ?? null) : null
  const pageNumber = page ? pages.findIndex((candidate) => candidate.id === page.id) + 1 : 0
  const history = project?.history
  const original = useKoharuStore((state) => state.original)
  const setOriginal = useKoharuStore((state) => state.setOriginal)
  const rulers = useKoharuStore((state) => state.rulers)
  const setRulers = useKoharuStore((state) => state.setRulers)
  const grid = useKoharuStore((state) => state.grid)
  const setGrid = useKoharuStore((state) => state.setGrid)
  const historyOpen = useKoharuStore((state) => state.historyOpen)
  const setHistoryOpen = useKoharuStore((state) => state.setHistoryOpen)
  const selectedLayers = useKoharuStore((state) => state.selectedLayers)
  const selectLayers = useKoharuStore((state) => state.selectLayers)
  const selectedPages = useKoharuStore((state) => state.selectedPages)
  const setSettingsOpen = useKoharuStore((state) => state.setSettingsOpen)
  const settingsOpen = useKoharuStore((state) => state.settingsOpen)
  const reading = useKoharuStore((state) => state.reading)
  const setReading = useKoharuStore((state) => state.setReading)
  // Undo, Redo, Select All Layers and Delete act on the editor's page, Paste shows the page it
  // adds there, and the View menu changes how the editor shows it, so, as their shortcuts, only
  // while it shows. The reader draws its pages on the same canvas, fit and as they are.
  const covered = settingsOpen || reading
  const { importPages, importing } = useImportPages()
  const paste = usePaste()
  const [letteringBatchReport, setLetteringBatchReport] = useState<LetteringBatchReport | null>(
    null,
  )
  const lettering = useCommand(
    ['lettering-sheets'],
    async () => {
      const report = await invoke<LetteringBatchReport | null>('lettering_import_batch', {
        label: t('menu.letteringLayer'),
      })
      if (report) setLetteringBatchReport(report)
    },
    'menu.letteringExchange',
  )
  const updateCheck = useMutation({ mutationFn: () => checkForUpdates(true) })
  const exportable = pages.map(({ id }) => id).filter((id) => selectedPages.includes(id))

  /** Sentry's feedback form, in the interface's language; it leaves the page when it closes. */
  const sendFeedback = async () => {
    const feedback = Sentry.getFeedback()
    if (!feedback) return
    // The window, its native canvas included, goes with the feedback: the form's own
    // screenshot asks for a screen capture, which CEF refuses. The capture waits for the Help
    // menu to close and for CEF to paint the page without it, two frames after that.
    for (let frame = 0, clear = 0; frame < 30 && clear < 4; frame++) {
      await new Promise((resolve) => requestAnimationFrame(resolve))
      clear = document.querySelector('[role="menu"]') ? 0 : clear + 1
    }
    const image = new Uint8Array(await invoke<ArrayBuffer>('capture'))
    const attach = Sentry.getClient()?.on('preprocessEvent', (event, hint) => {
      if (event.type === 'feedback' && hint) {
        hint.attachments = [
          ...(hint.attachments ?? []),
          { filename: 'screenshot.png', data: image },
        ]
      }
    })
    const form = await feedback.createForm({
      formTitle: t('feedback.title'),
      nameLabel: t('feedback.name'),
      namePlaceholder: t('feedback.namePlaceholder'),
      emailLabel: t('feedback.email'),
      emailPlaceholder: t('feedback.emailPlaceholder'),
      messageLabel: t('feedback.message'),
      messagePlaceholder: t('feedback.messagePlaceholder'),
      isRequiredLabel: t('feedback.required'),
      submitButtonLabel: t('feedback.submit'),
      cancelButtonLabel: t('feedback.cancel'),
      successMessageText: t('feedback.sent'),
      errorEmptyMessageText: t('feedback.emptyMessage'),
      errorNoClientText: t('feedback.noClient'),
      errorTimeoutText: t('feedback.timeout'),
      errorForbiddenText: t('feedback.forbidden'),
      errorGenericText: t('feedback.failed'),
      onFormClose: () => {
        release()
        form.removeFromDom()
      },
      onFormSubmitted: () => release(),
    })
    // Keys typed in the form stay in it: the editor's shortcuts can't see into its shadow DOM
    // and would take them for the page's, deleting the selection on Backspace.
    const host = document.getElementById('sentry-feedback')
    const keep = (event: Event) => event.stopPropagation()
    host?.addEventListener('keydown', keep)
    host?.addEventListener('keyup', keep)
    const release = () => {
      attach?.()
      host?.removeEventListener('keydown', keep)
      host?.removeEventListener('keyup', keep)
    }
    form.appendToDom()
    form.open()
  }

  return (
    <>
      <header
        data-tauri-drag-region='deep'
        className='relative flex h-10 shrink-0 items-center bg-[var(--surface-titlebar)] text-[12px]'
      >
        {macOS ? (
          <div className='w-[84px] shrink-0' />
        ) : (
          <div className='relative z-10 flex h-full w-10 shrink-0 items-center justify-center rounded-br-lg'>
            <Image
              className='pointer-events-none'
              src='/icon.png'
              alt='Koharu'
              width={16}
              height={16}
              draggable={false}
              priority
            />
          </div>
        )}
        <Menubar className='relative z-10 h-full shrink-0 gap-0 border-0 bg-transparent p-0 shadow-none'>
          <MenubarMenu>
            <MenubarTrigger>{t('menu.file')}</MenubarTrigger>
            <MenubarContent>
              <MenubarSub>
                <MenubarSubTrigger disabled={!project || importing} aria-busy={importing}>
                  {importing && <LoaderCircle className='animate-spin' aria-hidden='true' />}
                  {importing ? t('navigator.importing') : t('menu.import')}
                </MenubarSubTrigger>
                <MenubarSubContent>
                  <MenubarItem disabled={importing} onClick={() => importPages('files')}>
                    <FilePlus2 />
                    {t('navigator.importFiles')}
                  </MenubarItem>
                  <MenubarItem disabled={importing} onClick={() => importPages('folder')}>
                    <FolderOpen />
                    {t('navigator.importFolder')}
                  </MenubarItem>
                </MenubarSubContent>
              </MenubarSub>
              <ExportMenu
                label='menu.export'
                pages={null}
                disabled={pages.length === 0}
                onOptions={askExportOptions}
                onReplacing={askReplace}
              />
              <ExportMenu
                label='menu.exportSelected'
                pages={exportable}
                disabled={exportable.length === 0}
                onOptions={askExportOptions}
                onReplacing={askReplace}
              />
              <MenubarSub>
                <MenubarSubTrigger disabled={!pages.length || lettering.busy}>
                  {t('menu.letteringExchange')}
                </MenubarSubTrigger>
                <MenubarSubContent>
                  <MenubarItem disabled={!page || covered} onClick={() => setLetteringOpen(true)}>
                    {t('lettering.title')}
                  </MenubarItem>
                  <MenubarItem
                    disabled={!page}
                    onClick={() =>
                      page && send(commands.runPipeline, { pages: [page.id] }, ['detect'])
                    }
                  >
                    {t('lettering.detectPage')}
                  </MenubarItem>
                  <MenubarItem
                    disabled={!page}
                    onClick={() =>
                      page && send(commands.runPipeline, { pages: [page.id] }, ['inpaint'])
                    }
                  >
                    {t('lettering.cleanPage')}
                  </MenubarItem>
                  <MenubarItem onClick={() => setLetteringExportOpen(true)}>
                    {t('lettering.exportTitle')}
                  </MenubarItem>
                  <MenubarItem onClick={() => lettering.run()}>
                    {t('lettering.batchDirect')}
                  </MenubarItem>
                </MenubarSubContent>
              </MenubarSub>
              <MenubarSeparator />
              {/* Google Docs' Use my default styles and Save as my default styles: a project keeps
                its own styles, which Preferences' only start. */}
              <MenubarItem
                disabled={!project || !preferences}
                onClick={() =>
                  preferences && send(applyDefaultStyles, preferences.renderer.styles ?? {})
                }
              >
                {t('menu.useDefaultStyles')}
              </MenubarItem>
              <MenubarItem
                disabled={!project || !preferences}
                onClick={() =>
                  project &&
                  preferences &&
                  savePreferences.mutate({
                    ...preferences,
                    renderer: { ...preferences.renderer, styles: project.meta.styles ?? {} },
                  })
                }
              >
                {t('menu.saveDefaultStyles')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem disabled={!project} onClick={() => send(commands.close)}>
                {t('menu.closeProject')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem onClick={() => setSettingsOpen(true)}>{t('menu.settings')}</MenubarItem>
            </MenubarContent>
          </MenubarMenu>

          <MenubarMenu>
            <MenubarTrigger>{t('menu.edit')}</MenubarTrigger>
            <MenubarContent>
              <MenubarItem
                disabled={covered || !history || history.current === 0}
                onClick={() => send(commands.undo)}
              >
                {t('menu.undo')}
                <KeyShortcut shortcut='undo' />
              </MenubarItem>
              <MenubarItem
                disabled={covered || !history || history.current >= history.steps.length}
                onClick={() => send(commands.redo)}
              >
                {t('menu.redo')}
                <KeyShortcut shortcut='redo' />
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem disabled={covered || !project || importing} onClick={() => paste.run()}>
                {t('menu.paste')}
                <KeyShortcut shortcut='paste' />
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem
                disabled={covered || !page}
                onClick={() => selectLayers(allLayers(page?.layers ?? []))}
              >
                {t('menu.selectAllLayers')}
                <KeyShortcut shortcut='selectAll' />
              </MenubarItem>
              <MenubarItem disabled={covered || !page} onClick={openFind}>
                {t('menu.find')}
                <KeyShortcut shortcut='find' />
              </MenubarItem>
              <MenubarItem
                disabled={
                  covered || removableLayers(page?.layers ?? [], selectedLayers).length === 0
                }
                variant='destructive'
                onClick={() => send(deleteSelection, selectedLayers, page?.layers ?? [])}
              >
                {t('menu.delete')}
                <KeyShortcut shortcut='delete' />
              </MenubarItem>
              <MenubarSeparator />
              {/* Frees the GPU, as Photoshop's Edit → Purge frees memory. */}
              <MenubarItem onClick={() => send(commands.unload)}>
                {t('menu.unloadModels')}
              </MenubarItem>
            </MenubarContent>
          </MenubarMenu>

          <MenubarMenu>
            <MenubarTrigger>{t('menu.view')}</MenubarTrigger>
            {/* As wide as its longest item, so a long label and its shortcut keep one line. */}
            <MenubarContent className='w-max'>
              <MenubarItem disabled={covered || !page} onClick={() => zoomStep(1)}>
                {t('menu.zoomIn')}
                <KeyShortcut shortcut='zoomIn' />
              </MenubarItem>
              <MenubarItem disabled={covered || !page} onClick={() => zoomStep(-1)}>
                {t('menu.zoomOut')}
                <KeyShortcut shortcut='zoomOut' />
              </MenubarItem>
              <MenubarItem disabled={covered || !page} onClick={() => send(commands.fit)}>
                {t('menu.fit')}
                <KeyShortcut shortcut='fit' />
              </MenubarItem>
              <MenubarItem disabled={covered || !page} onClick={() => send(commands.setZoom, 1)}>
                {t('menu.actualSize')}
                <KeyShortcut shortcut='actualSize' />
              </MenubarItem>
              <MenubarCheckboxItem
                disabled={covered || !page}
                checked={original}
                onCheckedChange={setOriginal}
                closeOnClick
              >
                {t('menu.original')}
                <KeyShortcut shortcut='original' />
              </MenubarCheckboxItem>
              <MenubarSeparator />
              <MenubarCheckboxItem
                disabled={covered || !page}
                checked={rulers}
                onCheckedChange={setRulers}
                closeOnClick
              >
                {t('menu.rulers')}
                <KeyShortcut shortcut='rulers' />
              </MenubarCheckboxItem>
              <MenubarCheckboxItem
                disabled={covered || !page}
                checked={grid.shown}
                onCheckedChange={(shown) => setGrid({ shown })}
                closeOnClick
              >
                {t('menu.grid')}
                <KeyShortcut shortcut='grid' />
              </MenubarCheckboxItem>
              {/* Photoshop snaps to the grid only while it shows. */}
              <MenubarCheckboxItem
                disabled={covered || !page || !grid.shown}
                checked={grid.snap}
                onCheckedChange={(snap) => setGrid({ snap })}
                closeOnClick
              >
                {t('menu.snapToGrid')}
                <KeyShortcut shortcut='snap' />
              </MenubarCheckboxItem>
              <MenubarSeparator />
              <MenubarCheckboxItem
                disabled={covered || !page}
                checked={historyOpen}
                onCheckedChange={setHistoryOpen}
                closeOnClick
              >
                {t('menu.history')}
              </MenubarCheckboxItem>
            </MenubarContent>
          </MenubarMenu>

          <MenubarMenu>
            <MenubarTrigger>{t('menu.help')}</MenubarTrigger>
            <MenubarContent>
              <MenubarItem
                onClick={() =>
                  void openUrl('https://github.com/koharu-rs/koharu').catch(() => undefined)
                }
              >
                {t('menu.github')}
              </MenubarItem>
              <MenubarItem
                onClick={() => void openUrl('https://discord.gg/mHvHkxGnUY').catch(() => undefined)}
              >
                {t('menu.discord')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem
                onClick={() =>
                  void openUrl('https://github.com/sponsors/mayocream').catch(() => undefined)
                }
              >
                {t('menu.donate')}
              </MenubarItem>
              <MenubarItem onClick={() => void sendFeedback().catch(() => undefined)}>
                {t('menu.feedback')}
              </MenubarItem>
              <MenubarSeparator />
              <MenubarItem disabled={updateCheck.isPending} onClick={() => updateCheck.mutate()}>
                {t('menu.checkForUpdates')}
              </MenubarItem>
              <MenubarItem onClick={() => setAboutOpen(true)}>{t('menu.about')}</MenubarItem>
            </MenubarContent>
          </MenubarMenu>
        </Menubar>

        <div className='min-w-0 flex-1' />
        <div className='pointer-events-none absolute inset-y-0 left-1/2 flex max-w-[40vw] min-w-16 -translate-x-1/2 items-center justify-center px-3 text-[11px] text-muted-foreground select-none'>
          {project ? (
            <span className='truncate'>
              <span className='font-medium text-foreground'>{project.name}</span>
              {page && (
                <>
                  <span className='mx-2'>/</span>
                  <span>{t('navigator.pageNumber', { number: pageNumber })}</span>
                </>
              )}
            </span>
          ) : (
            <span>Koharu</span>
          )}
        </div>

        {project &&
          !covered &&
          !letteringOpen &&
          page &&
          letteringNativePage?.pageId === page.id &&
          letteringNativePage.projectName === project.name && (
            <Button
              variant='outline'
              size='xs'
              className='relative z-10 mr-2 shrink-0'
              onClick={() => {
                setLetteringNativePage(null)
                setLetteringOpen(true)
              }}
            >
              <ArrowLeft />
              {t('lettering.returnToWorkbench')}
            </Button>
          )}
        {project && !settingsOpen && (
          <ToggleGroup
            value={[reading ? 'read' : 'edit']}
            onValueChange={([next]) => next && setReading(next === 'read')}
            aria-label={t('reader.mode')}
            className='relative z-10 mr-2 shrink-0 rounded-md border border-input bg-background p-0.5'
          >
            {(
              [
                ['read', BookOpen, t('reader.read')],
                ['edit', PenLine, t('reader.edit')],
              ] as const
            ).map(([value, Icon, label]) => (
              <ToggleGroupItem
                key={value}
                value={value}
                className='h-6 gap-1 px-2 text-[10px] text-muted-foreground aria-pressed:bg-primary aria-pressed:text-primary-foreground hover:aria-pressed:bg-primary/90'
              >
                <Icon className='size-3' />
                {label}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        )}
        {!macOS && <WindowControls />}
      </header>
      <AboutDialog open={aboutOpen} onOpenChange={setAboutOpen} />
      <LetteringWorkbench
        open={letteringOpen}
        onOpenChange={setLetteringOpen}
        pageId={page?.id ?? null}
        pages={pages}
        onPageChange={(id) => send(showPage, id as PageId)}
        onEditBase={(id, layerId) => {
          if (!project || page?.id !== id) return
          setOriginal(false)
          setReading(false)
          selectLayers([layerId])
          useKoharuStore.getState().setTool('draw')
          setLetteringNativePage({ pageId: id, projectName: project.name })
          setLetteringOpen(false)
        }}
      />
      <LetteringExportDialog
        open={letteringExportOpen}
        onOpenChange={setLetteringExportOpen}
        pageId={page?.id ?? null}
        selectedIds={exportable}
        total={pages.length}
      />
      <Dialog
        open={letteringBatchReport !== null}
        onOpenChange={(open) => !open && setLetteringBatchReport(null)}
      >
        {letteringBatchReport && (
          <DialogContent>
            <DialogHeader>
              <DialogTitle>{t('lettering.batchDirect')}</DialogTitle>
            </DialogHeader>
            <p>
              {t('lettering.batchReport', {
                applied: letteringBatchReport.applied,
                failed: letteringBatchReport.failed,
              })}
            </p>
            {letteringBatchReport.failed > 0 && (
              <ul className='max-h-56 overflow-y-auto text-sm'>
                {letteringBatchReport.pages
                  .filter(({ status }) => status === 'failed')
                  .map((item, index) => (
                    <li key={index}>
                      {item.fileName}: {item.error}
                    </li>
                  ))}
              </ul>
            )}
            <DialogFooter>
              <Button onClick={() => setLetteringBatchReport(null)}>{t('lettering.close')}</Button>
            </DialogFooter>
          </DialogContent>
        )}
      </Dialog>
      {exportOptions && (
        <ExportDialog
          options={exportOptions}
          open={exportOpen}
          onOpenChange={setExportOpen}
          onReplacing={askReplace}
        />
      )}
      {replacing && (
        <ReplaceDialog replacing={replacing} open={replaceOpen} onOpenChange={setReplaceOpen} />
      )}
    </>
  )
}

type LetteringBatchReport = {
  applied: number
  failed: number
  pages: { fileName: string; status: 'applied' | 'failed'; error?: string }[]
}

type ExportLabel = 'menu.export' | 'menu.exportSelected'

/** An export whose options its dialog asks for. */
type ExportOptions = {
  label: ExportLabel
  pages: PageId[] | null
  format: 'jpeg' | 'webp' | 'avif' | 'jxl' | 'cbz'
}

const imageNames = { png: 'PNG', jpeg: 'JPEG', webp: 'WebP', avif: 'AVIF', jxl: 'JPEG XL' } as const

/** An export a folder holding its files stopped, to run again into `destination`, replacing them. */
type Replacing = {
  label: ExportLabel
  pages: PageId[] | null
  format: ExportFormat
  destination: string
}

/** Runs an export under `label`, handing `onReplacing` one a folder holding its files stopped. */
function useExport(label: ExportLabel, onReplacing: (replacing: Replacing) => void) {
  return useCommand(
    ['export', label],
    async (pages: PageId[] | null, format: ExportFormat) => {
      const destination = await commands.export(pages, format, null)
      if (destination !== null) onReplacing({ label, pages, format, destination })
    },
    label,
  )
}

/** The formats the pages go out in, all of them when `pages` is null. JPEG, WebP, AVIF, JPEG XL,
 * and CBZ ask for their options first. One export runs at a time. */
function ExportMenu({
  label,
  pages,
  disabled,
  onOptions,
  onReplacing,
}: {
  label: ExportLabel
  pages: PageId[] | null
  disabled: boolean
  onOptions: (options: ExportOptions) => void
  onReplacing: (replacing: Replacing) => void
}) {
  const { t } = useTranslation()
  const { run, busy } = useExport(label, onReplacing)
  const exporting = useIsMutating({ mutationKey: ['export'] }) > 0
  const formats = [
    ['PNG', () => run(pages, { images: 'png' })],
    ['JPEG', () => onOptions({ label, pages, format: 'jpeg' })],
    ['WebP', () => onOptions({ label, pages, format: 'webp' })],
    ['AVIF', () => onOptions({ label, pages, format: 'avif' })],
    ['JPEG XL', () => onOptions({ label, pages, format: 'jxl' })],
    [
      'PSD',
      () =>
        run(pages, {
          psd: {
            background: t('psd.background'),
            cleanup: t('psd.cleanup'),
            outline: t('psd.outline'),
          },
        }),
    ],
    ['CBZ', () => onOptions({ label, pages, format: 'cbz' })],
    ['PDF', () => run(pages, 'pdf')],
  ] as const

  return (
    <MenubarSub>
      <MenubarSubTrigger disabled={disabled || exporting} aria-busy={busy}>
        {busy && <LoaderCircle className='animate-spin' aria-hidden='true' />}
        {t(label)}
      </MenubarSubTrigger>
      <MenubarSubContent>
        {formats.map(([name, choose]) => (
          <MenubarItem key={name} disabled={exporting} onClick={choose}>
            {name}…
          </MenubarItem>
        ))}
      </MenubarSubContent>
    </MenubarSub>
  )
}

/** An export's options before its destination, as Photoshop's Export As asks for them: a CBZ's
 * image format, and the quality of a format that loses some, where JPEG XL's 100 is lossless. They
 * stay as last set while the app runs. */
function ExportDialog({
  options,
  open,
  onOpenChange,
  onReplacing,
}: {
  options: ExportOptions
  open: boolean
  onOpenChange: (open: boolean) => void
  onReplacing: (replacing: Replacing) => void
}) {
  const { t } = useTranslation()
  const { run } = useExport(options.label, onReplacing)
  const [cbz, setCbz] = useState<keyof typeof imageNames>('png')
  const [quality, setQuality] = useState(90)
  const image = options.format === 'cbz' ? cbz : options.format
  const formats: Record<keyof typeof imageNames, ImageFormat> = {
    png: 'png',
    jpeg: { jpeg: { quality } },
    webp: { webp: { quality } },
    avif: { avif: { quality } },
    jxl: { jxl: { quality } },
  }
  const format = formats[image]

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className='sm:max-w-xs'>
        <DialogHeader>
          <DialogTitle>
            {t('export.title', {
              format: options.format === 'cbz' ? 'CBZ' : imageNames[options.format],
            })}
          </DialogTitle>
        </DialogHeader>
        <div className='grid grid-cols-[auto_minmax(0,1fr)] items-center gap-x-4 gap-y-3 text-[12px]'>
          {options.format === 'cbz' && (
            <>
              <span className='text-muted-foreground'>{t('export.imageFormat')}</span>
              <Choice
                value={cbz}
                choices={imageNames}
                label={t('export.imageFormat')}
                onChange={setCbz}
              />
            </>
          )}
          {image !== 'png' && (
            <>
              <span className='text-muted-foreground'>{t('export.quality')}</span>
              <div className='flex min-w-0 items-center gap-3'>
                <Slider
                  aria-label={t('export.quality')}
                  min={1}
                  max={100}
                  step={1}
                  value={quality}
                  onValueChange={setQuality}
                />
                <span className='w-6 shrink-0 text-right tabular-nums'>{quality}</span>
              </div>
            </>
          )}
        </div>
        <DialogFooter>
          <Button variant='outline' onClick={() => onOpenChange(false)}>
            {t('common.cancel')}
          </Button>
          <Button
            onClick={() => {
              onOpenChange(false)
              run(options.pages, options.format === 'cbz' ? { cbz: format } : { images: format })
            }}
          >
            {t('export.export')}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}

/** Asks before an export replaces the files a folder holds, as Lightroom's export asks what to do
 * with existing files. */
function ReplaceDialog({
  replacing,
  open,
  onOpenChange,
}: {
  replacing: Replacing
  open: boolean
  onOpenChange: (open: boolean) => void
}) {
  const { t } = useTranslation()
  const { run } = useCommand(['export', replacing.label], commands.export, replacing.label)

  return (
    <AlertDialog open={open} onOpenChange={onOpenChange}>
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>{t('export.replaceTitle')}</AlertDialogTitle>
          <AlertDialogDescription className='wrap-anywhere'>
            {t('export.replaceDescription', { folder: replacing.destination })}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
          <AlertDialogAction
            onClick={() => {
              onOpenChange(false)
              run(replacing.pages, replacing.format, replacing.destination)
            }}
          >
            {t('export.replace')}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  )
}

/** A shortcut's key as the user set it, named by what the user's layout types on it; the menu
 * mounts it as it opens, which reads the layout again. */
function KeyShortcut({ shortcut }: { shortcut: Shortcut }) {
  return <MenubarShortcut>{useKeyboard().label(shortcut)}</MenubarShortcut>
}

function MenubarTrigger({ className, ...props }: ComponentProps<typeof UiMenubarTrigger>) {
  return (
    <UiMenubarTrigger
      className={cn(
        'h-6 px-1.5 text-[11px] text-muted-foreground transition-colors hover:bg-primary/10 hover:text-muted-foreground aria-expanded:bg-primary/10 aria-expanded:text-muted-foreground',
        className,
      )}
      {...props}
    />
  )
}
