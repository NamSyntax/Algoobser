import type { Frame, Recording, Run } from './types'

export class Player {
  recording = $state.raw<Recording>()
  correction = $state.raw<{ before: Frame; after: Frame; at: number }>()
  request = $state.raw<Run>()
  pos = $state(0)
  speed = $state(1)
  playing = $state(false)
  loading = $state(false)
  error = $state('')
  frame = $derived(this.recording?.frames[this.pos])
  last = $derived((this.recording?.frames.length ?? 1) - 1)
  private timer: ReturnType<typeof setTimeout> | undefined
  private worker?: Worker
  private serial = 0

  constructor() {
    $effect(() => {
      if (!this.playing) return
      const delay = 680 / this.speed
      const timer = setInterval(() => {
        if (document.querySelector('dialog[open]')) {
          this.playing = false
          return
        }
        if (this.pos < this.last) this.pos++
        if (this.pos === this.last) this.playing = false
      }, delay)
      return () => clearInterval(timer)
    })
  }

  load(req: Run, step: number | 'end' | 'fix' = 0) {
    this.playing = false
    this.loading = true
    this.error = ''
    const id = ++this.serial
    clearTimeout(this.timer)
    const fail = (message: string) => {
      this.error = message
      this.loading = false
      this.worker?.terminate()
      this.worker = undefined
      clearTimeout(this.timer)
    }
    try {
      const worker = (this.worker ??= new Worker(new URL('./runner.worker.ts', import.meta.url), {
        type: 'module',
      }))
      worker.onmessage = ({
        data,
      }: MessageEvent<{ id: number; recording?: Recording; error?: string }>) => {
        if (data.id !== id) return
        clearTimeout(this.timer)
        this.loading = false
        if (!data.recording) {
          this.error = data.error || 'Không thể chạy thuật toán.'
          return
        }
        const frames = data.recording.frames
        let at = typeof step === 'number' ? step : frames.length - 1
        this.correction = undefined
        if (step === 'fix' && this.recording) {
          const before = this.recording.frames.at(-1)!
          // Successful earlier partitions visit the same subarrays. Compare at
          // the failed guard, even if the number of swaps has changed.
          if (req.id === 'quick-sort') {
            const ordinal = this.recording.frames.filter((f) => f.kind === 'check').length
            const guard = frames.filter((f) => f.site === 'check')[ordinal]
            at = frames.indexOf(guard)
          }
          if (frames[at]) this.correction = { before, after: frames[at], at }
        }
        if (at < 0 || at >= frames.length) {
          this.error = 'Không có bước này trong bản ghi.'
          return
        }
        this.recording = data.recording
        this.request = req
        this.pos = at
      }
      worker.onerror = () => fail('Không khởi động được bộ máy tính toán. Hãy tải lại trang.')
      worker.postMessage({ id, req })
      this.timer = setTimeout(() => fail('Quá thời gian chờ. Kiểm tra kết nối và thử lại.'), 20000)
    } catch {
      fail('Không thể mở Web Worker trên trình duyệt này.')
    }
  }
  seek = (step: number) => {
    this.playing = false
    this.pos = Math.max(0, Math.min(this.last, step))
  }
  toggle = () => {
    if (this.loading || !this.recording) return
    if (this.pos === this.last) this.pos = 0
    this.playing = !this.playing
  }
  close() {
    this.worker?.terminate()
    clearTimeout(this.timer)
    this.playing = false
  }
}
