'use client'

import { ChevronDown, ChevronRight, Trash2 } from 'lucide-react'
import { type ReactNode, useEffect, useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'

import { Choice } from '@/components/controls/Choice'
import { ModelPicker } from '@/components/controls/ModelPicker'
import {
  NumberField,
  PreferencePage,
  PreferenceRow,
  PreferenceSection,
} from '@/components/preferences/PreferenceFields'
import { detectors, inpainters, modelName, REASONING, recognizers, vendorOf } from '@/lib/models'
import { languageNames } from '@/lib/translation'
import { vendorName } from '@/lib/vendors'
import type {
  Detector,
  Inpainter,
  Model,
  PipelineConfig,
  Recognizer,
  TranslatorConfig,
} from '@koharu/ipc/protocol'
import { Badge } from '@koharu/ui/components/badge'
import { Button } from '@koharu/ui/components/button'
import {
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
} from '@koharu/ui/components/collapsible'
import { Input } from '@koharu/ui/components/input'
import { Popover, PopoverContent, PopoverTrigger } from '@koharu/ui/components/popover'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@koharu/ui/components/select'
import { Switch } from '@koharu/ui/components/switch'
import { Textarea } from '@koharu/ui/components/textarea'

type StageName = 'detect' | 'recognize' | 'inpaint' | 'translate'

/** The `[pipeline]` stages in the order they run, a section each with its model first: the
 * detector with whether it keeps onomatopoeia, style detection, and its mask dilation and lettering
 * thresholds under Advanced, the recognizer, the inpainter with its prompt, and the translator with
 * its options. */
export function PipelinePreferences({
  value,
  models,
  onChange,
}: {
  value: PipelineConfig
  models: Model[]
  onChange: (value: PipelineConfig) => void
}) {
  const { t } = useTranslation()
  const detector = value.detector ?? {}
  const inpainter = value.inpainter ?? {}
  const translator = value.translator ?? {}

  return (
    <PreferencePage
      title={t('settings.pipeline.title')}
      description={t('settings.pipeline.description')}
    >
      <Stage
        stage='detect'
        model={
          <ModelSelect
            stage='detect'
            value={detector.model ?? 'koharu-layout-highres'}
            names={detectors}
            onChange={(model) => onChange({ ...value, detector: { ...detector, model } })}
          />
        }
      >
        <PreferenceRow
          title={t('settings.pipeline.options.onomatopoeia')}
          description={t('settings.pipeline.options.onomatopoeiaDescription')}
        >
          <Switch
            aria-label={t('settings.pipeline.options.onomatopoeia')}
            checked={detector.onomatopoeia ?? false}
            onCheckedChange={(onomatopoeia) =>
              onChange({ ...value, detector: { ...detector, onomatopoeia } })
            }
          />
        </PreferenceRow>
        <PreferenceRow
          title={t('settings.pipeline.options.style')}
          description={t('settings.pipeline.options.styleDescription')}
        >
          <Switch
            aria-label={t('settings.pipeline.options.style')}
            checked={detector.style ?? false}
            onCheckedChange={(style) => onChange({ ...value, detector: { ...detector, style } })}
          />
        </PreferenceRow>
        <Collapsible>
          <CollapsibleTrigger className='group flex w-full items-center gap-1.5 py-3.5 text-[12px] font-medium text-muted-foreground transition-colors outline-none hover:text-foreground focus-visible:text-foreground'>
            <ChevronRight className='size-3.5 shrink-0 transition-transform group-data-[panel-open]:rotate-90' />
            {t('settings.pipeline.advanced')}
          </CollapsibleTrigger>
          <CollapsibleContent className='divide-y divide-border border-t border-border'>
            <PreferenceRow
              title={t('settings.pipeline.options.dilation')}
              description={t('settings.pipeline.options.dilationDescription')}
            >
              {/* As wide as a threshold, which it sits over. */}
              <div className='grid grid-cols-2 gap-2'>
                <NumberField
                  label={t('settings.pipeline.options.dilationPixels')}
                  value={detector.dilation ?? null}
                  min={0}
                  max={255}
                  step={1}
                  integer
                  placeholder={t('model.default')}
                  onChange={(dilation) =>
                    onChange({ ...value, detector: { ...detector, dilation } })
                  }
                />
              </div>
            </PreferenceRow>
            <PreferenceRow title={t('settings.pipeline.thresholds')} align='start'>
              <div className='grid grid-cols-2 gap-2'>
                {(['text', 'onomatopoeia'] as const).map((kind) => (
                  <NumberField
                    key={kind}
                    label={t(`settings.pipeline.options.${kind}Threshold`)}
                    value={detector.thresholds?.[kind] ?? null}
                    min={0}
                    max={1}
                    step={0.05}
                    placeholder={t('model.default')}
                    onChange={(next) =>
                      onChange({
                        ...value,
                        detector: {
                          ...detector,
                          thresholds: { ...detector.thresholds, [kind]: next },
                        },
                      })
                    }
                  />
                ))}
              </div>
            </PreferenceRow>
          </CollapsibleContent>
        </Collapsible>
      </Stage>
      <Stage
        stage='recognize'
        model={
          <ModelSelect
            stage='recognize'
            value={value.recognizer?.model ?? 'hayai-ocr'}
            names={recognizers}
            onChange={(model: Recognizer) => onChange({ ...value, recognizer: { model } })}
          />
        }
      />
      <Stage
        stage='inpaint'
        model={
          <ModelSelect
            stage='inpaint'
            value={inpainter.model ?? 'lama'}
            names={inpainters}
            onChange={(model: Inpainter) =>
              onChange({ ...value, inpainter: { ...inpainter, model } })
            }
          />
        }
      >
        <PreferenceRow
          title={t('settings.pipeline.options.prompt')}
          description={t('settings.pipeline.options.promptDescription')}
          align='start'
        >
          <TextBox
            label={t('settings.pipeline.options.prompt')}
            value={inpainter.prompt ?? ''}
            onChange={(prompt) => onChange({ ...value, inpainter: { ...inpainter, prompt } })}
          />
        </PreferenceRow>
      </Stage>
      <Stage
        stage='translate'
        model={
          <TranslatorModel
            value={translator.model ?? ''}
            models={models}
            label={t('settings.pipeline.modelLabel', {
              stage: t('settings.pipeline.stages.translate.title'),
            })}
            onChange={(model) => onChange({ ...value, translator: { ...translator, model } })}
          />
        }
      >
        <TranslatorOptions
          value={translator}
          onChange={(next) => onChange({ ...value, translator: next })}
        />
      </Stage>
    </PreferencePage>
  )
}

/** A stage's section: what it does, its model, then its options. */
function Stage({
  stage,
  model,
  children,
}: {
  stage: StageName
  model: ReactNode
  children?: ReactNode
}) {
  const { t } = useTranslation()
  return (
    <PreferenceSection
      title={t(`settings.pipeline.stages.${stage}.title`)}
      description={t(`settings.pipeline.stages.${stage}.description`)}
    >
      <PreferenceRow title={t('settings.pipeline.model')}>{model}</PreferenceRow>
      {children}
    </PreferenceSection>
  )
}

function ModelSelect<Model extends Detector | Recognizer | Inpainter>({
  stage,
  value,
  names,
  onChange,
}: {
  stage: Exclude<StageName, 'translate'>
  value: Model
  names: Record<Model, string>
  onChange: (model: Model) => void
}) {
  const { t } = useTranslation()
  return (
    <Choice
      value={value}
      choices={names}
      label={t('settings.pipeline.modelLabel', {
        stage: t(`settings.pipeline.stages.${stage}.title`),
      })}
      onChange={onChange}
    />
  )
}

/** The translator's model, any provider's, labelled with where it runs. */
function TranslatorModel({
  value,
  models,
  label,
  onChange,
}: {
  value: string
  models: Model[]
  label: string
  onChange: (model: string) => void
}) {
  const { t } = useTranslation()
  const [open, setOpen] = useState(false)
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger
        type='button'
        aria-label={label}
        className='flex min-h-8 w-full min-w-0 items-center justify-between gap-2 rounded-lg border border-input bg-transparent px-2.5 py-1 text-[11px] transition-colors outline-none hover:bg-foreground/[0.03] focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50'
      >
        <span className='flex min-w-0 flex-1 items-center gap-2 text-left'>
          {value && (
            <Badge variant='outline' className='shrink-0 px-1.5 py-0 text-[9px] font-medium'>
              {vendorName(vendorOf(value), t)}
            </Badge>
          )}
          <span className='min-w-0 wrap-anywhere'>
            {modelName(models, value) || t('inference.noModel')}
          </span>
        </span>
        <ChevronDown className='size-3.5 shrink-0 text-muted-foreground' />
      </PopoverTrigger>
      <PopoverContent
        align='start'
        sideOffset={4}
        className='w-(--anchor-width) min-w-64 gap-0 overflow-hidden p-1'
      >
        <ModelPicker
          value={value}
          models={models}
          onSelect={(reference) => {
            onChange(reference)
            setOpen(false)
          }}
        />
      </PopoverContent>
    </Popover>
  )
}

