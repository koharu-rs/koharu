'use client'

import { Bookmark, MoreHorizontal, Plus } from 'lucide-react'
import { useRef, useState, type RefObject } from 'react'
import { useTranslation } from 'react-i18next'

import { usePicture } from '@/lib/picture'
import { useStyleSample } from '@/lib/queries'
import {
  deleteStyle,
  renameStyle,
  saveStyle,
  useSavedStyles,
  type SavedStyle,
} from '@/lib/savedStyles'
import type { CharStyle, TextStyle } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@koharu/ui/components/dropdown-menu'
import { Input } from '@koharu/ui/components/input'
import {
  Popover,
  PopoverContent,
  PopoverTitle,
  PopoverTrigger,
} from '@koharu/ui/components/popover'
import { ScrollArea } from '@koharu/ui/components/scroll-area'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'
import { cn } from '@koharu/ui/lib/utils'

const field = 'h-6 min-w-0 flex-1 rounded-md px-1.5 py-0 text-[11px] md:text-[11px]'

/** The saved styles, each with a sample of it, and a button that saves the selected text's `style`
 * under a name, in place of the style that has it. */
export function SavedStyles({
  style,
  onApply,
}: {
  style: TextStyle
  onApply: (style: TextStyle) => void
}) {
  const { t } = useTranslation()
  const styles = useSavedStyles((state) => state.styles)
  const [open, setOpen] = useState(false)
  const saving = useRef<HTMLButtonElement>(null)
  const label = t('styles.saved')

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <Tooltip>
        <TooltipTrigger
          render={
            <PopoverTrigger
              aria-label={label}
              className='grid size-6 shrink-0 place-items-center rounded-md border border-input bg-background text-muted-foreground outline-none hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-expanded:text-foreground'
            />
          }
        >
          <Bookmark className='size-3.5' />
        </TooltipTrigger>
        <TooltipContent>{label}</TooltipContent>
      </Tooltip>
      <PopoverContent align='start' className='w-68 gap-0 p-0' initialFocus={saving}>
        <PopoverTitle className='px-3 pt-2.5 pb-1 text-[11px] font-semibold'>{label}</PopoverTitle>
        {styles.length === 0 ? (
          <p className='px-3 pt-0.5 pb-2.5 text-[11px] text-muted-foreground'>
            {t('styles.noneSaved')}
          </p>
        ) : (
          <ScrollArea viewportClassName='max-h-72'>
            <ul className='flex flex-col gap-px px-1 pb-1'>
              {styles.map((saved) => (
                <SavedRow
                  key={saved.name}
                  saved={saved}
                  after={saving}
                  onApply={() => {
                    onApply(saved.style)
                    setOpen(false)
                  }}
                  onUpdate={() => saveStyle(saved.name, style)}
                />
              ))}
            </ul>
          </ScrollArea>
        )}
        <SaveLine button={saving} onSave={(name) => saveStyle(name, style)} />
      </PopoverContent>
    </Popover>
  )
}

/** The button that saves the selected text's style, which a field takes the place of for its name:
 * Enter saves it, and Escape or leaving it empty puts the button back. */
function SaveLine({
  button,
  onSave,
}: {
  button: RefObject<HTMLButtonElement | null>
  onSave: (name: string) => void
}) {
  const { t } = useTranslation()
  const [naming, setNaming] = useState(false)
  if (!naming)
    return (
      <div className='border-t border-border/80 p-1'>
        <Button
          ref={button}
          type='button'
          variant='ghost'
          size='sm'
          className='h-7 w-full justify-start gap-2 px-2 text-[11px] font-normal'
          onClick={() => setNaming(true)}
        >
          <Plus className='size-3.5 text-primary' />
          {t('styles.saveText')}
        </Button>
      </div>
    )
  return (
    <form
      className='flex gap-1 border-t border-border/80 p-1.5'
      onSubmit={(event) => {
        event.preventDefault()
        const name = String(new FormData(event.currentTarget).get('name')).trim()
        if (name) onSave(name)
        setNaming(false)
      }}
    >
      <Input
        name='name'
        autoFocus
        autoComplete='off'
        aria-label={t('styles.nameStyle')}
        placeholder={t('styles.nameStyle')}
        className={field}
        onKeyDown={(event) => {
          if (event.key !== 'Escape' || event.nativeEvent.isComposing) return
          // Only the naming ends, not the list.
          event.stopPropagation()
          setNaming(false)
        }}
      />
      <Button type='submit' size='xs' className='h-6 text-[11px]'>
        {t('styles.save')}
      </Button>
    </form>
  )
}

