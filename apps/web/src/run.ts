import type { Lesson, Run } from './types'

export function sample(lesson: Lesson): Run {
  return { id: lesson.id, input: [...lesson.input], target: lesson.target ?? 0, bug: false }
}

export function parseInput(text: string, lesson: Lesson): number[] {
  if (!text.trim() || text.length > 512) throw Error('Vui lòng nhập dữ liệu.')
  const parts = text.trim().split(/[,\s]+/)
  if (parts.some((x) => !/^[-+]?\d+$/.test(x)))
    throw Error('Chỉ dùng số nguyên, ngăn cách bằng dấu phẩy hoặc khoảng trắng.')
  const input = parts.map(Number)
  if (input.length < lesson.min_len || input.length > lesson.max_len)
    throw Error(
      lesson.min_len === lesson.max_len
        ? 'Cần đúng ' + lesson.min_len + ' số.'
        : 'Nhập từ ' + lesson.min_len + ' đến ' + lesson.max_len + ' số.',
    )
  if (input.some((x) => x < lesson.min || x > lesson.max))
    throw Error('Mỗi số phải từ ' + lesson.min + ' đến ' + lesson.max + '.')
  return input
}
export function needsSort(lesson: Lesson) {
  return lesson.category === 'search' && lesson.id !== 'linear-search'
}

export function shareUrl(req: Run, pos: number) {
  const p = new URLSearchParams({
    v: '1',
    a: req.input.join(','),
    t: String(req.target),
    b: req.bug ? '1' : '0',
    s: String(pos),
  })
  const url = new URL(location.href)
  url.hash = '/' + req.id + '?' + p.toString()
  return url.href
}

export function parseRoute(hash: string, lesson: Lesson) {
  const q = hash.indexOf('?')
  const req = sample(lesson)
  if (q < 0) return { req, step: 0 }
  if (hash.length > 1024) throw Error('Liên kết quá dài.')
  const p = new URLSearchParams(hash.slice(q + 1))
  if (p.get('v') !== '1') throw Error('Không hỗ trợ phiên bản liên kết này.')
  req.input = parseInput(p.get('a') || '', lesson)
  if (
    !/^-?\d+$/.test(p.get('t') || '') ||
    !/^\d+$/.test(p.get('s') || '') ||
    !['0', '1'].includes(p.get('b') || '')
  )
    throw Error('Tham số chia sẻ không hợp lệ.')
  req.target = Number(p.get('t'))
  req.bug = p.get('b') === '1'
  return { req, step: Number(p.get('s')) }
}
export const kindNames: Record<string, string> = {
  start: 'Khởi tạo',
  compare: 'So sánh',
  swap: 'Đổi chỗ',
  write: 'Cập nhật',
  visit: 'Duyệt',
  pivot: 'Chốt',
  finish: 'Hoàn tất',
  check: 'Kiểm tra',
  error: 'Phát hiện lỗi',
}
export function errorSite(recording: import('./types').Recording) {
  // Only these curated variants have a known cause. The last guard reports the symptom.
  return recording.frames.findLastIndex((f) => f.site === 'bound' || f.site === 'right')
}
