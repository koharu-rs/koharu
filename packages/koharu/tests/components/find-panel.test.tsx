import { QueryClientProvider } from '@tanstack/react-query'
import { fireEvent, render, screen, waitFor } from '@testing-library/react'
import { expect, it, vi } from 'vitest'

import { FindPanel } from '@/components/editor/FindPanel'
import { useFind } from '@/lib/find'
import { queryClient, textsKey } from '@/lib/queries'
import { commands, type Change, type PlainText } from '@koharu/ipc/protocol'

it('replaces as written over every page in one step, leaving locked texts alone', async () => {
  const texts: PlainText[] = [
    {
      page: 'p1',
      layer: 'a',
      source: 'カイト',
      lettering: 'Kaito!\nKAITO?',
      sfx: false,
      locked: false,
    },
    { page: 'p2', layer: 'b', source: 'Kaito', lettering: null, sfx: false, locked: false },
    { page: 'p2', layer: 'c', source: null, lettering: 'Kaito', sfx: false, locked: true },
  ]
  queryClient.setQueryData(textsKey, texts)
  vi.spyOn(commands, 'query').mockResolvedValue(texts)
  const edit = vi.spyOn(commands, 'edit').mockResolvedValue({} as Change)
  useFind.setState({ opened: 1, find: 'kaito', replacing: true, replacement: '$& $1' })
  render(
    <QueryClientProvider client={queryClient}>
      <FindPanel />
    </QueryClientProvider>,
  )

  fireEvent.click(screen.getByLabelText('Replace all'))

  await waitFor(() => expect(edit).toHaveBeenCalledOnce())
  expect(edit).toHaveBeenCalledWith({
    label: 'replace_text',
    ops: [
      { op: 'set_text', layer: 'a', text: '$& $1!\n$& $1?' },
      { op: 'update_layer', layer: 'b', patch: { source: { content: '$& $1' } } },
    ],
  })
})
