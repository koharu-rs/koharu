'use client'

import { create } from 'zustand'
import { persist } from 'zustand/middleware'

import type { TextStyle } from '@koharu/ipc/protocol'

/** A look saved from a text under a name of its own, holding only the values it sets. Applying it
 * copies them, so a project never refers to it. */
export interface SavedStyle {
  name: string
  style: TextStyle
}

/** The saved styles, in the order they were saved. The interface keeps them in its browser profile,
 * as it does the favorite fonts. */
export const useSavedStyles = create<{ styles: SavedStyle[] }>()(
  persist(() => ({ styles: [] as SavedStyle[] }), { name: 'saved-styles' }),
)

/** What a saved style holds of `style`: the values but those `left` names. */
export function savedPart({ chars = {}, ...paragraph }: TextStyle, left: Set<string>): TextStyle {
  const kept = (values: object) =>
    Object.fromEntries(Object.entries(values).filter(([key]) => !left.has(key)))
  return { chars: kept(chars), ...kept(paragraph) }
}

/** Saves `style` as `name`, in place of the one that has the name. */
export function saveStyle(name: string, style: TextStyle): void {
  useSavedStyles.setState(({ styles }) => ({
    styles: styles.some((saved) => saved.name === name)
      ? styles.map((saved) => (saved.name === name ? { name, style } : saved))
      : [...styles, { name, style }],
  }))
}

/** Gives the style named `from` the name `to`, unless another has it. */
export function renameStyle(from: string, to: string): void {
  useSavedStyles.setState(({ styles }) =>
    styles.some(({ name }) => name === to)
      ? {}
      : { styles: styles.map((saved) => (saved.name === from ? { ...saved, name: to } : saved)) },
  )
}

export function deleteStyle(name: string): void {
  useSavedStyles.setState(({ styles }) => ({
    styles: styles.filter((saved) => saved.name !== name),
  }))
}
