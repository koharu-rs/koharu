'use client'

import { useEffect, useState } from 'react'

/** A URL for `bytes`, a WebP the desktop drew, until they change or what shows it goes. */
export function usePicture(bytes: Uint8Array<ArrayBuffer> | null | undefined): string | null {
  const [url, setUrl] = useState<string | null>(null)
  useEffect(() => {
    setUrl(null)
    if (!bytes) return
    const next = URL.createObjectURL(new Blob([bytes.buffer], { type: 'image/webp' }))
    setUrl(next)
    return () => URL.revokeObjectURL(next)
  }, [bytes])
  return url
}