/** The translator's options under `[pipeline.translator]`, as rows of its section: whether the
 * model sees each page, how much it reasons, the target language, and the user's instructions,
 * which Koharu adds to its own fixed system prompt. */
function TranslatorOptions({
  value,
  onChange,
}: {
  value: TranslatorConfig
  onChange: (value: TranslatorConfig) => void
}) {
  const { t, i18n } = useTranslation()
  const languageChoices = useMemo(() => languageNames(i18n.language), [i18n.language])
  const reasoning = value.reasoning ?? 'default'

  return (
    <>
      <PreferenceRow
        title={t('settings.pipeline.translator.vision')}
        description={t('settings.pipeline.translator.visionDescription')}
      >
        <Switch
          aria-label={t('settings.pipeline.translator.vision')}
          checked={value.vision ?? false}
          onCheckedChange={(vision) => onChange({ ...value, vision })}
        />
      </PreferenceRow>
      <PreferenceRow
        title={t('settings.pipeline.translator.reasoning')}
        description={t('settings.pipeline.translator.reasoningDescription')}
      >
        <Choice
          value={reasoning}
          choices={Object.fromEntries([
            ['default', t('inference.providerDefault')],
            ...REASONING.map((level) => [level, t(`reasoning.${level}`)]),
          ])}
          label={t('settings.pipeline.translator.reasoning')}
          onChange={(level) =>
            onChange({ ...value, reasoning: level === 'default' ? null : level })
          }
        />
      </PreferenceRow>
      <PreferenceRow
        title={t('model.targetLanguage')}
        description={t('settings.pipeline.translator.targetLanguageDescription')}
      >
        <Choice
          value={value.target ?? 'en'}
          choices={languageChoices}
          label={t('model.targetLanguage')}
          onChange={(target) => onChange({ ...value, target })}
        />
      </PreferenceRow>
      <PreferenceRow
        title={t('settings.pipeline.translator.instructions')}
        description={t('settings.pipeline.translator.instructionsDescription')}
        align='start'
      >
        <TextBox
          label={t('settings.pipeline.translator.instructions')}
          value={value.instructions ?? ''}
          onChange={(instructions) => onChange({ ...value, instructions })}
        />
      </PreferenceRow>
      <InstructionPresets value={value} onChange={onChange} />
    </>
  )
}

