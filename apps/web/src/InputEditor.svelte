<script lang="ts">
  import { Dices, RotateCcw, X } from '@lucide/svelte'
  import { parseInput, needsSort } from './run'
  import type { Lesson, Run } from './types'

  let { lesson, request, apply }: { lesson: Lesson; request: Run; apply: (r: Run) => void } = $props()
  let dialog: HTMLDialogElement
  let text = $state('')
  let target = $state<number | undefined>()
  let error = $state('')
  let edges = $state<number[]>([])
  const graph = $derived(lesson.category === 'graph')
  const directed = $derived(['topological-sort', 'bellman-ford'].includes(lesson.id))

  function set(values: number[], goal: number) {
    text = values.join(', ')
    edges = [...values]
    target = goal
    error = ''
  }
  export function show() {
    set(request.input, request.target)
    dialog.showModal()
  }
  function random() {
    const small = lesson.category === 'sort' || lesson.category === 'search'
    const min = small ? Math.max(lesson.min, 1) : lesson.min
    const max = small ? Math.min(lesson.max, 50) : lesson.max
    const values = request.input.map(() => Math.floor(Math.random() * (max - min + 1)) + min)
    if (needsSort(lesson)) values.sort((a, b) => a - b)
    set(
      values,
      lesson.category === 'search' ? values[Math.floor(Math.random() * values.length)] : request.target,
    )
  }
  function save(e: SubmitEvent) {
    e.preventDefault()
    try {
      const input = parseInput(graph ? edges.map((v) => v ?? '').join(',') : text, lesson)
      if (target === undefined || !Number.isInteger(target)) throw Error('Vui lòng nhập một số nguyên.')
      if (lesson.target !== null && (target < lesson.target_min || target > lesson.target_max))
        throw Error(
          lesson.target_label + ' phải từ ' + lesson.target_min + ' đến ' + lesson.target_max + '.',
        )
      if (lesson.id === 'knapsack' && input.length % 2)
        throw Error('Nhập đủ khối lượng và giá trị của từng vật.')
      if (['lcs', 'edit-distance'].includes(lesson.id) && target >= input.length)
        throw Error('Dãy B cần ít nhất một phần tử.')
      if (needsSort(lesson)) input.sort((a, b) => a - b)
      apply({ id: lesson.id, input, target, bug: request.bug })
      dialog.close()
    } catch (e) {
      error = e instanceof Error ? e.message : 'Dữ liệu không hợp lệ.'
    }
  }
</script>

<dialog bind:this={dialog} aria-label="Chỉnh dữ liệu">
  <div class="dialog-title">
    <h2>Chỉnh dữ liệu</h2>
    <button class="icon" aria-label="Đóng" onclick={() => dialog.close()}><X size={18} /></button>
  </div>
  <form onsubmit={save}>
    <p>{lesson.hint}</p>
    {#if graph}
      <div class="edge-grid">
        {#each edges as _, i}
          <label>
            {lesson.edges[i].join(directed ? ' → ' : ' – ')}
            <input
              type="number"
              step="1"
              min={lesson.min}
              max={lesson.max}
              required
              bind:value={edges[i]}
            />
          </label>
        {/each}
      </div>
    {:else}
      <label>
        {lesson.id === 'fibonacci' ? 'Chỉ số n' : 'Dãy số'}
        <textarea rows={lesson.max_len === 1 ? 1 : 3} maxlength="512" bind:value={text} required></textarea>
      </label>
      {#if needsSort(lesson)}<small>Mảng sẽ được sắp xếp tăng dần trước khi tìm.</small>{/if}
      {#if lesson.target !== null}
        <label>
          {lesson.target_label}
          <input
            type="number"
            min={lesson.target_min}
            max={lesson.target_max}
            required
            bind:value={target}
          />
        </label>
      {/if}
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <div class="buttons">
      <button type="button" class="btn" onclick={random}><Dices size={17} />Ngẫu nhiên</button>
      <button type="button" class="btn" onclick={() => set(lesson.input, lesson.target ?? 0)}>
        <RotateCcw size={15} />Mẫu
      </button>
      <button type="submit" class="btn primary">Áp dụng</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(500px, 94vw);
  }
  form {
    display: grid;
    gap: 16px;
    font-size: 14px;
  }
  p,
  small {
    color: var(--muted);
    line-height: 1.7;
  }
  small {
    margin-top: -10px;
    font-size: 12px;
  }
  [role='alert'] {
    color: var(--red);
  }
  label {
    display: grid;
    gap: 7px;
    font-weight: 700;
  }
  input,
  textarea {
    display: block;
    width: 100%;
    min-width: 0;
    font: 15px/1.6 var(--mono);
    background: var(--soft);
    border-radius: 10px;
    border: 1px solid var(--border);
    padding: 10px 12px;
    resize: vertical;
  }
  .buttons {
    display: flex;
    gap: 9px;
    flex-wrap: wrap;
    margin-top: 6px;
  }
  .primary {
    margin-left: auto;
  }
  .edge-grid {
    display: grid;
    gap: 10px;
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }
  .edge-grid label {
    font-size: 12px;
  }
  @media (max-width: 490px) {
    .primary {
      width: 100%;
    }
    .edge-grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    input,
    textarea {
      font-size: 16px;
    }
  }
</style>