/** A saved style, with a sample of it, its name, and the values a glance asks for: a click applies
 * it, and its menu updates it from the selected text, renames it, or deletes it, which leaves the
 * focus to `after`. */
function SavedRow({
  saved: { name, style },
  after,
  onApply,
  onUpdate,
}: {
  saved: SavedStyle
  after: RefObject<HTMLButtonElement | null>
  onApply: () => void
  onUpdate: () => void
}) {
  const { t } = useTranslation()
  const [renaming, setRenaming] = useState(false)
  const rename = useRef<HTMLInputElement>(null)
  const { family, size, stroke, stroke_width } = style.chars ?? {}
  const values = [
    family,
    size ?? t('styles.keepsSize'),
    stroke && `${t('inspector.border')} ${stroke_width}`,
  ]
  const deleted = () => useSavedStyles.getState().styles.every((saved) => saved.name !== name)

  return (
    <li className='group flex h-11 items-center gap-1 rounded-md pr-1.5 hover:bg-accent has-[:focus-visible]:bg-accent'>
      <button
        type='button'
        aria-label={name}
        className={cn(
          'flex h-full min-w-0 items-center gap-2 pl-1.5 text-left outline-none',
          !renaming && 'flex-1',
        )}
        onClick={onApply}
      >
        <StyleSample style={style.chars ?? {}} />
        {!renaming && (
          <span className='grid min-w-0 gap-px'>
            <span className='truncate text-[12px] leading-4'>{name}</span>
            <span className='truncate text-[10px] leading-3.5 text-muted-foreground tabular-nums'>
              {values.filter(Boolean).join(' · ')}
            </span>
          </span>
        )}
      </button>
      {renaming && (
        <Input
          ref={rename}
          autoFocus
          defaultValue={name}
          aria-label={t('styles.rename')}
          className={field}
          onFocus={(event) => event.currentTarget.select()}
          onBlur={(event) => {
            const next = event.currentTarget.value.trim()
            if (next) renameStyle(name, next)
            setRenaming(false)
          }}
          onKeyDown={(event) => {
            if (event.nativeEvent.isComposing) return
            if (event.key === 'Enter') event.currentTarget.blur()
            if (event.key !== 'Escape') return
            // Only the renaming ends, not the list.
            event.stopPropagation()
            event.currentTarget.value = name
            event.currentTarget.blur()
          }}
        />
      )}
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button
              type='button'
              variant='ghost'
              size='icon-xs'
              aria-label={t('navigator.actionsFor', { page: name })}
              className='size-5 shrink-0 rounded-md text-muted-foreground opacity-0 group-hover:opacity-100 focus-visible:opacity-100 aria-expanded:opacity-100'
            />
          }
        >
          <MoreHorizontal className='size-3' />
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align='start'
          className='w-auto min-w-20'
          // To the name being changed, or back to its button, which a deleted style takes with it.
          finalFocus={() => rename.current ?? (deleted() ? after.current : true)}
        >
          <DropdownMenuItem onClick={onUpdate}>{t('styles.updateFromText')}</DropdownMenuItem>
          <DropdownMenuItem onClick={() => setRenaming(true)}>
            {t('styles.rename')}
          </DropdownMenuItem>
          <DropdownMenuItem variant='destructive' onClick={() => deleteStyle(name)}>
            {t('navigator.delete')}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </li>
  )
}

/** Letters in a style, drawn by the renderer, which has the fonts Koharu downloaded and draws a
 * border as the page does, on a tile their outermost colour stands out from. */
function StyleSample({ style }: { style: CharStyle }) {
  const url = usePicture(useStyleSample(style).data)
  const [red, green, blue] = style.stroke ?? style.fill ?? [0, 0, 0]
  const light = 0.2126 * red + 0.7152 * green + 0.0722 * blue > 0.6
  return (
    <span
      className={cn(
        'grid h-8 w-11 shrink-0 place-items-center overflow-hidden rounded-md',
        light ? 'bg-neutral-500' : 'bg-neutral-200',
      )}
    >
      {url && <img src={url} alt='' className='h-7 max-w-10 object-contain' />}
    </span>
  )
}
