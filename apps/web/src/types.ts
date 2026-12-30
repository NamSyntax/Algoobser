export const categories = {
  sort: 'Sắp xếp',
  search: 'Tìm kiếm',
  graph: 'Đồ thị',
  dp: 'Quy hoạch động',
} as const
export type Category = keyof typeof categories
export type Lesson = {
  id: string
  name: string
  category: Category
  summary: string
  idea: string
  time: string
  space: string
  input: number[]
  min_len: number
  max_len: number
  min: number
  max: number
  edges: number[][]
  hint: string
  target: number | null
  target_min: number
  target_max: number
  target_label: string
  bug: string
}
export type Run = { id: string; input: number[]; target: number; bug: boolean }
export type Frame = {
  values: number[]
  active: number[]
  marked: number[]
  done: number[]
  vars: [string, string][]
  extra: unknown
  kind: string
  message: string
  line: number
  site: string
}
export type Recording = { code: string[]; frames: Frame[] }
