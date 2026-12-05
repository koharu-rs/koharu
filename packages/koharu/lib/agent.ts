'use client'

import { create } from 'zustand'

import type { ProjectId } from '@koharu/ipc/protocol'

/** What a turn of the agent's showed, in the order it came. */
export type Part =
  | { type: 'text'; text: string }
  /** Its reasoning, with when it began and, once text or a tool follows, ended. */
  | { type: 'thinking'; text: string; started: number; ended: number | null }
  | {
      type: 'tool'
      tool: string
      arguments: unknown
      state: 'running' | 'done' | 'failed'
      error: string | null
    }

export type Turn =
  | { id: string; role: 'user'; text: string }
  | {
      id: string
      role: 'assistant'
      parts: Part[]
      state: 'running' | 'done' | 'failed' | 'cancelled'
      error?: string
    }

export interface Conversation {
  turns: Turn[]
  /** The message being written. */
  prompt: string
  /** The run going on, once the desktop answers its id. */
  running: number | null
}

const empty: Conversation = { turns: [], prompt: '', running: null }

/** Each open project's conversation with the agent, by the project's id, which goes when the
 * project closes, as the desktop's does. It outlives the panel, whose place settings and the
 * reader take while a run goes on, and its run goes on behind another project's tab. */
export const useConversations = create<Record<ProjectId, Conversation>>()(() => ({}))

export function useConversation(project: ProjectId): Conversation {
  return useConversations((conversations) => conversations[project]) ?? empty
}

/** Changes the conversation of `project`, whichever project is in front by now. */
export function setConversation(
  project: ProjectId,
  update: (conversation: Conversation) => Partial<Conversation>,
): void {
  useConversations.setState((conversations) => {
    const conversation = conversations[project] ?? empty
    return { [project]: { ...conversation, ...update(conversation) } }
  })
}
