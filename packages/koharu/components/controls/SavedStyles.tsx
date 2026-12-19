'use client'

import { Bookmark, MoreHorizontal } from 'lucide-react'
import { useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'

import { deleteStyle, renameStyle, saveStyle, useSavedStyles } from '@/lib/savedStyles'
import type { TextStyle } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@koharu/ui/components/dropdown-menu'
import { Input } from '@koharu/ui/components/input'
import { Popover, PopoverContent, PopoverTrigger } from '@koharu/ui/components/popover'
import { ScrollArea } from '@koharu/ui/components/scroll-area'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

const field = 'h-6 min-w-0 flex-1 rounded-md px-1.5 py-0 text-[11px] md:text-[11px]'

/** The saved styles, each name in its own font: a click applies one, and its menu updates it from
 * the selected text, renames it, or deletes it. The line below saves the selected text's `style`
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
  const [name, setName] = useState('')
  const [renaming, setRenaming] = useState<string | null>(null)
  const naming = useRef<HTMLInputElement>(null)
  const renamed = useRef<HTMLInputElement>(null)
  const label = t('styles.saved')

  return (
    <Popover
      open={open}
      onOpenChange={(next) => {
        setOpen(next)
        setRenaming(null)
      }}
    >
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
      <PopoverContent aria-label={label} align='start' className='w-56 gap-0 p-0'>
        {styles.length === 0 ? (
          <p className='px-2.5 py-3 text-[11px] text-muted-foreground'>{t('styles.noneSaved')}</p>
        ) : (
          <ScrollArea viewportClassName='max-h-60'>
            <ul className='flex flex-col gap-px p-1'>
              {styles.map((saved) => (
                <li
                  key={saved.name}
                  className='group flex h-7 items-center gap-1 rounded-md pr-1 hover:bg-accent has-[:focus-visible]:bg-accent'
                >
                  {renaming === saved.name ? (
                    <Input
                      ref={renamed}
                      autoFocus
                      defaultValue={saved.name}
                      aria-label={t('styles.rename')}
                      className={field}
                      onFocus={(event) => event.currentTarget.select()}
                      onBlur={(event) => {
                        const next = event.currentTarget.value.trim()
                        if (next) renameStyle(saved.name, next)
                        setRenaming(null)
                      }}
                      onKeyDown={(event) => {
                        if (event.nativeEvent.isComposing) return
                        if (event.key === 'Enter') event.currentTarget.blur()
                        if (event.key !== 'Escape') return
                        // Only the renaming ends, not the list.
                        event.stopPropagation()
                        event.currentTarget.value = saved.name
                        event.currentTarget.blur()
                      }}
                    />
                  ) : (
                    <button
                      type='button'
                      className='h-full min-w-0 flex-1 truncate px-1.5 text-left text-[12px] outline-none'
                      style={{
                        fontFamily: saved.style.chars?.family
                          ? `${JSON.stringify(saved.style.chars.family)}, sans-serif`
                          : undefined,
                        fontWeight: saved.style.chars?.weight ?? undefined,
                        fontStyle: saved.style.chars?.italic ? 'italic' : undefined,
                      }}
                      onClick={() => {
                        onApply(saved.style)
                        setOpen(false)
                      }}
                    >
                      {saved.name}
                    </button>
                  )}
                  <DropdownMenu>
                    <DropdownMenuTrigger
                      render={
                        <Button
                          type='button'
                          variant='ghost'
                          size='icon-xs'
                          aria-label={t('navigator.actionsFor', { page: saved.name })}
                          className='size-5 shrink-0 rounded-md text-muted-foreground opacity-0 group-hover:opacity-100 focus-visible:opacity-100 aria-expanded:opacity-100'
                        />
                      }
                    >
                      <MoreHorizontal className='size-3' />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent
                      align='start'
                      className='w-auto min-w-20'
                      // To the name being changed, or back to its button, which goes with a
                      // deleted style, so then to the line below.
                      finalFocus={() =>
                        renamed.current ??
                        (useSavedStyles.getState().styles.some(({ name }) => name === saved.name) ||
                          naming.current)
                      }
                    >
                      <DropdownMenuItem onClick={() => saveStyle(saved.name, style)}>
                        {t('styles.updateFromText')}
                      </DropdownMenuItem>
                      <DropdownMenuItem onClick={() => setRenaming(saved.name)}>
                        {t('styles.rename')}
                      </DropdownMenuItem>
                      <DropdownMenuItem
                        variant='destructive'
                        onClick={() => deleteStyle(saved.name)}
                      >
                        {t('navigator.delete')}
                      </DropdownMenuItem>
                    </DropdownMenuContent>
                  </DropdownMenu>
                </li>
              ))}
            </ul>
          </ScrollArea>
        )}
        <form
          className='flex gap-1 border-t border-border/80 p-1.5'
          onSubmit={(event) => {
            event.preventDefault()
            if (!name.trim()) return
            saveStyle(name.trim(), style)
            setName('')
          }}
        >
          <Input
            ref={naming}
            value={name}
            aria-label={t('styles.nameStyle')}
            placeholder={t('styles.nameStyle')}
            className={field}
            onChange={(event) => setName(event.target.value)}
          />
          <Button type='submit' size='xs' className='h-6 text-[11px]' disabled={!name.trim()}>
            {t('styles.save')}
          </Button>
        </form>
      </PopoverContent>
    </Popover>
  )
}
