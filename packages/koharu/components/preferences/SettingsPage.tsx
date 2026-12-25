'use client'

import {
  ArrowLeft,
  Cpu,
  Gpu,
  Keyboard,
  KeyRound,
  Library,
  Monitor,
  Moon,
  Palette,
  Pencil,
  Sun,
  Type,
} from 'lucide-react'
import { useTheme } from 'next-themes'
import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'

import { Choice } from '@/components/controls/Choice'
import { ColorWell } from '@/components/controls/ColorWell'
import { GalleryPreferences } from '@/components/preferences/GalleryPreferences'
import { HardwarePreferences } from '@/components/preferences/HardwarePreferences'
import { KeyboardPreferences } from '@/components/preferences/KeyboardPreferences'
import { PipelinePreferences } from '@/components/preferences/PipelinePreferences'
import {
  NumberField,
  PreferencePage,
  PreferenceRow,
  PreferenceSection,
} from '@/components/preferences/PreferenceFields'
import { ProviderPreferences } from '@/components/preferences/ProviderPreferences'
import { TypesettingPreferences } from '@/components/preferences/TypesettingPreferences'
import { nativeNames } from '@/lib/i18n'
import {
  modelsKey,
  preferencesKey,
  queryClient,
  refresh,
  useEditPreferences,
  useModels,
  usePreferences,
} from '@/lib/queries'
import { uiZoomRange, useKoharuStore, type CanvasColor } from '@/lib/store'
import type { PetsConfig } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { ScrollArea } from '@koharu/ui/components/scroll-area'
import { Slider } from '@koharu/ui/components/slider'
import { Switch } from '@koharu/ui/components/switch'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@koharu/ui/components/tabs'
import { ToggleGroup, ToggleGroupItem } from '@koharu/ui/components/toggle-group'

const tabs = [
  ['appearance', Palette],
  ['canvas', Pencil],
  ['keyboard', Keyboard],
  ['hardware', Gpu],
  ['pipeline', Cpu],
  ['providers', KeyRound],
  ['typesetting', Type],
  ['gallery', Library],
] as const

export function SettingsPage() {
  const { t } = useTranslation()
  const setOpen = useKoharuStore((state) => state.setSettingsOpen)
  const tab = useKoharuStore((state) => state.settingsTab)
  const preferences = usePreferences().data
  const models = useModels().data ?? []
  const { edit, flush } = useEditPreferences()

  // What the file holds as the page opens, which a save under way would answer itself.
  useEffect(() => {
    void refresh(modelsKey)
    if (!queryClient.isMutating({ mutationKey: preferencesKey })) void refresh(preferencesKey)
  }, [])

  return (
    <Tabs
      defaultValue={tab}
      orientation='vertical'
      className='settings-page min-h-0 flex-1 gap-0 bg-[var(--surface-sidebar)] text-foreground'
    >
      <nav className='flex w-64 shrink-0 flex-col px-3 py-4'>
        <Button
          type='button'
          variant='ghost'
          className='mb-5 h-9 justify-start gap-2 rounded-lg px-2 text-[12px] text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground'
          onClick={() => {
            flush()
            setOpen(false)
          }}
        >
          <ArrowLeft className='size-4' /> {t('settings.backToEditor')}
        </Button>
        <p className='mb-2 px-2 text-[10px] font-semibold tracking-[0.14em] text-muted-foreground uppercase'>
          {t('settings.title')}
        </p>
        <TabsList className='w-full gap-1 bg-transparent p-0'>
          {tabs.map(([id, Icon]) => (
            <TabsTrigger
              key={id}
              value={id}
              className='h-10 flex-none gap-3 rounded-lg px-3 text-[12px] font-normal text-muted-foreground hover:bg-foreground/[0.06] data-active:bg-accent data-active:text-accent-foreground group-data-[variant=default]/tabs-list:data-active:shadow-none data-active:hover:bg-accent data-active:hover:text-accent-foreground dark:data-active:border-transparent dark:data-active:bg-accent dark:data-active:text-accent-foreground'
            >
              <Icon /> {t(`settings.tabs.${id}`)}
            </TabsTrigger>
          ))}
        </TabsList>
      </nav>
      <main className='relative z-10 flex min-w-0 flex-1 flex-col overflow-hidden rounded-tl-2xl bg-[var(--surface-canvas)] shadow-[var(--shadow-content)]'>
        <header className='flex h-14 shrink-0 items-center border-b border-border/80 px-8'>
          <h1 className='text-[13px] font-semibold tracking-[-0.02em]'>{t('settings.title')}</h1>
        </header>
        <ScrollArea className='min-h-0 flex-1'>
          <div className='mx-auto w-full max-w-4xl px-10 py-10'>
            <TabsContent value='appearance'>
              <AppearancePreferences>
                {preferences && (
                  <PetPreferences
                    value={preferences.pets}
                    onChange={(pets) => edit({ ...preferences, pets })}
                  />
                )}
              </AppearancePreferences>
            </TabsContent>
            <TabsContent value='canvas'>
              <CanvasPreferences />
            </TabsContent>
            <TabsContent value='keyboard'>
              <KeyboardPreferences />
            </TabsContent>
            <TabsContent value='hardware'>
              <HardwarePreferences />
            </TabsContent>
            <TabsContent value='pipeline'>
              {preferences ? (
                <PipelinePreferences
                  value={preferences.pipeline}
                  models={models}
                  onChange={(pipeline) => edit({ ...preferences, pipeline })}
                />
              ) : (
                <LoadingPreferences />
              )}
            </TabsContent>
            <TabsContent value='providers'>
              {preferences ? (
                <ProviderPreferences
                  value={preferences.providers}
                  onChange={(providers) => edit({ ...preferences, providers })}
                />
              ) : (
                <LoadingPreferences />
              )}
            </TabsContent>
            <TabsContent value='gallery'>
              <GalleryPreferences />
            </TabsContent>
            <TabsContent value='typesetting'>
              {preferences ? (
                <TypesettingPreferences
                  value={preferences.renderer}
                  onChange={(renderer) => edit({ ...preferences, renderer })}
                />
              ) : (
                <LoadingPreferences />
              )}
            </TabsContent>
          </div>
        </ScrollArea>
      </main>
    </Tabs>
  )
}

