'use client'

import { ChevronDown } from 'lucide-react'
import { useEffect, useId, useRef, useState, type PointerEvent, type ReactNode } from 'react'
import { flushSync } from 'react-dom'
import { useDebouncedCallback } from 'use-debounce'

import { menuItem, menuList } from '@/components/controls/barMenu'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from '@koharu/ui/components/dropdown-menu'
import { NumberField, NumberFieldGroup, NumberFieldInput } from '@koharu/ui/components/number-field'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'
import { clamp, cn } from '@koharu/ui/lib/utils'

/** A number typed in, picked from `presets` behind the arrow beside it, as Photoshop's options bar
 * sets a font size, dragged by its icon, as a label in Photoshop's panels is, or stepped with the
 * wheel while it has the focus; Shift steps ten times as far and Alt a tenth. A typed number applies
 * on Enter or on leaving the field, and one outside `min` to `max` goes back; a dragged one shows as
 * it moves and applies when it's let go, and Escape puts it back; one the wheel turns shows too, and
 * applies once the wheel rests. `auto` is a choice above the presets that the field shows by the
 * number it gives, in parentheses, as InDesign shows its auto leading, so it fits a narrow field in
 * any language, and that a drag or a step goes on from; by nothing where the selection doesn't share
 * one, which has no number to go on from. `className` restyles its field, as a member of a joined
 * cell draws no outline of its own. */