/** The translator's saved instruction sets: the current instructions saved under a name, and a
 * list of the saved ones to load or delete. */
function InstructionPresets({
  value,
  onChange,
}: {
  value: TranslatorConfig
  onChange: (value: TranslatorConfig) => void
}) {
  const { t } = useTranslation()
  const [name, setName] = useState('')
  const presets = value.instruction_presets ?? []
  // The saved set whose instructions are the current ones, which deleting removes.
  const selected =
    presets.find((preset) => preset.instructions === (value.instructions ?? ''))?.name ?? ''

  const save = () => {
    const next = name.trim()
    if (!next) return
    const preset = { name: next, instructions: value.instructions ?? '' }
    const index = presets.findIndex((candidate) => candidate.name === next)
    const instruction_presets = [...presets]
    if (index >= 0) instruction_presets[index] = preset
    else instruction_presets.push(preset)
    onChange({ ...value, instruction_presets })
  }

  const load = (next: string) => {
    const preset = presets.find((candidate) => candidate.name === next)
    if (!preset) return
    setName(preset.name)
    onChange({ ...value, instructions: preset.instructions })
  }

  const remove = () => {
    if (!selected) return
    onChange({
      ...value,
      instruction_presets: presets.filter((preset) => preset.name !== selected),
    })
    setName('')
  }

  return (
    <PreferenceRow
      title={t('settings.pipeline.translator.savedPresets')}
      description={t('settings.pipeline.translator.presetsDescription')}
      align='start'
    >
      <div className='grid gap-2'>
        <div className='flex gap-2'>
          <Input
            value={name}
            aria-label={t('settings.pipeline.translator.presetName')}
            placeholder={t('settings.pipeline.translator.presetNamePlaceholder')}
            className='h-8 min-w-0 flex-1 text-[12px]'
            onChange={(event) => setName(event.currentTarget.value)}
          />
          <Button
            type='button'
            variant='outline'
            size='sm'
            className='h-8'
            disabled={!name.trim()}
            onClick={save}
          >
            {t('settings.pipeline.translator.savePreset')}
          </Button>
        </div>
        <div className='flex gap-2'>
          <Select
            value={selected || null}
            items={Object.fromEntries(presets.map((preset) => [preset.name, preset.name]))}
            onValueChange={(next) => next && load(next)}
          >
            <SelectTrigger
              aria-label={t('settings.pipeline.translator.savedPresets')}
              className='h-8 min-w-0 flex-1 text-[11px]'
              disabled={presets.length === 0}
            >
              <SelectValue
                placeholder={
                  presets.length === 0
                    ? t('settings.pipeline.translator.noPresets')
                    : t('settings.pipeline.translator.savedPresets')
                }
              />
            </SelectTrigger>
            <SelectContent>
              {presets.map((preset) => (
                <SelectItem key={preset.name} value={preset.name}>
                  {preset.name}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
          <Button
            type='button'
            variant='ghost'
            size='icon-sm'
            aria-label={t('settings.pipeline.translator.deletePreset')}
            title={t('settings.pipeline.translator.deletePreset')}
            className='shrink-0 text-muted-foreground hover:bg-destructive/10 hover:text-destructive'
            disabled={!selected}
            onClick={remove}
          >
            <Trash2 className='size-3.5' />
          </Button>
        </div>
      </div>
    </PreferenceRow>
  )
}

/** A text box that holds what's typed itself. The preferences show an edit a tick later, and a box
 * waiting for them would put the older text back after each keystroke, ending the input method's
 * composition. */
function TextBox({
  label,
  value,
  onChange,
}: {
  label: string
  value: string
  onChange: (value: string) => void
}) {
  const [draft, setDraft] = useState(value)

  useEffect(() => {
    setDraft(value)
  }, [value])

  return (
    <Textarea
      aria-label={label}
      value={draft}
      className='min-h-28 resize-none text-[12px] leading-5'
      onChange={(event) => {
        setDraft(event.currentTarget.value)
        onChange(event.currentTarget.value)
      }}
    />
  )
}
