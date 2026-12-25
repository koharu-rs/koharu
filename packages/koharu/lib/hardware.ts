import type { TFunction } from 'i18next'

import type { Gpu, Memory, Reason, Status } from '@koharu/ipc/protocol'

import i18n, { cldrLocales } from './i18n'

/** The GPUs worth listing: the one the runtime started on or failed to, and those it can't use.
 * One it could use but passed over leaves nothing to do, as the runtime takes the best. */
export function listedGpus(gpus: Gpu[]): Gpu[] {
  return gpus.filter((gpu) => gpu.status.kind !== 'usable')
}

/** Whether the runtime had a GPU to start on, whether or not it started. */
export function hasUsableGpu(gpus: Gpu[]): boolean {
  return gpus.some((gpu) => gpu.status.kind === 'running' || gpu.status.kind === 'failed')
}

/** Whether the rail warns: no GPU runs the models, or the runtime found one it can't use. */
export function needsAttention(gpus: Gpu[]): boolean {
  return (
    !gpus.some((gpu) => gpu.status.kind === 'running') ||
    gpus.some((gpu) => gpu.status.kind === 'unusable')
  )
}

/** Why the runtime doesn't run models on a GPU it lists, as the interface language says it: the
 * error it couldn't start with, or why the bundled runtimes can't use it. */
export function describeProblem(
  status: Extract<Status, { kind: 'failed' | 'unusable' }>,
  t: TFunction,
): string {
  return status.kind === 'failed'
    ? t('settings.hardware.failed', { error: status.error })
    : describeReason(status.reason, t)
}

/** A running GPU's free and total memory, as the interface language says it. */
export function describeMemory(memory: Memory, t: TFunction): string {
  return t('settings.hardware.memoryFree', {
    free: gigabytes(memory.free),
    total: gigabytes(memory.total),
  })
}

/** Why a GPU can't run models, as the interface language says it. */
function describeReason(reason: Reason, t: TFunction): string {
  return reason.kind === 'driver'
    ? t('settings.hardware.driver', {
        version: cudaVersion(reason.version),
        required: cudaVersion(reason.required),
      })
    : t('settings.hardware.architecture', {
        version: computeCapability(reason.compute_capability),
        required: computeCapability(reason.required),
      })
}

/** Bytes of GPU memory in gigabytes, counted in 2^30 bytes as drivers count them. */
function gigabytes(bytes: number): string {
  return new Intl.NumberFormat(cldrLocales[i18n.language] ?? i18n.language, {
    style: 'unit',
    unit: 'gigabyte',
    unitDisplay: 'short',
    maximumFractionDigits: 1,
  }).format(bytes / 2 ** 30)
}

/** A CUDA version as `cuDriverGetVersion` counts it, such as 13010, written as 13.1. */
function cudaVersion(version: number): string {
  return `${Math.floor(version / 1000)}.${(version % 1000) / 10}`
}

/** A compute capability as CUDA's attributes give it, such as 61, written as 6.1. */
function computeCapability(value: number): string {
  return `${Math.floor(value / 10)}.${value % 10}`
}
