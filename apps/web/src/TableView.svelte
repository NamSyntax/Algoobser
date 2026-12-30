<script lang="ts">
  import type { Frame } from './types'

  type Axes = { rows: string[]; cols: string[]; corner: string; note: string }
  let { frame }: { frame: Frame; input?: number[]; target?: number } = $props()
  const axes = $derived(frame.extra as Axes)
  const answer = $derived(frame.done[0])
  const focus = $derived(frame.active[0] ?? answer)
  const single = $derived(axes.rows.length === 1)
  let viewport: HTMLDivElement

  // The recorder reserves these values for hidden and unreachable states.
  const hidden = -2147483648
  const infinity = 2147483647

  // Only pan the table. A page-level scrollIntoView would move the playback controls.
  $effect(() => {
    const cell = focus
    function reveal() {
      if (cell === undefined) {
        viewport.scrollTo(0, 0)
        return
      }
      const node = viewport.querySelector<HTMLTableCellElement>('td[data-cell="' + cell + '"]')
      const axis = viewport.querySelector('th')
      if (!node || !axis) return
      const rect = node.getBoundingClientRect()
      const box = viewport.getBoundingClientRect()
      const pinned = axis.getBoundingClientRect()
      const right = rect.right - box.left - viewport.clientWidth
      const bottom = rect.bottom - box.top - viewport.clientHeight
      viewport.scrollBy(
        Math.min(rect.left - pinned.right, 0) || Math.max(right, 0),
        Math.min(rect.top - pinned.bottom, 0) || Math.max(bottom, 0),
      )
    }
    // The webfont and the code pane can both change the visible column range.
    const observer = new ResizeObserver(reveal)
    observer.observe(viewport)
    observer.observe(viewport.querySelector('table')!)
    return () => observer.disconnect()
  })
</script>

<figure class={{ single }}>
  <figcaption>{axes.note}</figcaption>
  <div class="grid-wrap" bind:this={viewport}>
    <table aria-label="Bảng quy hoạch động" style:--count={axes.cols.length}>
      <thead>
        <tr>
          <th scope="col">{axes.corner}</th>
          {#each axes.cols as label, j}
            <th scope="col" class={{ tracking: focus % axes.cols.length === j }}>
              {#if axes.corner === 'a[i]'}<small>i={j}</small>{/if}
              {label}
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each axes.rows as label, i}
          <tr>
            <th scope="row" class={{ tracking: Math.floor(focus / axes.cols.length) === i }}>{label}</th>
            {#each axes.cols as _, j}
              {const k = $derived(i * axes.cols.length + j)}
              {const value = $derived(frame.values[k])}
              <td data-cell={k} aria-current={frame.active.includes(k) ? 'step' : undefined}>
                <span
                  class={{
                    unknown: value === hidden,
                    reading: frame.marked.includes(k),
                    current: frame.active.includes(k),
                    path: frame.done.includes(k),
                    answer: k === answer,
                  }}
                >
                  {#if value === hidden}
                    <span aria-hidden="true">·</span><span class="sr-only">Chưa tính</span>
                  {:else}
                    {value === infinity ? '∞' : value}
                  {/if}
                  {#if frame.marked.includes(k)}<span class="sr-only">Ô tham chiếu</span>{/if}
                  {#if k === answer}<span class="sr-only">Kết quả</span>{/if}
                </span>
              </td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <div class="key">
    <span><i class="current"></i>Đang xét</span>
    <span><i class="reading"></i>Tham chiếu</span>
    <span><i class="path"></i>Lời giải</span>
  </div>
</figure>

<style>
  figure {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 16px;
    width: 100%;
    min-height: 300px;
    padding: 10px 0;
    color: var(--ink);
    font-variant-numeric: tabular-nums;
  }
  figcaption,
  .key {
    color: var(--muted);
    font-size: 12px;
    line-height: 1.5;
    text-align: center;
  }
  .grid-wrap {
    max-width: 100%;
    max-height: 270px;
    overflow: auto;
    scrollbar-width: thin;
    scrollbar-color: var(--border) transparent;
    overscroll-behavior: contain;
  }
  table {
    --size: clamp(35px, (100cqi - 74px) / var(--count), 49px);
    border-collapse: separate;
    border-spacing: 0;
    font: 600 14px/1 var(--mono);
    text-align: center;
  }
  th,
  td {
    padding: 2px;
    min-width: var(--size);
    white-space: nowrap;
    background: var(--surface);
  }
  th {
    position: sticky;
    left: 0;
    z-index: 1;
    color: var(--muted);
    font-size: 12px;
    font-weight: 500;
    padding: 7px;
  }
  thead th {
    top: 0;
    left: auto;
    z-index: 2;
  }
  thead th:first-child {
    left: 0;
    z-index: 3;
  }
  th.tracking {
    color: var(--accent);
    font-weight: bold;
  }
  small {
    display: block;
    margin-bottom: 6px;
    font-size: 10px;
    color: var(--muted);
  }
  td > span {
    display: grid;
    place-items: center;
    height: 31px;
    min-width: calc(var(--size) - 4px);
    padding-inline: 5px;
    border-radius: 7px;
    background: var(--soft);
    transition:
      background-color 0.14s,
      color 0.14s;
  }
  .single {
    gap: 24px;
  }
  .single td > span {
    height: 46px;
    font-size: 15px;
  }
  .unknown {
    color: var(--muted);
    background: var(--surface);
    box-shadow: inset 0 0 0 1px var(--border);
  }
  .current {
    background: var(--solid);
    color: white;
    font-weight: 700;
  }
  .reading {
    background: color-mix(in srgb, var(--orange) 12%, var(--surface));
    outline: 1px dashed var(--orange);
    outline-offset: -1px;
  }
  .path {
    background: color-mix(in srgb, var(--green) 13%, var(--surface));
    box-shadow: inset 0 0 0 1px var(--green);
  }
  .answer {
    background: var(--green);
    color: var(--surface);
    font-weight: bold;
  }
  .key,
  .key span {
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .key {
    flex-wrap: wrap;
    gap: 6px 18px;
  }
  .key span {
    gap: 6px;
  }
  .key i {
    width: 11px;
    height: 11px;
    border-radius: 3px;
  }
  @container (max-width: 400px) {
    table {
      --size: clamp(31px, (100cqi - 50px) / var(--count), 40px);
      font-size: 13px;
    }
    th {
      padding: 6px 4px;
    }
    td > span {
      padding-inline: 3px;
    }
    .single td > span {
      height: 37px;
      font-size: 14px;
    }
    .key {
      gap: 6px 11px;
      font-size: 11px;
    }
  }

  @media (min-width: 881px) and (max-height: 860px) {
    figure {
      min-height: 235px;
      gap: 8px;
      padding: 6px 0;
    }
    .grid-wrap {
      max-height: 197px;
    }
  }
  @media (max-width: 620px) {
    figure {
      min-height: 225px;
      padding: 0;
      gap: 10px;
    }
    .grid-wrap {
      max-height: 205px;
    }
  }
</style>
