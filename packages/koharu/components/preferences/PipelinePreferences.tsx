'use client'

import { ChevronDown, ChevronRight } from 'lucide-react'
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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@koharu/ui/components/select'
import { Switch } from '@koharu/ui/components/switch'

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
  switch (model.model) {
    case 'koharu-layout-rfdetr-seg-2xl':
      return (
        <div className='grid gap-3'>
          <div className='grid grid-cols-3 gap-2'>
            <NumberField
              label={t('settings.pipeline.options.textThreshold')}
              value={model.text_threshold ?? null}
              min={0}
              max={1}
              step={0.05}
              onChange={(text_threshold) => onChange({ ...model, text_threshold })}
            />
            <NumberField
              label={t('settings.pipeline.options.bubbleThreshold')}
              value={model.bubble_threshold ?? null}
              min={0}
              max={1}
              step={0.05}
              onChange={(bubble_threshold) => onChange({ ...model, bubble_threshold })}
            />
            <NumberField
              label={t('settings.pipeline.options.panelThreshold')}
              value={model.panel_threshold ?? null}
              min={0}
              max={1}
              step={0.05}
              onChange={(panel_threshold) => onChange({ ...model, panel_threshold })}
            />
          </div>
          <div className='flex items-center justify-between gap-3'>
            <div className='min-w-0'>
              <p className='text-[10px] text-muted-foreground'>
                {t('settings.pipeline.options.mangaReadingOrder')}
              </p>
              <p className='mt-0.5 text-[10px] leading-4 text-muted-foreground'>
                {t('settings.pipeline.options.mangaReadingOrderDescription')}
              </p>
            </div>
            <Switch
              aria-label={t('settings.pipeline.options.mangaReadingOrder')}
              checked={model.reading_order !== 'document'}
              onCheckedChange={(manga) =>
                onChange({ ...model, reading_order: manga ? 'manga' : 'document' })
              }
            />
          </div>
        </div>
      )
    case 'flux2-klein':
      return (
        <TextField
          label={t('settings.pipeline.options.prompt')}
          value={model.prompt ?? 'Remove the text and reconstruct the background.'}
          onChange={(prompt) => onChange({ ...model, prompt })}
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
    </>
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
