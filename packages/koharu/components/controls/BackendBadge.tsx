import type { Backend } from '@koharu/ipc/protocol'
import { Badge } from '@koharu/ui/components/badge'

/** Each backend's own name, which no language translates. */
const names: Record<Backend['kind'], string> = {
  cuda: 'CUDA',
  rocm: 'ROCm',
  vulkan: 'Vulkan',
  metal: 'Metal',
  cpu: 'CPU',
}

/** The API a GPU computes through. */
export function BackendBadge({ backend }: { backend: Backend }) {
  return (
    <Badge variant='outline' className='h-4.5 rounded-md px-1.5 text-[10px] font-semibold'>
      {names[backend.kind]}
    </Badge>
  )
}
