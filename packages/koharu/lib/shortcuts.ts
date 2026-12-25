import { useQuery } from '@tanstack/react-query'
import { useHotkeys, type HotkeyCallback, type Options } from 'react-hotkeys-hook'

import { useKoharuStore } from '@/lib/store'
import { commands, type Tool } from '@koharu/ipc/protocol'

/** The editor's commands with a key, Photoshop's to begin with, which Settings → Keyboard changes.
 * A hotkey is react-hotkeys-hook's: `mod` is ⌘ on macOS and Ctrl elsewhere, a lowercase letter is
 * the one its key types in the user's layout, or on a US layout where that types no Latin letter,
 * such as Russian, and any other key is named by its `KeyboardEvent.code`: a digit is its key's
 * wherever the layout puts it, as Ctrl+0 is on AZERTY's unshifted 0, and a US punctuation key is
 * the key standing for it (see `useKeyboard`). */
export const commandKeys = {
  undo: 'mod+z',
  redo: 'mod+shift+z',
  /** The clipboard's image, as a new page. */
  paste: 'mod+v',
  selectAll: 'mod+a',
  /** Find, over every page's texts, as every editor's. */
  find: 'mod+f',
  /** Of the area the marquee, the lasso, and the magic wand marked. */
  deselect: 'mod+d',
  delete: 'Delete',
  /** Fit on Screen. */
  fit: 'mod+Digit0',
  /** Photoshop's View → 100%. */
  actualSize: 'mod+Digit1',
  /** Photoshop's Zoom In and Zoom Out, with Shift: the interface's zoom has its keys. */
  zoomIn: 'mod+shift+Equal',
  zoomOut: 'mod+shift+Minus',
  /** The whole interface's zoom, on a browser's keys. */
  uiZoomIn: 'mod+Equal',
  uiZoomOut: 'mod+Minus',
  /** Lightroom's Before and After. */
  original: 'Backslash',
  /** Photoshop's View → Rulers. */
  rulers: 'mod+r',
  /** Photoshop's View → Show → Grid. */
  grid: 'mod+Quote',
  /** Photoshop's View → Snap. */
  snap: 'mod+shift+Semicolon',
  /** Photoshop's Layers panel, which shows Story in its place when it's in front. */
  layers: 'F7',
  /** Photoshop's Bold and Italic, which fake what the font lacks. */
  bold: 'mod+shift+b',
  italic: 'mod+shift+i',
  /** Photoshop's type size a unit up and down, its > and <. */
  biggerType: 'mod+shift+Period',
  smallerType: 'mod+shift+Comma',
  /** Photoshop's paragraph alignment, its L, C, and R, top, middle, and bottom in a column. */
  alignStart: 'mod+shift+l',
  alignCenter: 'mod+shift+c',
  alignEnd: 'mod+shift+r',
  /** Photoshop's leading a step tighter and looser, its Alt+↑ and Alt+↓. */
  tighterLeading: 'alt+ArrowUp',
  looserLeading: 'alt+ArrowDown',
  /** Photoshop's tracking a step tighter and looser, its Alt+← and Alt+→. */
  tighterTracking: 'alt+ArrowLeft',
  looserTracking: 'alt+ArrowRight',
  /** Photoshop's [ and ], the brush a step smaller and larger. */
  smallerBrush: 'BracketLeft',
  biggerBrush: 'BracketRight',
} as const

/** Each tool's key, Photoshop's for its counterpart: the Move tool's V, the Direct Selection
 * tool's A, the Magic Wand's W, the Type tool's T, the Frame tool's K, the Brush's B, the Eraser's
 * E, the Eyedropper's I, the Remove tool's J, the Clone Stamp's S, the Hand's H, and Rotate View's
 * R. */
export const toolKeys: Record<Tool, string> = {
  select: 'v',
  direct_select: 'a',
  marquee: 'm',
  lasso: 'l',
  magic_wand: 'w',
  text: 't',
  block: 'k',
  draw: 'b',
  eraser: 'e',
  color_picker: 'i',
  remove: 'j',
  clone_stamp: 's',
  pan: 'h',
  rotate: 'r',
}

