<script lang="ts">
  import type { Frame } from './types'
  let { frame, search }: { frame: Frame; search: boolean } = $props()
  let viewport: HTMLDivElement
  const ids = $derived((frame.extra as { ids?: number[] } | null)?.ids)
  const items = $derived(
    frame.values.map((value, i) => ({
      id: ids?.[i] ?? i,
      value,
      i,
      duplicate: ids && frame.values.indexOf(value) !== frame.values.lastIndexOf(value),
      state: frame.active.includes(i)
        ? frame.kind === 'error'
          ? 'error'
          : 'active'
        : frame.marked.includes(i)
          ? 'marked'
          : frame.done.includes(i)
            ? 'done'
            : 'idle',
    })),
  )
  const low = $derived(Math.min(...frame.values, 0))
  const high = $derived(Math.max(...frame.values, 0))
  const unit = $derived(100 / Math.max(high - low, 1))
  const count = $derived(items.length)
  const minWidth = $derived(items.some((item) => item.duplicate && item.value < 0) ? 46 : 36)
  const focus = $derived(frame.active[0] ?? frame.marked[0] ?? frame.done.at(-1))
  $effect(() => {
    const i = focus
    if (i === undefined || (frame.kind === 'finish' && !search)) {
      viewport.scrollLeft = 0
      return
    }
    const track = viewport.querySelector<HTMLElement>('.track')
    if (!track) return
    const w = track.offsetWidth / count
    const left = w * i
    if (left < viewport.scrollLeft || left + w > viewport.scrollLeft + viewport.clientWidth)
      viewport.scrollLeft = left + w / 2 - viewport.clientWidth / 2
  })
</script>

<div class="viewport" bind:this={viewport}>
  <div
    class="track"
    style:--n={String(count)}
    style:min-width={count * minWidth + 'px'}
    style:max-width={Math.max(count * 78, 158) + 'px'}
  >
    <div class="bars">
      <div class="baseline" style:bottom={-low * unit + '%'}></div>
      {#each items as item (item.id)}
        <div class={['bar', item.state]} style:transform={'translateX(' + item.i * 100 + '%)'}>
          <div
            class="block"
            style:height={'max(4px,' + Math.abs(item.value) * unit + '%)'}
            style:bottom={(Math.min(item.value, 0) - low) * unit + '%'}
          >
            <strong class={{ negative: item.value < 0 }}>
              {item.value}{#if item.duplicate}<sub>{item.id}</sub>{/if}
            </strong>
          </div>
        </div>
      {/each}
    </div>
    <div class="indices">
      {#each items as item}
        <div class={item.state} aria-label={'Chỉ số ' + item.i + ', giá trị ' + item.value}>{item.i}</div>
      {/each}
    </div>
  </div>
</div>
<div class="legend">
  <span class="active">Đang xét</span>
  <span class="marked">{search ? 'Phạm vi tìm' : 'Đánh dấu'}</span>
  <span class="done">{search ? 'Tìm thấy' : 'Đúng vị trí'}</span>
  {#if items.some((i) => i.duplicate)}<span class="identity">Số nhỏ là chỉ số gốc</span>{/if}
</div>

<style>
  .viewport {
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: thin;
    margin-block: auto;
    max-width: 100%;
  }
  .track {
    height: 272px;
    position: relative;
    margin: auto;
  }
  .bars {
    position: absolute;
    inset: 35px 0 63px;
  }
  .baseline {
    position: absolute;
    inset-inline: 0;
    height: 1px;
    background: var(--border);
  }
  .bar {
    position: absolute;
    width: calc(100% / var(--n));
    height: 100%;
    transition: transform 0.27s cubic-bezier(0.2, 0.75, 0.25, 1);
    will-change: transform;
  }
  .idle {
    --color: light-dark(#9886f3, #8676dc);
  }
  .active {
    --color: var(--solid);
  }
  .marked {
    --color: light-dark(#f09a39, #f9ae57);
  }
  .done {
    --color: light-dark(#12af92, #32cba8);
  }
  .error {
    --color: var(--red);
  }
  .block {
    position: absolute;
    background: linear-gradient(to top, var(--color), color-mix(in srgb, var(--color) 83%, white));
    inset-inline: 10%;
    border-radius: 6px;
    min-width: 10px;
  }
  .active .block,
  .error .block {
    outline: 2px solid var(--ink);
    outline-offset: 2px;
  }
  strong {
    position: absolute;
    left: 50%;
    transform: translateX(-50%);
    bottom: calc(100% + 8px);
    font: 700 16px var(--mono);
    white-space: nowrap;
  }
  strong.negative {
    bottom: auto;
    top: calc(100% + 8px);
  }
  sub {
    font-size: 10px;
    color: var(--muted);
  }
  .indices {
    position: absolute;
    inset: auto 0 0;
    display: flex;
  }
  .indices div {
    flex: 1;
    font: 500 12px/24px var(--mono);
    color: var(--muted);
    text-align: center;
  }
  .indices div:not(.idle) {
    color: var(--ink);
    font-weight: 700;
    background: color-mix(in srgb, var(--color) 14%, transparent);
    border-radius: 6px;
  }
  .legend {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px 22px;
    margin: 20px 0 2px;
    color: var(--muted);
    font-size: 12px;
  }
  .legend span {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .legend span:not(.identity)::before {
    content: '';
    width: 10px;
    height: 10px;
    background: var(--color);
    border-radius: 3px;
  }
  @media (max-width: 720px) {
    .track {
      height: 210px;
    }
    .legend {
      gap: 6px 10px;
    }
    strong {
      font-size: 14px;
    }
  }

  @media (min-width: 881px) and (max-height: 860px) {
    .track {
      height: 212px;
    }
    .legend {
      margin-top: 10px;
    }
  }
  @media (max-width: 420px) {
    .track {
      height: 186px;
    }
    .legend {
      margin: 9px 0 0;
      gap: 5px 8px;
      font-size: 11px;
    }
  }
</style>
