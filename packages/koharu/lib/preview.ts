'use client'

import { commands, type Edit } from '@koharu/ipc/protocol'

/** The edit to show next, or none to show the page as it is, while `drawing` shows the last. */
let waiting: { edit: Edit | null } | null = null
let drawing: Promise<void> | null = null

async function draw(): Promise<void> {
  try {
    while (waiting) {
      const { edit } = waiting
      waiting = null
      await commands.preview(edit)
    }
  } finally {
    drawing = null
  }
}

/** Shows the page as `edit` would leave it, or as it is without one, while its value is still being
 * chosen. Only the newest asked for while one draws is drawn after it. */
export function preview(edit: Edit | null): Promise<void> {
  waiting = { edit }
  drawing ??= draw()
  return drawing
}

/** Drops the preview that waits, and resolves once the one being drawn has shown, so it doesn't
 * show over the edit that follows. */
export async function endPreview(): Promise<void> {
  waiting = null
  await drawing?.catch(() => undefined)
}
