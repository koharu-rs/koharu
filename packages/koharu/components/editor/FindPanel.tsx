'use client'

import { useMutation } from '@tanstack/react-query'
import {
  ArrowDown,
  ArrowUp,
  CaseSensitive,
  ChevronDown,
  ChevronRight,
  WholeWord,
  X,
} from 'lucide-react'
import { useEffect, useMemo, useRef, type ComponentProps, type ReactNode } from 'react'
import { useTranslation } from 'react-i18next'

import { FindResults } from '@/components/editor/FindResults'
import { beside, matches, reworded, useFind, type Way } from '@/lib/find'
import { queryClient, showPage, textsKey, useProject, useTexts } from '@/lib/queries'
import { replaceText } from '@/lib/scene'
import { useKoharuStore } from '@/lib/store'
import { commands, type PlainText } from '@koharu/ipc/protocol'
import { Button } from '@koharu/ui/components/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuGroup,
  DropdownMenuLabel,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@koharu/ui/components/dropdown-menu'
import { InputGroup, InputGroupTextarea } from '@koharu/ui/components/input-group'
import { toast } from '@koharu/ui/components/toast'
import { Toggle } from '@koharu/ui/components/toggle'
import { Tooltip, TooltipContent, TooltipTrigger } from '@koharu/ui/components/tooltip'

/** Before they're read. */
const none: PlainText[] = []

/** Find and Replace over every page's texts, as Clip Studio Paint's Story Editor searches a work,
 * what it finds listed below in place of Story's list. Enter goes to the next text found and
 * Shift+Enter to the one before, in reading order and around the end, from the text selected or the
 * page shown. Going to one shows its page, selects it, and brings it into view. It counts texts, not
 * each time one says it. Replace, shown by the arrow before the field, rewords the text it's at and
 * goes to the next, and All every one found in one undo step, leaving the locked ones, since the
 * scene refuses a whole edit that changes one. Escape closes it, leaving that text selected. */
export function FindPanel() {
  const { t } = useTranslation()
  const search = useFind()
  const { opened, find, replacing, replacement, matchCase, wholeWord } = search
  const { data: texts = none } = useTexts()
  const shown = useProject().data?.page ?? null
  const selected = useKoharuStore((state) => state.selectedLayers)
  const found = useMemo(() => matches(texts, search, shown), [texts, search, shown])
  const field = useRef<HTMLTextAreaElement>(null)
  useEffect(() => {
    field.current?.focus()
    field.current?.select()
  }, [opened])

  const go = useMutation({
    mutationFn: async ({ page, layer }: PlainText) => {
      if (page !== shown) await showPage(page)
      useKoharuStore.getState().selectLayers([layer])
      await commands.reveal(layer)
    },
  })
  // The text Find is at: the one it's going to, or the one selected.
  const at = texts.findIndex(({ layer }) =>
    go.isPending ? layer === go.variables.layer : selected.includes(layer),
  )
  const current = found.find((text) => text === texts[at])

  const next = (way: Way) => {
    // With none selected, it goes on from between the page shown and the one before.
    const from = at < 0 ? texts.findIndex(({ page }) => page === shown) - 0.5 : at
    return beside(texts, found, from, way)
  }
  const step = (way: Way) => {
    const text = next(way)
    if (text) go.mutate(text)
  }

  const replace = useMutation({
    mutationFn: (texts: PlainText[]) => replaceText(texts.map((text) => reworded(text, search))),
    // What it found is read again before it can replace again.
    onSettled: () => queryClient.refetchQueries({ queryKey: textsKey }),
  })
  const replaceOne = () => {
    if (!current || current.locked) return step('next')
    if (replace.isPending) return
    const following = next('next')
    replace.mutate([current], { onSuccess: () => following && go.mutate(following) })
  }
  const unlocked = found.filter(({ locked }) => !locked)
  const replaceAll = () => {
    const locked = found.length - unlocked.length
    replace.mutate(unlocked, {
      onSuccess: () =>
        toast.add({
          type: 'success',
          title: t('find.replaced', { count: unlocked.length }),
          description: locked > 0 ? t('find.locked', { count: locked }) : undefined,
        }),
    })
  }

  return (
    <>
      <search
        className='grid gap-1 border-b border-border/80 py-1.5 pr-1.5 pl-1'
        onKeyDown={(event) => {
          if (event.key === 'Escape' && !event.nativeEvent.isComposing)
            useFind.setState({ opened: 0 })
        }}
      >
        <div className='flex items-start gap-1'>
          <Action
            label={t('find.toggleReplace')}
            aria-expanded={replacing}
            onClick={() => useFind.setState({ replacing: !replacing })}
          >
            {replacing ? <ChevronDown /> : <ChevronRight />}
          </Action>
          <Field
            ref={field}
            label={t('menu.find')}
            value={find}
            onChange={(next) => useFind.setState({ find: next })}
            onEnter={step}
          >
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
          </Field>
          <Action label={t('find.close')} onClick={() => useFind.setState({ opened: 0 })}>
            <X />
          </Action>
        </div>
        {replacing && (
          <div className='flex items-start gap-1 pl-7'>
            <Field
              label={t('find.replaceWith')}
              value={replacement}
              onChange={(next) => useFind.setState({ replacement: next })}
              onEnter={replaceOne}
            />
            <Button
              type='button'
              variant='outline'
              size='xs'
              className='h-7 rounded-md text-[11px] font-normal'
              disabled={!current || current.locked || replace.isPending}
              onMouseDown={(event) => event.preventDefault()}
              onClick={replaceOne}
            >
              {t('find.replace')}
            </Button>
            <Button
              type='button'
              variant='outline'
              size='xs'
              aria-label={t('find.replaceAll')}
              className='h-7 rounded-md text-[11px] font-normal'
              disabled={unlocked.length === 0 || replace.isPending}
              onMouseDown={(event) => event.preventDefault()}
              onClick={replaceAll}
            >
              {t('find.all')}
            </Button>
          </div>
        )}
        <div className='flex h-6 items-center pl-8 text-[10px] text-muted-foreground'>
          <output className='shrink-0 tabular-nums'>
            {find === '' ? null : found.length === 0 ? (
              t('find.none')
            ) : (
              <>
                {current ? found.indexOf(current) + 1 : '–'} / {found.length}
              </>
            )}
          </output>
          <Scope />
          <Action
            label={t('find.previous')}
            disabled={found.length === 0}
            onClick={() => step('previous')}
          >
            <ArrowUp />
          </Action>
          <Action label={t('find.next')} disabled={found.length === 0} onClick={() => step('next')}>
            <ArrowDown />
          </Action>
        </div>
      </search>
      {find !== '' && (
        <FindResults texts={texts} found={found} current={current} onPick={go.mutate} />
      )}
    </>
  )
}

