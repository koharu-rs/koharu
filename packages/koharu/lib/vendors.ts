import type { TFunction } from 'i18next'

/** What the user gives a vendor besides an API key, which a vendor not named here takes. */
export type VendorTraits = {
  /** The user signs in with their plan in place of giving an API key. */
  signsIn?: boolean
  /** The user names its server by a base URL: one they run, or one that speaks OpenAI's format. */
  server?: boolean
  /** The user gives the context window its server runs models with, which the server doesn't say. */
  contextWindow?: boolean
}

/** Each vendor's traits, by rig's name, as `list_vendors` names them. */
export const vendorTraits: Record<string, VendorTraits> = {
  chatgpt: { signsIn: true },
  copilot: { signsIn: true },
  grok: { signsIn: true },
  antigravity: { signsIn: true },
  ollama: { server: true },
  lmstudio: { server: true },
  'openai-compatible': { server: true, contextWindow: true },
}

/** Vendors by rig's names, as their makers write them; others show their own name. */
const vendorNames: Record<string, string> = {
  openai: 'OpenAI',
  anthropic: 'Anthropic',
  'gcp.gemini': 'Google Gemini',
  xai: 'xAI',
  deepseek: 'DeepSeek',
  minimax: 'MiniMax',
  moonshot: 'Moonshot AI',
  zai: 'Z.ai',
  mistral: 'Mistral AI',
  xiaomimimo: 'Xiaomi MiMo',
  cohere: 'Cohere',
  openrouter: 'OpenRouter',
  opencode: 'OpenCode Zen',
  'opencode-go': 'OpenCode Go',
  groq: 'Groq',
  together: 'Together AI',
  huggingface: 'Hugging Face',
  venice: 'Venice',
  doubleword: 'Doubleword',
  chatgpt: 'ChatGPT',
  copilot: 'GitHub Copilot',
  grok: 'Grok',
  antigravity: 'Google Antigravity',
  ollama: 'Ollama',
  lmstudio: 'LM Studio',
  koharu: 'Koharu',
}

/** The vendor's name: its maker's, or for an OpenAI-compatible server, which no one makes, a
 * description in the interface's language. */
export function vendorName(vendor: string, t: TFunction): string {
  if (vendor === 'openai-compatible') return t('settings.providers.openaiCompatible')
  return vendorNames[vendor] ?? vendor
}