export type Command = keyof typeof commandKeys
/** What a key can be given to. */
export type Shortcut = Command | Tool
/** The keys a user gave in place of the defaults; none where another shortcut took it. */
export type Keys = Partial<Record<Shortcut, string | null>>

const defaults: Record<Shortcut, string> = { ...commandKeys, ...toolKeys }

/** `shortcut`'s key in `keys`, or its default. */
export function keyOf(keys: Keys, shortcut: Shortcut): string | null {
  return keys[shortcut] === undefined ? defaults[shortcut] : keys[shortcut]
}

/** Keys the editor keeps for itself: the Hand tool's Space, the nudging arrows, Backspace beside
 * Delete, and the keys that move through and press the window's controls. Escape ends a key's
 * recording. */
const reserved = [
  'Escape',
  'Tab',
  'Enter',
  'NumpadEnter',
  'Space',
  'Backspace',
  'ArrowLeft',
  'ArrowRight',
  'ArrowUp',
  'ArrowDown',
]

/** A hotkey's last key, when it's a letter as the layout types it. */
const letter = /(^|\+)[a-z]$/

const macOS = typeof navigator !== 'undefined' && navigator.userAgent.includes('Macintosh')

/** The modifiers in the order the platform writes them, macOS's ⌥⇧⌘ or Windows' Ctrl+Alt+Shift,
 * and their names, macOS's symbols, run together, or Windows' and Linux's, joined by `+`; and the
 * keys with a name of their own. */
const modifiers = macOS ? ['alt', 'shift', 'mod'] : ['mod', 'alt', 'shift']
const names: Record<string, string> = macOS
  ? { alt: '⌥', shift: '⇧', mod: '⌘', Delete: '⌫' }
  : { mod: 'Ctrl', alt: 'Alt', shift: 'Shift', Delete: 'Del' }

/** Alt's name as the platform writes it, for a notice that tells the user to hold it. */
export const altLabel = names.alt

/** What the keyboard focused, as `:focus-visible` tells when the focus arrives. Chromium makes a
 * button a click focused match it too once a key is pressed, before a shortcut hears the key. */
let keyboardFocused: EventTarget | null = null
if (typeof document !== 'undefined') {
  document.addEventListener(
    'focusin',
    ({ target }) => {
      keyboardFocused =
        target instanceof Element && target.matches(':focus-visible') ? target : null
    },
    true,
  )
}

/** Space goes to what the keyboard focused, such as a button, a check box, or a tab, so a shortcut
 * on Space leaves it that. A click's focus doesn't count, so Space still holds the Hand tool after a
 * click on a tool's button, as in Photoshop. */
export const pressesSpace = ({ target }: KeyboardEvent) => target === keyboardFocused

/** The shortcuts' keys as the user set them, read from and named in the user's layout, which a
 * US punctuation key's `KeyboardEvent.code` stands for: the key standing for it, and what that key
 * types. Windows apps take a shortcut's key by its virtual-key code, which a layout may give
 * another key, such as Spanish `º` for `\`, and the desktop says which; elsewhere the key keeps its
 * US place. A label reads the layout again as it shows, so it names the key that works after a
 * switch of layouts too. */
