import data from './wasm/catalog.json'
import { categories, type Lesson } from './types'

export const lessons = data as Lesson[]
export const findLesson = (id: string) => lessons.find((l) => l.id === id)

const recommended = [
  'quick-sort',
  'binary-search',
  'dijkstra',
  'fibonacci',
  'bfs',
  'merge-sort',
  'knapsack',
  'linear-search',
  'bubble-sort',
  'dfs',
  'jump-search',
  'lis',
  'a-star',
  'insertion-sort',
  'coin-change',
  'interpolation-search',
  'heap-sort',
  'kruskal',
  'edit-distance',
  'exponential-search',
  'selection-sort',
  'prim',
  'lcs',
  'radix-sort',
  'topological-sort',
  'counting-sort',
  'kadane',
  'bellman-ford',
  'cocktail-sort',
  'shell-sort',
]
export const ordered = [...lessons].sort((a, b) => recommended.indexOf(a.id) - recommended.indexOf(b.id))

const topics: Record<string, string> = {
  'binary-search': 'nhị phân chia đôi',
  'quick-sort': 'nhanh chốt pivot phân hoạch',
  'bubble-sort': 'nổi bọt',
  'merge-sort': 'trộn',
  'insertion-sort': 'chèn',
  'selection-sort': 'chọn',
  'heap-sort': 'vun đống',
  'linear-search': 'tuần tự tuyến tính',
  'counting-sort': 'đếm',
  bfs: 'chiều rộng',
  dfs: 'chiều sâu',
  lis: 'dãy con tăng',
  lcs: 'dãy con chung',
  knapsack: 'ba lô balo',
  dijkstra: 'đường đi ngắn nhất',
  'a-star': 'a* astar',
  'topological-sort': 'topo',
}
export function normalize(value: string) {
  return value
    .toLowerCase()
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .replaceAll('đ', 'd')
    .replaceAll('-', ' ')
    .trim()
}
export const lookup = new Map(
  lessons.map((l) => [
    l.id,
    normalize([l.name, l.id, categories[l.category], l.summary, topics[l.id]].join(' ')),
  ]),
)

export function loadList(key: string): string[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem('ao:' + key) ?? '[]')
    return Array.isArray(raw) ? [...new Set(raw.filter((id) => findLesson(id)))] : []
  } catch {
    return []
  }
}

export function store(key: string, value: string) {
  try {
    localStorage.setItem('ao:' + key, value)
  } catch {
    /* Session state still works in private mode. */
  }
}