function AppearancePreferences({ children }: { children: React.ReactNode }) {
  const { theme, setTheme } = useTheme()
  const { t, i18n } = useTranslation()
  const themes = [
    ['light', Sun],
    ['dark', Moon],
    ['system', Monitor],
  ] as const

  return (
    <PreferencePage
      title={t('settings.appearance.title')}
      description={t('settings.appearance.description')}
    >
      <PreferenceSection title={t('settings.appearance.interface')}>
        <PreferenceRow
          title={t('settings.appearance.theme')}
          description={t('settings.appearance.themeDescription')}
        >
          <ToggleGroup
            value={theme ? [theme] : []}
            onValueChange={([next]) => next && setTheme(next)}
            aria-label={t('settings.appearance.theme')}
            className='grid w-full grid-cols-3 gap-0 rounded-xl border border-input bg-background p-0.5'
          >
            {themes.map(([value, Icon]) => (
              <ToggleGroupItem
                key={value}
                value={value}
                className='h-9 gap-1.5 text-[10px] text-muted-foreground aria-pressed:bg-primary aria-pressed:text-primary-foreground hover:aria-pressed:bg-primary/90'
              >
                <Icon className='size-3.5' /> {t(`settings.appearance.themes.${value}`)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </PreferenceRow>
        <PreferenceRow title={t('settings.appearance.language')}>
          <Choice
            value={i18n.language}
            choices={nativeNames}
            label={t('settings.appearance.language')}
            onChange={(language) => void i18n.changeLanguage(language)}
          />
        </PreferenceRow>
        <UiZoomPreference />
      </PreferenceSection>
      {children}
    </PreferencePage>
  )
}

/** The interface's zoom, set once the slider is let go: zooming moves the slider itself. */
function UiZoomPreference() {
  const { t } = useTranslation()
  const uiZoom = useKoharuStore((state) => state.uiZoom)
  const setUiZoom = useKoharuStore((state) => state.setUiZoom)
  const [dragged, setDragged] = useState<number | null>(null)
  const shown = dragged ?? uiZoom
  return (
    <PreferenceRow title={t('settings.appearance.uiZoom')}>
      <div className='flex items-center gap-3'>
        <Slider
          aria-label={t('settings.appearance.uiZoom')}
          {...uiZoomRange}
          value={shown}
          onValueChange={setDragged}
          onValueCommitted={(zoom) => {
            setDragged(null)
            setUiZoom(zoom)
          }}
        />
        <span className='w-8 shrink-0 text-right text-[11px] tabular-nums'>{shown}%</span>
      </div>
    </PreferenceRow>
  )
}

/** The pet on the desktop: whether she's out, which one, and how tall she stands. */
function PetPreferences({
  value,
  onChange,
}: {
  value: PetsConfig
  onChange: (value: PetsConfig) => void
}) {
  const { t } = useTranslation()
  const { enabled = true, pet = 'koharu', size } = value
  return (
    <PreferenceSection
      title={t('settings.appearance.pets.title')}
      description={t('settings.appearance.pets.description')}
    >
      <PreferenceRow title={t('settings.appearance.pets.enabled')}>
        <Switch
          aria-label={t('settings.appearance.pets.enabled')}
          checked={enabled}
          onCheckedChange={(enabled) => onChange({ ...value, enabled })}
        />
      </PreferenceRow>
      <PreferenceRow title={t('settings.appearance.pets.character')}>
        <Choice
          value={pet}
          choices={{
            koharu: t('settings.appearance.pets.koharu'),
            deepseek: t('settings.appearance.pets.deepseek'),
          }}
          label={t('settings.appearance.pets.character')}
          disabled={!enabled}
          onChange={(pet) => onChange({ ...value, pet })}
        />
      </PreferenceRow>
      <PreferenceRow title={t('settings.appearance.pets.size')}>
        <div className='flex items-center gap-3'>
          <Slider
            aria-label={t('settings.appearance.pets.size')}
            min={120}
            max={400}
            step={10}
            value={size}
            disabled={!enabled}
            onValueChange={(size) => onChange({ ...value, size })}
          />
          <span className='w-6 shrink-0 text-right text-[11px] tabular-nums'>{size}</span>
        </div>
      </PreferenceRow>
    </PreferenceSection>
  )
}

/** Photoshop's canvas colors, in its menu's order. */
const canvasColors: CanvasColor[] = [
  'default',
  'black',
  'darkGray',
  'mediumGray',
  'lightGray',
  'custom',
]

/** The canvas's settings: the color around the page, and its grid's spacing, Photoshop's Guides,
 * Grid & Slices preferences: a gridline's distance and its subdivisions; the View menu shows and
 * snaps to the grid. */
function CanvasPreferences() {
  const { t } = useTranslation()
  const grid = useKoharuStore((state) => state.grid)
  const setGrid = useKoharuStore((state) => state.setGrid)
  const canvasColor = useKoharuStore((state) => state.canvasColor)
  const setCanvasColor = useKoharuStore((state) => state.setCanvasColor)
  const customCanvasColor = useKoharuStore((state) => state.customCanvasColor)
  const setCustomCanvasColor = useKoharuStore((state) => state.setCustomCanvasColor)
  const colors = Object.fromEntries(
    canvasColors.map((color) => [color, t(`settings.canvas.colors.${color}`)]),
  ) as Record<CanvasColor, string>

  return (
    <PreferencePage
      title={t('settings.canvas.title')}
      description={t('settings.canvas.description')}
    >
      {/* Photoshop's canvas color, which its menu on the area around the image picks. */}
      <PreferenceSection
        title={t('settings.canvas.background')}
        description={t('settings.canvas.backgroundDescription')}
      >
        <PreferenceRow title={t('settings.canvas.color')}>
          <div className='flex items-center gap-2'>
            <Choice
              value={canvasColor}
              choices={colors}
              label={t('settings.canvas.color')}
              onChange={setCanvasColor}
            />
            {canvasColor === 'custom' && (
              <ColorWell
                label={t('settings.canvas.customColor')}
                value={customCanvasColor}
                onChange={setCustomCanvasColor}
              />
            )}
          </div>
        </PreferenceRow>
      </PreferenceSection>
      <PreferenceSection
        title={t('settings.canvas.grid')}
        description={t('settings.canvas.gridDescription')}
      >
        <PreferenceRow
          title={t('settings.canvas.spacing')}
          description={t('settings.canvas.spacingDescription')}
          align='start'
        >
          <div className='grid grid-cols-2 gap-2'>
            <NumberField
              label={t('settings.canvas.gridlineEvery')}
              value={grid.every}
              min={1}
              max={10000}
              step={1}
              integer
              onChange={(every) => every !== null && setGrid({ every })}
            />
            <NumberField
              label={t('settings.canvas.subdivisions')}
              value={grid.subdivisions}
              min={1}
              max={100}
              step={1}
              integer
              onChange={(subdivisions) => subdivisions !== null && setGrid({ subdivisions })}
            />
          </div>
        </PreferenceRow>
      </PreferenceSection>
    </PreferencePage>
  )
}

function LoadingPreferences() {
  const { t } = useTranslation()
  return <p className='py-10 text-[12px] text-muted-foreground'>{t('settings.loading')}</p>
}