export function useKeyboard() {
  const { data } = useQuery({
    queryKey: ['keyboard'],
    queryFn: () => commands.getKeyboard(),
    staleTime: 0,
  })
  const keys = useKoharuStore((state) => state.shortcuts)
  // A hotkey's modifiers, and its last key.
  const split = (hotkey: string) => {
    const held = hotkey.split('+')
    const key = held.pop() ?? ''
    return [held, key] as const
  }
  return {
    hotkey: (shortcut: Shortcut) => keyOf(keys, shortcut),
    /** `hotkey` on the key standing for its last key. */
    place: (hotkey: string) => {
      const [held, code] = split(hotkey)
      return [...held, data?.[code]?.code ?? code].join('+')
    },
    /** `shortcut`'s key as a menu shows it, such as ⇧⌘Z or Ctrl+Shift+Z, its last key as the
     * layout types it; none without a key. */
    label: (shortcut: Shortcut) => {
      const hotkey = keyOf(keys, shortcut)
      if (hotkey === null) return undefined
      const [held, code] = split(hotkey)
      const key = data?.[code]?.label ?? names[code] ?? code.replace(/^(Key|Digit|Numpad)(?=.)/, '')
      return [
        ...modifiers
          .filter((modifier) => held.includes(modifier))
          .map((modifier) => names[modifier]),
        key.length === 1 ? key.toUpperCase() : key,
      ].join(macOS ? '' : '+')
    },
    /** The hotkey `event` presses, or none for a modifier alone or a key the editor keeps. A
     * letter is what the layout types, but with Alt, which types another character on macOS. */
    read: (event: KeyboardEvent) => {
      if (
        ['Shift', 'Control', 'Alt', 'AltGraph', 'Meta', 'OS'].includes(event.key) ||
        reserved.includes(event.code) ||
        // A shortcut takes ⌘ on macOS and Ctrl elsewhere, not the other.
        (macOS ? event.ctrlKey : event.metaKey)
      )
        return null
      const key =
        !event.altKey && /^[a-z]$/i.test(event.key)
          ? event.key.toLowerCase()
          : (Object.keys(data ?? {}).find((us) => data?.[us]?.code === event.code) ?? event.code)
      if (!key) return null
      return [
        (macOS ? event.metaKey : event.ctrlKey) && 'mod',
        event.altKey && 'alt',
        event.shiftKey && 'shift',
        key,
      ]
        .filter(Boolean)
        .join('+')
    },
  }
}

/** Runs `callback` with whichever of `shortcuts` is pressed, as `useHotkeys` with `options`: a
 * letter matches what its key types, or its key on a US layout where that types no Latin letter,
 * and any other key the key standing for it. */
export function useShortcut<S extends Shortcut>(
  shortcuts: S | readonly S[],
  callback: (shortcut: S, event: KeyboardEvent) => void,
  { enabled = true, ...options }: Omit<Options, 'enabled' | 'useKey'> & { enabled?: boolean } = {},
) {
  const keyboard = useKeyboard()
  const bound = (typeof shortcuts === 'string' ? [shortcuts] : shortcuts).flatMap((shortcut) => {
    const hotkey = keyboard.hotkey(shortcut)
    return hotkey === null ? [] : [{ shortcut, hotkey }]
  })
  const letters = bound.filter(({ hotkey }) => letter.test(hotkey))
  const others = bound
    .filter(({ hotkey }) => !letter.test(hotkey))
    .map(({ shortcut, hotkey }) => ({ shortcut, hotkey: keyboard.place(hotkey) }))
  // react-hotkeys-hook names the hotkey that matched in lowercase.
  const run =
    (keys: typeof bound): HotkeyCallback =>
    (event, { hotkey }) => {
      const pressed = keys.find((key) => key.hotkey.toLowerCase() === hotkey)
      if (pressed) callback(pressed.shortcut, event)
    }
  useHotkeys(
    letters.map(({ hotkey }) => hotkey),
    run(letters),
    { ...options, useKey: true, enabled: enabled && letters.length > 0 },
  )
  // On a layout whose key types no Latin letter, such as Russian, a letter is its key's on a US
  // layout, as Windows takes a shortcut by its virtual key there, and as typing on the canvas does.
  useHotkeys(
    letters.map(({ hotkey }) => hotkey),
    run(letters),
    {
      ...options,
      enabled: enabled && letters.length > 0,
      ignoreEventWhen: (event) =>
        /^[\x20-\x7e]*$/.test(event.key) || (options.ignoreEventWhen?.(event) ?? false),
    },
  )
  useHotkeys(
    others.map(({ hotkey }) => hotkey),
    run(others),
    { ...options, enabled: enabled && others.length > 0 },
  )
}