/** Which texts Find looks in, on which pages, named on one button whose menu picks them. */
function Scope() {
  const { t } = useTranslation()
  const within = useFind((state) => state.within)
  const everywhere = useFind((state) => state.everywhere)
  const texts = {
    both: t('find.both'),
    source: t('inspector.source'),
    lettering: t('inspector.translation'),
  }
  const pages = { all: t('find.allPages'), shown: t('find.thisPage') }
  const on = everywhere ? 'all' : 'shown'
  return (
    <DropdownMenu>
      <div className='flex min-w-0 flex-1 justify-end'>
        <DropdownMenuTrigger
          aria-label={t('find.scope')}
          className='flex h-6 min-w-0 items-center gap-0.5 rounded-md px-1.5 outline-none hover:bg-muted hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-expanded:bg-muted aria-expanded:text-foreground'
        >
          <span className='truncate'>{`${texts[within]} · ${pages[on]}`}</span>
          <ChevronDown className='size-3 shrink-0' />
        </DropdownMenuTrigger>
      </div>
      <DropdownMenuContent align='end' className='w-auto min-w-40'>
        <DropdownMenuGroup>
          <DropdownMenuLabel className='text-[10px]'>{t('find.within')}</DropdownMenuLabel>
          <DropdownMenuRadioGroup
            value={within}
            onValueChange={(next) => useFind.setState({ within: next as typeof within })}
          >
            {Object.entries(texts).map(([value, name]) => (
              <DropdownMenuRadioItem key={value} value={value}>
                {name}
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
        <DropdownMenuSeparator />
        <DropdownMenuGroup>
          <DropdownMenuLabel className='text-[10px]'>{t('find.pages')}</DropdownMenuLabel>
          <DropdownMenuRadioGroup
            value={on}
            onValueChange={(next) => useFind.setState({ everywhere: next === 'all' })}
          >
            {Object.entries(pages).map(([value, name]) => (
              <DropdownMenuRadioItem key={value} value={value}>
                {name}
              </DropdownMenuRadioItem>
            ))}
          </DropdownMenuRadioGroup>
        </DropdownMenuGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  )
}

/** A field of as many lines as its text has, which a paste can break: Enter acts, the other way with
 * Shift held, and Ctrl or Command with it breaks the line, as in VS Code's find box. `children` are
 * its options, at its end. */
function Field({
  label,
  children,
  onChange,
  onEnter,
  ...props
}: {
  label: string
  value: string
  children?: ReactNode
  onChange: (value: string) => void
  onEnter: (way: Way) => void
} & Pick<ComponentProps<'textarea'>, 'ref'>) {
  return (
    <InputGroup className='min-h-7 flex-1 items-start rounded-md bg-background'>
      <InputGroupTextarea
        {...props}
        rows={1}
        aria-label={label}
        placeholder={label}
        spellCheck={false}
        className='max-h-24 min-h-0 min-w-0 px-1.5 py-1 text-[12px] leading-[1.125rem] md:text-[12px]'
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== 'Enter' || event.nativeEvent.isComposing) return
          event.preventDefault()
          if (event.ctrlKey || event.metaKey) {
            const field = event.currentTarget
            field.setRangeText('\n', field.selectionStart, field.selectionEnd, 'end')
            onChange(field.value)
          } else onEnter(event.shiftKey ? 'previous' : 'next')
        }}
      />
      {children && <div className='flex shrink-0 gap-px p-0.5'>{children}</div>}
    </InputGroup>
  )
}

/** A button of the panel, which leaves the caret in the field. */
function Action({
  label,
  children,
  ...props
}: { label: string; children: ReactNode } & Pick<
  ComponentProps<typeof Button>,
  'disabled' | 'onClick' | 'aria-expanded'
>) {
  return (
    <Tooltip>
      <TooltipTrigger
        render={
          <Button
            type='button'
            variant='ghost'
            size='icon-xs'
            aria-label={label}
            className='my-0.5 size-6 shrink-0 rounded-md text-muted-foreground hover:text-foreground aria-expanded:bg-transparent'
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
            className='size-5.5 min-w-5.5 rounded-[calc(var(--radius-md)-3px)] px-0 text-muted-foreground data-[pressed]:bg-primary data-[pressed]:text-primary-foreground data-[pressed]:hover:bg-primary/90'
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
