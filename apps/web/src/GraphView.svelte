<script lang="ts">
  import type { Frame } from './types'

  type Point = [number, number]
  type Link = [id: number, from: number, to: number, cost: number]
  type Diagram = {
    xy: Point[]
    links: Link[]
    directed: boolean
    weighted: boolean
    edges: number[]
    focus: number | null
    metric: string
    rowName: string
    row: number[]
  }

  let { frame }: { frame: Frame; input?: number[]; target?: number } = $props()
  const data = $derived(frame.extra as Diagram)
  const failed = $derived(frame.kind === 'error')
  const complete = $derived(frame.kind === 'finish')
  const label = (cost: number) => (cost === 2_147_483_647 ? '∞' : String(cost))

  // Each segment has its own tip, so multiple diagrams can share a document.
  function segment([x, y]: Point, [x2, y2]: Point, directed: boolean) {
    const length = Math.hypot(x2 - x, y2 - y)
    const dx = (x2 - x) / length
    const dy = (y2 - y) / length
    const end = directed ? 39 : 21
    const ex = x2 - end * dx
    const ey = y2 - end * dy
    return {
      x1: x + 21 * dx,
      y1: y + 21 * dy,
      x2: ex,
      y2: ey,
      tip: [
        [ex + 12 * dx, ey + 12 * dy],
        [ex - 6 * dy, ey + 6 * dx],
        [ex + 6 * dy, ey - 6 * dx],
      ].join(' '),
      middle: 'translate(' + (x + x2) / 2 + ',' + (y + y2) / 2 + ')',
    }
  }

  const links = $derived(
    data.links.map(([id, from, to, cost]) => ({
      id,
      cost,
      line: segment(data.xy[from], data.xy[to], data.directed),
      chosen: data.edges.includes(id),
      current: data.focus === id,
    })),
  )
  const nodes = $derived(
    data.xy.map(([x, y], node) => ({
      x,
      y,
      node,
      current: frame.active.includes(node),
      chosen: frame.done.includes(node),
      pending: !frame.done.includes(node) && frame.marked.includes(node),
    })),
  )
  const description = $derived.by(() => {
    const links = data.links.map(([, u, v, w]) =>
      [u, data.directed ? 'đến' : 'nối', v, data.weighted ? 'trọng số ' + w : ''].join(' '),
    )
    return [
      frame.message,
      data.directed ? 'Đồ thị có hướng.' : 'Đồ thị vô hướng.',
      links.length ? links.join(', ') + '.' : 'Không có cạnh.',
      data.metric && data.metric + ' theo thứ tự đỉnh từ 0 đến 7 là ' + frame.values.map(label).join(', '),
    ]
      .filter(Boolean)
      .join(' ')
  })
</script>

