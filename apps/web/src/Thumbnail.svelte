<script lang="ts">
  import type { Lesson } from './types'
  let { lesson }: { lesson: Lesson } = $props()
  const seed = $derived(lesson.id.split('').reduce((n, c) => n + c.charCodeAt(0), 0))
  const bars = $derived(
    lesson.id === 'quick-sort'
      ? [3, 5, 7, 2, 9, 6, 4, 8, 5]
      : Array.from({ length: 9 }, (_, i) => 2 + ((seed * i + 3 * i * i + seed) % 8)),
  )
  const nodes = [
    [22, 50],
    [71, 17],
    [74, 80],
    [121, 46],
    [169, 20],
    [168, 80],
    [217, 52],
  ]
  const edges = [
    [0, 1],
    [0, 2],
    [1, 3],
    [1, 4],
    [2, 3],
    [2, 5],
    [3, 4],
    [3, 5],
    [4, 6],
    [5, 6],
  ]
  const groups = [
    [0, 2, 7, 9],
    [1, 4, 6, 8],
    [0, 3, 8],
    [1, 5, 9],
  ]
  const route = $derived(groups[seed % groups.length])
  const target = $derived(lesson.id === 'binary-search' ? 3 : 1 + (seed % 5))
</script>

<svg viewBox="0 0 240 100" aria-hidden="true" fill="none">
  {#if lesson.category === 'sort'}
    {#each bars as height, i}
      <rect
        x={23 + i * 22}
        y={84 - height * 7}
        width="15"
        height={height * 7}
        rx="4"
        fill="currentColor"
        opacity={i === 4 ? 1 : 0.26 + i * 0.062}
      />
    {/each}
    <path
      d="M74 35Q93 11 114 13M107 8L115 13 107 19"
      stroke="currentColor"
      stroke-width="2"
      stroke-linejoin="round"
      stroke-linecap="round"
    />
  {:else if lesson.category === 'search'}
    {#each [2, 5, 8, 12, 16, 23, 38] as n, i}
      <rect
        x={10 + i * 32}
        y="40"
        width="28"
        height="30"
        rx="6"
        fill={i === target ? 'currentColor' : 'var(--surface)'}
        stroke="currentColor"
        stroke-opacity={i === target ? 1 : 0.38}
        stroke-width="1.5"
      />
      <text x={24 + i * 32} y="60" text-anchor="middle" fill={i === target ? 'white' : 'var(--tone)'}>
        {n}
      </text>
    {/each}
    <path
      transform={'translate(' + (24 + target * 32) + ',0)'}
      d="M0 13V32M-6 25L0 32L6 25"
      stroke="currentColor"
      stroke-width="2.7"
      stroke-linecap="round"
    />
    <path d="M24 76v6h192v-6" stroke="currentColor" stroke-dasharray="4 4" opacity=".7" />
  {:else if lesson.category === 'graph'}
    {#each edges as [a, b], i}
      <line
        x1={nodes[a][0]}
        y1={nodes[a][1]}
        x2={nodes[b][0]}
        y2={nodes[b][1]}
        stroke="currentColor"
        stroke-opacity={route.includes(i) ? 1 : 0.37}
        stroke-width={route.includes(i) ? 3 : 2}
      />
    {/each}
    {#each nodes as [cx, cy], i}
      <circle
        {cx}
        {cy}
        r="10"
        stroke="currentColor"
        stroke-width="2.5"
        fill={route.some((e) => edges[e].includes(i)) ? 'currentColor' : 'var(--surface)'}
      />
      <circle {cx} {cy} r="3" fill={route.some((e) => edges[e].includes(i)) ? '#ffffff' : 'currentColor'} />
    {/each}
  {:else if lesson.id === 'fibonacci'}
    {#each [1, 1, 2, 3, 5, 8] as n, i}
      <circle
        cx={22 + i * 39}
        cy="57"
        r="16"
        stroke="currentColor"
        stroke-opacity=".5"
        stroke-width="1.5"
        fill={i === 5 ? 'currentColor' : 'var(--surface)'}
      />
      <text x={22 + i * 39} y="62" text-anchor="middle" fill={i === 5 ? 'white' : 'var(--tone)'}>{n}</text>
    {/each}
    <path
      d="M139 36C142 6 212 6 217 36M178 36Q181 14 217 36M208 33L218 37 219 27"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
    />
  {:else}
    {#each Array(32) as _, i}
      <rect
        x={34 + (i % 8) * 22}
        y={8 + Math.floor(i / 8) * 22}
        width="18"
        height="18"
        rx="4"
        fill="currentColor"
        opacity={(i + seed) % 7 === 0 ? 1 : i < (seed % 19) + 11 ? 0.5 : 0.19}
      />
    {/each}
  {/if}
</svg>

<style>
  svg {
    width: min(76%, 240px);
    height: auto;
    max-height: 96px;
    font: 650 14px var(--mono);
    transition: transform 0.25s;
  }
  :global(.lesson-card:hover) svg {
    transform: translateY(-3px);
  }
</style>