export function PresetField({
  name,
  icon,
  value,
  min,
  max,
  step,
  presets,
  label,
  menuLabel,
  auto,
  testId,
  className,
  onPreview,
  onCancel,
  onChange,
}: {
  name: string
  icon: ReactNode
  /** `null` when the selection doesn't share one. */
  value: number | null
  min: number
  max: number
  step: number
  presets: number[]
  label: string
  menuLabel: string
  auto?: {
    label: string
    value: number | null
    active: boolean
    available: boolean
    onPick: () => void
  }
  testId?: string
  className?: string
  /** A number while it's being chosen. */
  onPreview: (value: number) => void
  /** The number being chosen is dropped, and the one before stays. */
  onCancel: () => void
  onChange: (value: number) => void
}) {
  const id = useId()
  const field = useRef<HTMLDivElement>(null)
  const input = useRef<HTMLInputElement>(null)
  // What the field holds, nothing under Auto, and the number a drag or a step goes on from.
  const [shown, start] = auto?.active ? [null, auto.value] : [value, value]
  const [draft, setDraft] = useState<number | null>(shown)
  // While the icon is dragged, where the pointer took the last step, and the number it's at.
  const drag = useRef<{ x: number; to: number } | null>(null)

  useEffect(() => {
    setDraft(shown)
  }, [shown])

  const pick = (choice: string) => {
    if (choice === 'auto') {
      setDraft(null)
      auto?.onPick()
      return
    }
    const preset = Number(choice)
    setDraft(preset)
    onChange(preset)
  }

  const commit = (next: number | null) => {
    if (next !== null && next >= min && next <= max) onChange(next)
    else setDraft(shown)
  }
  // A run of the wheel's notches is one change, made to the texts selected as it ran, even if others
  // are by the time it rests.
  const rest = useDebouncedCallback((commit: () => void) => commit(), 360, { flushOnExit: true })
  /** Puts Auto's number in the field, for a step to go on from. */
  const seed = () => {
    if (draft === null) flushSync(() => setDraft(start))
  }
  // The drag goes by where the pointer is, not by Base UI's scrub area, which goes by how far it
  // moved: CEF gives that in the screen's pixels, twice as many at 200%.
  const grab = (event: PointerEvent<HTMLElement>) => {
    if (event.button !== 0 || start === null) return
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    rest.flush()
    // The field has the keys during a drag, so Escape comes to it even while the canvas types.
    input.current?.focus()
    drag.current = { x: event.clientX, to: start }
  }
  const pull = ({ clientX, shiftKey, altKey }: PointerEvent) => {
    if (!drag.current) return
    const { x, to } = drag.current
    const steps = Math.trunc(clientX - x)
    if (steps === 0) return
    const by = shiftKey ? step * 10 : altKey ? step / 10 : step
    const next = clamp(Math.round((to + steps * by) * 1000) / 1000, min, max)
    drag.current = { x: x + steps, to: next }
    setDraft(next)
    onPreview(next)
  }
  /** Ends a drag with nothing changed, the field giving the keys back. */
  const cancel = () => {
    drag.current = null
    input.current?.blur()
    setDraft(shown)
    onCancel()
  }
  /** Ends a drag, which as a click, or back where it began, changes nothing. */
  const release = () => {
    if (!drag.current) return
    const { to } = drag.current
    if (to === start) return cancel()
    drag.current = null
    input.current?.blur()
    commit(to)
  }

  return (
    <NumberField
      id={id}
      name={name}
      className='min-w-0'
      value={draft}
      min={min}
      max={max}
      step={step}
      smallStep={step / 10}
      largeStep={step * 10}
      allowWheelScrub
      onValueChange={(next, details) => {
        const { reason } = details
        // Where the texts don't share a number, there's none to step from.
        if (draft === null && (reason === 'wheel' || reason === 'keyboard')) return details.cancel()
        setDraft(next)
        if (next !== null && reason === 'wheel') onPreview(next)
      }}
      onValueCommitted={(next, { reason }) => {
        if (reason === 'wheel') return rest(() => commit(next))
        rest.cancel()
        commit(next)
      }}
    >
      <Tooltip>
        <TooltipTrigger
          render={
            <NumberFieldGroup
              ref={field}
              className={className}
              onWheelCapture={() => {
                if (document.activeElement === input.current) seed()
              }}
              onKeyDownCapture={({ key }) => {
                if (key === 'ArrowUp' || key === 'ArrowDown') seed()
                if (key === 'Escape' && drag.current) cancel()
              }}
            />
          }
        >
          <span
            aria-disabled={start === null}
            className='grid h-full w-3.5 shrink-0 cursor-ew-resize touch-none place-items-center pl-0.5 text-muted-foreground select-none hover:text-foreground aria-disabled:pointer-events-none aria-disabled:opacity-40 [&_svg]:size-3'
            onPointerDown={grab}
            onPointerMove={pull}
            onPointerUp={release}
            onPointerCancel={cancel}
          >
            {icon}
          </span>
          <NumberFieldInput
            ref={input}
            data-testid={testId}
            aria-label={label}
            placeholder={auto?.active && auto.value !== null ? `(${auto.value})` : undefined}
            className='px-1 text-left text-ellipsis'
          />
          <DropdownMenu>
            <DropdownMenuTrigger
              aria-label={menuLabel}
              className='grid h-full w-4 shrink-0 place-items-center border-l border-input text-muted-foreground outline-none hover:bg-muted hover:text-foreground focus-visible:bg-muted focus-visible:text-foreground'
            >
              <ChevronDown className='size-3' />
            </DropdownMenuTrigger>
            {/* Under the whole field and as wide, as a select's list opens, wider only for a
              label that needs it. */}
            <DropdownMenuContent anchor={field} align='start' className={menuList}>
              <DropdownMenuRadioGroup
                value={auto?.active ? 'auto' : String(value)}
                onValueChange={pick}
              >
                {auto?.available && (
                  <DropdownMenuRadioItem value='auto' className={menuItem}>
                    {auto.label}
                  </DropdownMenuRadioItem>
                )}
                {presets.map((preset) => (
                  <DropdownMenuRadioItem
                    key={preset}
                    value={String(preset)}
                    className={cn(menuItem, 'tabular-nums')}
                  >
                    {preset}
                  </DropdownMenuRadioItem>
                ))}
              </DropdownMenuRadioGroup>
            </DropdownMenuContent>
          </DropdownMenu>
        </TooltipTrigger>
        <TooltipContent>{label}</TooltipContent>
      </Tooltip>
    </NumberField>
  )
}
