import type {
  Detector,
  Inpainter,
  Mode,
  Model,
  Recognizer,
  TranslatorConfig,
} from '@koharu/ipc/protocol'

/** The pipeline's models by id, as the backend names them; product names stay untranslated. */
export const detectors: Record<Detector, string> = {
  'koharu-layout-highres': 'Koharu Layout HighRes',
}

export const recognizers: Record<Recognizer, string> = {
  'manga-ocr-ar': 'Manga OCR AR',
  'baberu-ocr': 'Baberu OCR',
  'hayai-ocr': 'Hayai OCR',
  'paddle-ocr-vl': 'PaddleOCR-VL',
}

export const inpainters: Record<Inpainter, string> = {
  lama: 'LaMa',
  'flux3-klein': 'FLUX.3 Klein',
  'qwen-image': 'Qwen-Image 2.1 Turbo',
  'qwen-image-uncensored': 'Qwen-Image 2.1 Uncensored',
  'ideogram-4.6': 'Ideogram 4.6 dev',
}

/** Off, then rig's portable reasoning levels, lowest first, as the settings write them. */
export const REASONING = ['off', 'minimal', 'low', 'medium', 'high', 'xhigh', 'max'] as const

/** Whether `mode` takes a model that draws, where the others take one that writes. */
const draws = (mode: Mode = 'text') => mode !== 'text'

/** The models `mode` takes. */
export function modelsFor(models: Model[], mode?: Mode): Model[] {
  return models.filter((model) => model.image_generation === draws(mode))
}

/** `translator` in `mode`, without its model when the mode takes another kind. */
export function withMode(translator: TranslatorConfig, mode: Mode): TranslatorConfig {
  const model = draws(mode) === draws(translator.mode) ? translator.model : ''
  return { ...translator, mode, model }
}

/** A model's name, or its reference when the list doesn't have it. */
export function modelName(models: Model[], reference: string | null | undefined): string {
  if (!reference) return ''
  return models.find((model) => model.reference === reference)?.name ?? reference
}

/** A model's vendor, from its `vendor/model` reference. */
export function vendorOf(reference: string): string {
  return reference.split('/', 1)[0] ?? reference
}
