'use client'

import { ChevronLeft, ChevronRight, Sparkles, Trash2, X } from 'lucide-react'
import { useState, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'

import { Choice } from '@/components/controls/Choice'
import { ContextBar } from '@/components/editor/ContextBar'
import { fillOf, variationsOf } from '@/lib/document'
import { inpainters } from '@/lib/models'
import { send, usePage, usePreferences, useSavePreferences } from '@/lib/queries'
import { chooseVariation, deleteVariation } from '@/lib/scene'
import { useKeyboard } from '@/lib/shortcuts'
import { useKoharuStore, type CanvasTool } from '@/lib/store'
import { commands, type Layer } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { Input } from '@koharu/ui/components/input'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

/** The tools whose area the bar follows. */
const TOOLS: CanvasTool[] = ['marquee', 'lasso', 'magic_wand']

/** Generative Fill for the area the marquee, the lasso, and the magic wand marked, in a bar below
 * it, as Photoshop's Contextual Task Bar offers it below a selection: the model it draws with,
 * what to draw there, Generate, the area's variations, and Deselect. The model is the fill's own,
 * saved as `[pipeline.inpainter] fill`, apart from the one that cleans pages; Generate fills the
 * area with it after the prompt, or with the inpainter's own prompt when it's empty. LaMa takes no
 * prompt, so with it the bar has none. */
export function FillBar() {
  const { t } = useTranslation()
  const area = useKoharuStore((state) => state.area)
  const tool = useKoharuStore((state) => state.tool)
  const page = usePage().data
  const preferences = usePreferences().data
  const save = useSavePreferences()
  const keyboard = useKeyboard()
  // Kept after Generate, to fill again with it, as Photoshop keeps it.
  const [prompt, setPrompt] = useState('')
  if (!area || !preferences || !TOOLS.includes(tool)) return null

  const pipeline = preferences.pipeline
  const model = pipeline.inpainter?.fill ?? 'flux3-klein'
  const prompted = model !== 'lama'
  const generate = () => send(commands.fill, (prompted && prompt.trim()) || null, model)
  const fill = page && fillOf(page.layers, area.key)
  return (
    <ContextBar bounds={area.bounds} aria-label={t('fill.title')}>
      <Choice
        size='sm'
        value={model}
        choices={inpainters}
        label={t('fill.model')}
        className='h-7'
        onChange={(fill) =>
          save.mutate({
            ...preferences,
            pipeline: { ...pipeline, inpainter: { ...pipeline.inpainter, fill } },
          })
        }
      />
      {prompted && (
        <Input
          value={prompt}
          aria-label={t('fill.prompt')}
          placeholder={t('fill.prompt')}
          className='h-7 w-60 text-[11px]'
          onChange={(event) => setPrompt(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === 'Enter' && !event.nativeEvent.isComposing) {
              event.preventDefault()
              generate()
            }
          }}
        />
      )}
      <Button type='button' size='sm' className='h-7 text-[11px]' onClick={generate}>
        <Sparkles />
        {t('fill.generate')}
      </Button>
      {fill && <Variations fill={fill} />}
      <IconButton
        label={t('fill.deselect')}
        shortcut={keyboard.label('deselect')}
        onClick={() => send(commands.deselect)}
      >
        <X className='size-3.5' />
      </IconButton>
    </ContextBar>
  )
}

/** A fill's variations, as Photoshop's Contextual Task Bar steps through a Generative Layer's: the
 * shown one, the topmost visible, of how many, the ones on either side, and Delete. */
function Variations({ fill }: { fill: Layer }) {
  const { t } = useTranslation()
  const variations = variationsOf(fill)
  const shown = variations.findLastIndex((variation) => variation.visible)
  const choose = (index: number) => send(chooseVariation, variations, variations[index].id)
  return (
    <div className='flex items-center'>
      <IconButton
        label={t('fill.previous')}
        disabled={shown <= 0}
        onClick={() => choose(shown - 1)}
      >
        <ChevronLeft className='size-3.5' />
      </IconButton>
      <span
        aria-label={t('fill.variation', { index: shown + 1, count: variations.length })}
        className='min-w-8 text-center text-[11px] tabular-nums'
      >
        {shown + 1}/{variations.length}
      </span>
      <IconButton
        label={t('fill.next')}
        disabled={shown === variations.length - 1}
        onClick={() => choose(shown + 1)}
      >
        <ChevronRight className='size-3.5' />
      </IconButton>
      <IconButton
        label={t('fill.deleteVariation')}
        disabled={shown < 0}
        onClick={() => send(deleteVariation, fill, variations, shown)}
      >
        <Trash2 className='size-3.5' />
      </IconButton>
    </div>
  )
}

function IconButton({
  label,
  shortcut,
  disabled,
  onClick,
  children,
}: {
  label: string
  shortcut?: string
  disabled?: boolean
  onClick: () => void
  children: ReactNode
}) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            type='button'
            variant='ghost'
            size='icon-sm'
            aria-label={label}
            disabled={disabled}
            className='text-muted-foreground hover:text-foreground'
            onClick={onClick}
          />
        }
      >
        {children}
      </TooltipTrigger>
      <TooltipContent side='bottom'>
        {label}
        {shortcut && <span className='ml-2 opacity-60'>{shortcut}</span>}
      </TooltipContent>
    </Tooltip>
  )
}
