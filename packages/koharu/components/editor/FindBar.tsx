'use client'

import { useMutation } from '@tanstack/react-query'
import {
  CaseSensitive,
  ChevronDown,
  ChevronUp,
  Replace,
  ReplaceAll,
  WholeWord,
  X,
} from 'lucide-react'
import { useEffect, useMemo, useRef, type ComponentProps, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'

import { Choice } from '@/components/controls/Choice'
import { matches, reworded, useFind } from '@/lib/find'
import { queryClient, textsKey, useProject, useTexts } from '@/lib/queries'
import { replaceText } from '@/lib/scene'
import { useKoharuStore } from '@/lib/store'
import { commands, type PlainText } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import { Textarea } from '@koharu/ui/components/textarea'
import { toast } from '@koharu/ui/components/toast'
import { Toggle } from '@koharu/ui/components/toggle'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'
import { cn } from '@koharu/ui/lib/utils'

/** Find and Replace over every page's texts, above Story's list, as Clip Studio Paint's Story Editor searches a
 * work: Enter goes to the next text found and Shift+Enter to the one before, in reading order and
 * around the end, from the text selected or the page shown. Going to one shows its page, selects
 * it, and brings it into view. It counts texts, not each time one says it, since the canvas shows
 * which text it is and not which of its words. Replace rewords the text it's at and goes to the
 * next, and Replace All every one found in one undo step, leaving the locked ones, since the scene
 * refuses a whole edit that changes one. Escape closes it, leaving that text selected. */
export function FindBar() {
  const { t } = useTranslation()
  const search = useFind()
  const { opened, find, replacement, within, everywhere, matchCase, wholeWord } = search
  const texts = useTexts().data
  const shown = useProject().data?.page ?? null
  const selected = useKoharuStore((state) => state.selectedLayers)
  const found = useMemo(() => matches(texts ?? [], search, shown), [texts, search, shown])
  const field = useRef<HTMLTextAreaElement>(null)
  useEffect(() => {
    field.current?.focus()
    field.current?.select()
  }, [opened])

  const go = useMutation({
    mutationFn: async ({ page, layer }: PlainText) => {
      const { selectPages, selectLayers } = useKoharuStore.getState()
      if (page !== shown) {
        selectPages([page])
        selectLayers([])
        await commands.show(page, null)
      }
      selectLayers([layer])
      await commands.reveal(layer)
    },
  })
  // While it goes to a text, that one; otherwise the one selected.
  const at = (texts ?? []).findIndex(({ layer }) =>
    go.isPending ? layer === go.variables.layer : selected.includes(layer),
  )
  const current = found.indexOf(at)

  const beside = (back: boolean) => {
    if (!texts) return undefined
    const from = at >= 0 ? at : texts.findIndex(({ page }) => page === shown) - 0.5
    const next = back
      ? (found.findLast((index) => index < from) ?? found.at(-1))
      : (found.find((index) => index > from) ?? found[0])
    return next === undefined ? undefined : texts[next]
  }
  const step = (back: boolean) => {
    const text = beside(back)
    if (text) go.mutate(text)
  }

  const replace = useMutation({
    mutationFn: (texts: PlainText[]) => replaceText(texts.map((text) => reworded(text, search))),
    // What it found is read again before it can replace again.
    onSettled: () => queryClient.refetchQueries({ queryKey: textsKey }),
  })
  const here = current < 0 ? undefined : texts?.[at]
  const replaceOne = () => {
    const next = beside(false)
    if (!here || here.locked) return step(false)
    if (!replace.isPending) replace.mutate([here], { onSuccess: () => next && go.mutate(next) })
  }
  const open = found.flatMap((index) => {
    const text = texts?.[index]
    return text && !text.locked ? [text] : []
  })
  const replaceAll = () =>
    replace.mutate(open, {
      onSuccess: () =>
        toast.add({
          type: 'success',
          title: t('find.replaced', { count: open.length }),
          description:
            found.length > open.length
              ? t('find.locked', { count: found.length - open.length })
              : undefined,
        }),
    })

  return (
    <search
      className='grid gap-1 border-b border-border/80 p-1.5'
      onKeyDown={(event) => {
        if (event.key === 'Escape' && !event.nativeEvent.isComposing)
          useFind.setState({ opened: 0 })
      }}
    >
      <div className='flex items-start gap-1'>
        <Field
          ref={field}
          label={t('menu.find')}
          value={find}
          onChange={(next) => useFind.setState({ find: next })}
          onEnter={step}
        />
        <output
          className={cn(
            'h-7 shrink-0 px-1 text-[10px] leading-7 text-muted-foreground tabular-nums',
            !find && 'invisible',
          )}
        >
          {found.length === 0
            ? t('find.none')
            : `${current < 0 ? '–' : current + 1} / ${found.length}`}
        </output>
        <Action label={t('find.previous')} disabled={found.length === 0} onClick={() => step(true)}>
          <ChevronUp />
        </Action>
        <Action label={t('find.next')} disabled={found.length === 0} onClick={() => step(false)}>
          <ChevronDown />
        </Action>
        <Action label={t('find.close')} onClick={() => useFind.setState({ opened: 0 })}>
          <X />
        </Action>
      </div>
      <div className='flex items-start gap-1'>
        <Field
          label={t('find.replaceWith')}
          value={replacement}
          onChange={(next) => useFind.setState({ replacement: next })}
          onEnter={replaceOne}
        />
        <Action
          label={t('find.replace')}
          disabled={!here || here.locked || replace.isPending}
          onClick={replaceOne}
        >
          <Replace />
        </Action>
        <Action
          label={t('find.replaceAll')}
          disabled={open.length === 0 || replace.isPending}
          onClick={replaceAll}
        >
          <ReplaceAll />
        </Action>
      </div>
      <div className='flex gap-1'>
        <Option
          label={t('find.matchCase')}
          pressed={matchCase}
          onPressedChange={(next) => useFind.setState({ matchCase: next })}
        >
          <CaseSensitive />
        </Option>
        <Option
          label={t('find.wholeWord')}
          pressed={wholeWord}
          onPressedChange={(next) => useFind.setState({ wholeWord: next })}
        >
          <WholeWord />
        </Option>
        <Choice
          size='sm'
          side='bottom'
          value={within}
          choices={{
            both: t('find.both'),
            source: t('inspector.source'),
            lettering: t('inspector.translation'),
          }}
          label={t('find.within')}
          className='min-w-0 flex-[5]'
          onChange={(next) => useFind.setState({ within: next })}
        />
        <Choice
          size='sm'
          side='bottom'
          value={everywhere ? 'all' : 'shown'}
          choices={{ all: t('find.allPages'), shown: t('find.thisPage') }}
          label={t('find.pages')}
          className='min-w-0 flex-[3]'
          onChange={(next) => useFind.setState({ everywhere: next === 'all' })}
        />
      </div>
    </search>
  )
}

/** A field of as many lines as its text has, which a paste can break: Enter acts, with Shift held
 * or not, and Ctrl or Command with it breaks the line, as in VS Code's find box. */
function Field({
  label,
  onChange,
  onEnter,
  ...props
}: {
  label: string
  value: string
  onChange: (value: string) => void
  onEnter: (shift: boolean) => void
} & Pick<ComponentProps<'textarea'>, 'ref'>) {
  return (
    <Textarea
      {...props}
      rows={1}
      aria-label={label}
      placeholder={label}
      spellCheck={false}
      className='max-h-24 min-h-7 min-w-0 flex-1 resize-none rounded-md bg-background px-1.5 py-1 text-[12px] leading-[1.125rem] md:text-[12px]'
      onChange={(event) => onChange(event.target.value)}
      onKeyDown={(event) => {
        if (event.key !== 'Enter' || event.nativeEvent.isComposing) return
        event.preventDefault()
        if (!event.ctrlKey && !event.metaKey) return onEnter(event.shiftKey)
        const field = event.currentTarget
        field.setRangeText('\n', field.selectionStart, field.selectionEnd, 'end')
        onChange(field.value)
      }}
    />
  )
}

/** A button of the bar, which leaves the caret in the field. */
function Action({
  label,
  children,
  ...props
}: { label: string; children: ReactNode } & Pick<
  ComponentProps<typeof Button>,
  'disabled' | 'onClick'
>) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            type='button'
            variant='ghost'
            size='icon-sm'
            aria-label={label}
            className='size-7 shrink-0 rounded-md text-muted-foreground hover:text-foreground'
            onMouseDown={(event) => event.preventDefault()}
            {...props}
          />
        }
      >
        {children}
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  )
}

/** A way of matching, on or off, which leaves the caret in the field. */
function Option({
  label,
  children,
  ...props
}: { label: string; children: ReactNode } & Pick<
  ComponentProps<typeof Toggle>,
  'pressed' | 'onPressedChange'
>) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Toggle
            size='sm'
            aria-label={label}
            className='size-6 min-w-6 shrink-0 rounded-md border border-input bg-background px-0 text-muted-foreground data-[pressed]:border-primary data-[pressed]:bg-primary data-[pressed]:text-primary-foreground data-[pressed]:hover:bg-primary/90'
            onMouseDown={(event) => event.preventDefault()}
            {...props}
          />
        }
      >
        {children}
      </TooltipTrigger>
      <TooltipContent>{label}</TooltipContent>
    </Tooltip>
  )
}
