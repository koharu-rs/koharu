import { useEffect, useId, useState, type ReactNode, type RefObject } from 'react'
import { useTranslation } from 'react-i18next'

import { useKoharuStore } from '@/lib/store'
import { Button } from '@koharu/ui/components/button'
import { Slider } from '@koharu/ui/components/slider'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

/** Cache the bytes with the query, but keep a browser URL only while a card is visible. */
export function CoverImage({
  bytes,
  fallback,
}: {
  bytes: ArrayBuffer | null | undefined
  fallback: ReactNode
}) {
  const [source, setSource] = useState<string | null>(null)
  useEffect(() => {
    if (!bytes?.byteLength) return
    const url = URL.createObjectURL(new Blob([bytes]))
    setSource(url)
    return () => URL.revokeObjectURL(url)
  }, [bytes])
  if (!bytes?.byteLength || !source) return fallback
  return (
    // A page rarely has the tile's 3:4 shape. Fill the tile from the top, as a shelf shows a
    // cover, rather than letterbox it.
    // eslint-disable-next-line @next/next/no-img-element
    <img
      src={source}
      alt=''
      decoding='async'
      className='size-full min-h-0 min-w-0 object-cover object-top'
      draggable={false}
    />
  )
}

const step = 10

/** The cover size the project grid and the gallery share, which the slider's keys and Ctrl+wheel
 * over `area`, the covers it sizes, also change. */
export function CoverZoom({ area }: { area: RefObject<HTMLElement | null> }) {
  const { t, i18n } = useTranslation()
  const zoom = useKoharuStore((state) => state.coverZoom)
  const setZoom = useKoharuStore((state) => state.setCoverZoom)

  useEffect(() => {
    const target = area.current
    if (!target) return
    // The zoom before it's snapped to the slider's steps, so a touchpad pinch's many small steps
    // add up.
    let exact: number | null = null
    const snapped = (zoom: number) => Math.round(zoom / step) * step
    const wheel = (event: WheelEvent) => {
      if (!(event.ctrlKey || event.metaKey) || !event.deltaY) return
      if (
        event.target instanceof Element &&
        event.target.closest('input,textarea,[contenteditable]')
      )
        return
      event.preventDefault()
      const { coverZoom, setCoverZoom } = useKoharuStore.getState()
      // As koharu-canvas's pan tool zooms: by the distance scrolled, a line counting as 100 px.
      const distance =
        event.deltaMode === WheelEvent.DOM_DELTA_LINE ? event.deltaY * 100 : event.deltaY
      if (exact === null || snapped(exact) !== coverZoom) exact = coverZoom
      exact = Math.min(200, Math.max(50, exact * Math.exp(-distance * 0.0015)))
      setCoverZoom(snapped(exact))
    }
    target.addEventListener('wheel', wheel, { passive: false })
    return () => target.removeEventListener('wheel', wheel)
  }, [area])

  const percent = new Intl.NumberFormat(i18n.language, { style: 'unit', unit: 'percent' })
  return (
    <SliderField
      label={t('start.coverSize')}
      resetLabel={t('start.resetCoverSize')}
      value={zoom}
      min={50}
      max={200}
      step={step}
      initial={100}
      format={(value) => percent.format(value)}
      onChange={setZoom}
    />
  )
}

/** A slider with its value beside it, which a click resets, as the start view sizes its covers
 * and its page. */
export function SliderField({
  label,
  resetLabel,
  value,
  min,
  max,
  step,
  initial,
  format,
  onChange,
}: {
  label: string
  resetLabel: string
  value: number
  min: number
  max: number
  step: number
  /** The value a click on the value goes back to. */
  initial: number
  /** The value as it's shown and read out. */
  format: (value: number) => string
  onChange: (value: number) => void
}) {
  const labelId = useId()
  const resetId = useId()
  return (
    <div className='flex h-[34px] shrink-0 items-center gap-1 rounded-lg border border-input bg-background p-0.5 ps-2.5'>
      <span hidden id={labelId}>
        {label}
      </span>
      <span hidden id={resetId}>
        {resetLabel}
      </span>
      <Slider
        aria-labelledby={labelId}
        min={min}
        max={max}
        step={step}
        // Base UI's default of 10 isn't a whole number of steps.
        largeStep={step * 4}
        value={value}
        getAriaValueText={(_, current) => format(current)}
        className='data-horizontal:w-[clamp(72px,7.5cqw,120px)]'
        onValueChange={onChange}
      />
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              type='button'
              size='sm'
              variant='ghost'
              className='grid h-7 place-items-center px-1.5 text-[11px] text-muted-foreground tabular-nums'
              // Named by the value it shows, which is what's read and said to it.
              aria-describedby={resetId}
              onClick={() => onChange(initial)}
            />
          }
        >
          {/* As wide as the widest value, so the slider doesn't move as the value grows. */}
          <span aria-hidden className='invisible col-start-1 row-start-1'>
            {format(max)}
          </span>
          <span className='col-start-1 row-start-1'>{format(value)}</span>
        </TooltipTrigger>
        <TooltipContent side='bottom'>{resetLabel}</TooltipContent>
      </Tooltip>
    </div>
  )
}
