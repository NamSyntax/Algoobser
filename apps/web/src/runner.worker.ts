import init, { run } from './wasm/engine'
import type { Run } from './types'

// The generated module resolves its sibling Wasm binary via import.meta.url.
// Keep one instance for the lifetime of the lesson.
let ready: ReturnType<typeof init> | undefined
self.onmessage = async ({ data }: MessageEvent<{ id: number; req: Run }>) => {
  try {
    await (ready ??= init())
    const recording = JSON.parse(run(JSON.stringify(data.req)))
    self.postMessage({ id: data.id, recording })
  } catch (error) {
    ready = undefined
    self.postMessage({
      id: data.id,
      error:
        typeof error === 'string' ? error : 'Không tải được bộ máy WebAssembly. Hãy thử tải lại trang.',
    })
  }
}