<div class="graph">
  <svg role="img" aria-label={description} viewBox="0 -6 560 300">
    {#each links as { id, cost, line, chosen, current } (id)}
      <g class={['link', { chosen, current, invalid: failed && current }]}>
        <line x1={line.x1} y1={line.y1} x2={line.x2} y2={line.y2} />
        {#if data.directed}
          <polygon fill="currentColor" points={line.tip} />
        {/if}
        {#if data.weighted}
          <g transform={line.middle}>
            <rect x="-18" y="-14" width="36" height="28" rx="8" />
            <text y="7">{cost}</text>
          </g>
        {/if}
      </g>
    {/each}

    {#each nodes as { x, y, node, current, chosen, pending } (node)}
      <g
        class={['vertex', { chosen, current, pending, invalid: failed && current }]}
        transform={'translate(' + x + ',' + y + ')'}
      >
        {#if current || pending}
          <circle class="halo" r="28" />
        {/if}
        <circle class="disc" r="22" />
        <text class="id" y="8">{node}</text>
        {#if data.metric}
          <g class="metric" transform={'translate(0,' + (y <= 144 ? -47 : 47) + ')'}>
            <rect x="-24" y="-14" width="48" height="28" rx="9" />
            <text y="7">{label(frame.values[node])}</text>
          </g>
        {/if}
      </g>
    {/each}
  </svg>

  {#if data.rowName}
    <div class="sequence">
      <span>{data.rowName}</span>
      {#each data.row as node, i (i)}
        {#if complete && i > 0 && data.rowName === 'Đường đi'}
          <span aria-hidden="true">→</span>
        {/if}
        <b class={{ finished: complete }}>{node}</b>
      {:else}
        <span>∅</span>
      {/each}
    </div>
  {/if}

  <div class="legend">
    {#if data.metric}<span><b>#</b>{data.metric}</span>{/if}
    {#if !complete}
      <span><i class={{ failed }}></i>{failed ? 'Lỗi' : 'Đang xét'}</span>
      {#if frame.marked.length}
        <span><i class="queued"></i>Đang chờ</span>
      {/if}
    {/if}
    <span><i class="selected"></i>{complete ? 'Kết quả' : 'Đã chọn'}</span>
  </div>
</div>

<style>
  .graph {
    width: 100%;
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 10px;
    font-variant-numeric: tabular-nums;
    color: var(--ink);
  }
  svg {
    display: block;
    width: min(100%, 495px);
    text-anchor: middle;
    font-size: 20px;
    font-weight: 650;
  }
  text {
    fill: var(--ink);
  }
  .link,
  .vertex {
    color: color-mix(in srgb, var(--muted) 45%, var(--surface));
    --wash: var(--surface);
    --edge-size: 3;
  }
  .chosen {
    color: var(--green);
    --wash: color-mix(in srgb, var(--green) 13%, var(--surface));
    --edge-size: 5;
  }
  .pending {
    color: var(--orange);
    --wash: color-mix(in srgb, var(--orange) 9%, var(--surface));
  }
  .current {
    color: var(--accent);
    --wash: var(--tint);
    --edge-size: 6;
  }
  .invalid {
    color: var(--red);
    --wash: color-mix(in srgb, var(--red) 10%, var(--surface));
  }
  .link line {
    stroke: currentColor;
    stroke-width: var(--edge-size);
    stroke-linecap: round;
  }
  .link rect {
    fill: var(--wash);
    stroke: currentColor;
    stroke-width: 1.4;
  }
  .disc {
    fill: var(--wash);
    stroke: currentColor;
    stroke-width: 3;
  }
  .halo {
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-dasharray: 5 4;
  }
  .current .halo {
    stroke-dasharray: none;
  }
  .id {
    font-size: 23px;
    font-weight: 750;
  }
  .metric rect {
    fill: var(--soft);
  }
  .metric text {
    font-weight: 600;
  }
  .sequence,
  .legend,
  .legend span {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    color: var(--muted);
    font-size: 12px;
    gap: 5px;
  }
  .sequence {
    min-height: 24px;
  }
  .sequence span:first-child {
    margin-right: 5px;
  }
  .sequence b {
    display: grid;
    place-items: center;
    min-width: 24px;
    height: 24px;
    border-radius: 6px;
    background: var(--tint);
    color: var(--accent);
  }
  .sequence b.finished {
    background: color-mix(in srgb, var(--green) 12%, var(--surface));
    color: var(--ink);
  }
  .legend {
    gap: 5px 16px;
  }
  .legend b {
    width: 17px;
    border-radius: 4px;
    text-align: center;
    background: var(--soft);
  }
  .legend i {
    display: block;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    border: 2px solid var(--accent);
    background: var(--tint);
  }
  .legend .failed {
    border-color: var(--red);
    background: none;
  }
  .legend .queued {
    border: 2px dashed var(--orange);
    background: none;
  }
  .legend .selected {
    border-color: var(--green);
    background: color-mix(in srgb, var(--green) 14%, var(--surface));
  }
  @media (prefers-reduced-motion: no-preference) {
    .link,
    .vertex,
    .disc {
      transition:
        color 110ms,
        fill 110ms;
    }
  }

  @media (min-width: 881px) and (max-height: 860px) {
    svg {
      width: min(100%, 385px);
    }
    .graph {
      gap: 5px;
    }
  }
  @media (max-width: 400px) {
    .graph {
      min-height: 236px;
      gap: 6px;
    }
  }
</style>
