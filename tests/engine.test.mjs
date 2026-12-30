import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { initSync, lessons, run } from '../apps/web/src/wasm/engine.js'

const artifact = (name) => readFileSync(new URL('../apps/web/src/wasm/' + name, import.meta.url))
const binary = artifact('engine_bg.wasm')
initSync({ module: binary })
const catalog = JSON.parse(lessons())
const sample = ({ id, input, target }) => ({ id, input, target: target ?? 0, bug: false })
const trace = (request) => JSON.parse(run(JSON.stringify(request)))

test('the static library matches the compiled WebAssembly catalog', () => {
  assert.deepEqual(JSON.parse(artifact('catalog.json')), catalog)
  assert.equal(new Set(catalog.map((l) => l.id)).size, catalog.length)
  const groups = Object.groupBy(catalog, (l) => l.category)
  assert.deepEqual(Object.fromEntries(Object.entries(groups).map(([key, ls]) => [key, ls.length])), {
    sort: 10,
    search: 5,
    graph: 8,
    dp: 7,
  })
  for (const lesson of catalog) {
    assert.match(lesson.id, /^[a-z0-9]+(-[a-z0-9]+)*$/)
    for (const field of ['name', 'summary', 'time', 'space', 'idea', 'hint']) {
      assert.ok(lesson[field].trim(), lesson.id + ' missing ' + field)
    }
  }
})

// Check the wire format consumed by the player. Native tests cover the recurrences.
function checkPlayback({ id, category }, { code, frames }, terminal = 'finish') {
  assert.doesNotMatch(code.join('\n'), /\/\/ @|\.emit\(|\.push\(marker/, id)
  assert.equal(frames[0].kind, 'start', id)
  assert.equal(frames.at(-1).kind, terminal, id)
  assert.ok(frames.length <= 5000, id)
  for (const [step, frame] of frames.entries()) {
    const { line, values, extra, active, marked, done } = frame
    const at = id + ' step ' + step
    assert.ok(frame.site, at)
    assert.ok(Number.isInteger(line) && code[line - 1]?.trim(), at + ' missing source anchor')
    assert.ok(frame.message.trim(), at)
    assert.ok(
      frame.vars.every((pair) => pair.length === 2 && pair.every((s) => typeof s === 'string')),
      at,
    )
    const count = category === 'graph' ? extra.xy.length : values.length
    assert.ok(
      [...active, ...marked, ...done].every((i) => Number.isInteger(i) && i >= 0 && i < count),
      at,
    )
    if (category === 'sort') assert.equal(extra.ids.length, count, at)
    if (category === 'dp') {
      assert.equal(extra.rows.length * extra.cols.length, count, at)
      // Hidden cells use i32::MIN. The answer and its dependencies must be revealed.
      assert.ok(
        [...active, ...marked, ...done].every((i) => values[i] !== -2147483648),
        at,
      )
      if (frame.kind === 'finish') {
        assert.ok(done.length > 0 && !values.includes(-2147483648), at)
      }
    }
  }
}

test('all default recordings replay byte for byte with valid source anchors', () => {
  for (const lesson of catalog) {
    const payload = JSON.stringify(sample(lesson))
    const output = run(payload)
    checkPlayback(lesson, JSON.parse(output))
    assert.ok(run(payload) === output, lesson.id + ' is nondeterministic')
  }
})

function stressCase(lesson) {
  const { category, id, min, max, max_len } = lesson
  let input = Array(max_len).fill(max)
  let target = lesson.target_max
  if (category === 'sort' || category === 'search') {
    input = input.map((_, i) => min + i)
    if (category === 'sort' && id !== 'quick-sort') input.reverse()
  }
  if (id === 'coin-change') input.fill(1)
  if (id === 'knapsack') input = input.map((v, i) => (i % 2 ? v : 1))
  if (id === 'lcs' || id === 'edit-distance') target = Math.floor(max_len / 2)
  return { id, input, target, bug: false }
}

test('maximum-length examples fit the playback budget', (t) => {
  let worst = { bytes: 0 }
  let elapsed = 0
  for (const lesson of catalog) {
    const payload = JSON.stringify(stressCase(lesson))
    const before = performance.now()
    const output = run(payload)
    elapsed += performance.now() - before
    const bytes = Buffer.byteLength(output)
    const recording = JSON.parse(output)
    checkPlayback(lesson, recording)
    assert.ok(bytes <= 2 * 1024 * 1024, lesson.id + ' exceeded 2 MiB')
    if (bytes > worst.bytes) worst = { id: lesson.id, frames: recording.frames.length, bytes }
  }
  t.diagnostic(
    `Wasm ${binary.length} B, largest trace ${worst.id} ${worst.bytes} B / ${worst.frames} frames`,
  )
  t.diagnostic(`${catalog.length} warm run() calls in ${elapsed.toFixed(1)} ms (informational)`)
})

test('intentional errors point to a guard, and rerunning with the fix succeeds', () => {
  const failures = {
    'quick-sort': { input: [7, 2, 5, 3, 4], target: 0, guard: /a\[k\] < pivot/ },
    'binary-search': { input: [1, 2], target: 3, guard: /hi - lo == width/ },
  }
  assert.deepEqual(
    catalog
      .filter((l) => l.bug)
      .map((l) => l.id)
      .sort(),
    Object.keys(failures).sort(),
  )
  for (const [id, { input, target, guard }] of Object.entries(failures)) {
    const lesson = catalog.find((l) => l.id === id)
    const broken = trace({ id, input, target, bug: true })
    checkPlayback(lesson, broken, 'error')
    assert.match(broken.code[broken.frames.at(-1).line - 1], guard)
    checkPlayback(lesson, trace({ id, input, target, bug: false }))
  }
})

test('malformed requests yield a validation message without poisoning the instance', () => {
  const request = { id: 'bubble-sort', input: [3, 2], target: 0, bug: false }
  const valid = JSON.stringify(request)
  const invalid = [
    '{',
    '{}',
    'null',
    valid.padEnd(2049),
    ...[
      { id: 'missing' },
      { input: [] },
      { input: [1, 1.5] },
      { input: [1, 2 ** 31] },
      { input: Array(33).fill(1) },
      { bug: true },
      { unexpected: true },
      { id: 'binary-search', input: [1, 2], target: 100 },
    ].map((fields) => JSON.stringify({ ...request, ...fields })),
  ]
  for (const payload of invalid) {
    assert.throws(
      () => run(payload),
      (err) => typeof err === 'string' && err.trim().length > 0,
    )
  }
  assert.deepEqual(JSON.parse(run(valid)).frames.at(-1).values, [2, 3])
})

test('native and Wasm traces agree, including the source and every frame', () => {
  const requests = catalog.map(sample)
  requests.push(
    { id: 'quick-sort', input: [7, 2, 5, 3, 4], target: 0, bug: true },
    { id: 'binary-search', input: [1, 2], target: 3, bug: true },
  )
  const lines = requests.map((req) => JSON.stringify(req))
  const result = execFileSync(
    'cargo',
    ['run', '--quiet', '--locked', '-p', 'algo-engine', '--example', 'trace'],
    {
      input: lines.join('\n') + '\n',
      encoding: 'utf-8',
      maxBuffer: 16 * 1024 * 1024,
    },
  )
    .trimEnd()
    .split(/\r?\n/)
  assert.equal(result.length, requests.length)
  for (const [i, line] of lines.entries()) assert.ok(result[i] === run(line), requests[i].id)
})
