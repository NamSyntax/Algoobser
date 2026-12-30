<script lang="ts">
  import { ArrowRight, ChevronLeft, ChevronRight, Sparkles } from '@lucide/svelte'
  import type { Lesson } from './types'
  let { lessons }: { lessons: Lesson[] } = $props()
  const picks = ['quick-sort', 'dijkstra', 'fibonacci']
  let slide = $state(0)
  const selected = $derived(lessons.find((l) => l.id === picks[slide])!)
  const graph = [
    [38, 130],
    [121, 61],
    [132, 184],
    [213, 110],
    [295, 52],
    [305, 173],
    [399, 95],
  ]
  const edges = [
    [0, 1],
    [0, 2],
    [1, 3],
    [2, 3],
    [1, 4],
    [2, 5],
    [3, 4],
    [3, 5],
    [4, 6],
    [5, 6],
  ]
</script>

<section class="feature" aria-label="Thuật toán nổi bật">
  <div class="copy" aria-live="polite">
    <div class="eyebrow"><Sparkles size={16} fill="currentColor" /> Thuật toán nổi bật</div>
    <h2>{selected.name}</h2>
    <p>{selected.summary}</p>
    <a href={'#/' + selected.id}>Khám phá ngay <ArrowRight size={17} /></a>
  </div>
  <div class="art" aria-hidden="true">
    {#key slide}
      <svg viewBox="0 0 480 254" fill="none" class="scene">
        <defs>
          <linearGradient id="front" x1="0" y1="0" x2=".18" y2="1">
            <stop stop-color="#edeaff" /><stop offset="1" stop-color="#9271f3" />
          </linearGradient>
          <linearGradient id="side" x1="1" y1="0" x2="0" y2="1">
            <stop stop-color="#ad90ff" /><stop offset="1" stop-color="#7047d9" />
          </linearGradient>
          <linearGradient id="pivot" x1="0" y1="0" x2=".35" y2="1">
            <stop stop-color="#bbffef" /><stop offset="1" stop-color="#45dec5" />
          </linearGradient>
          <radialGradient id="glow">
            <stop stop-color="#3fd9ef" stop-opacity=".35" /><stop
              offset="1"
              stop-color="#3fd9ef"
              stop-opacity="0"
            />
          </radialGradient>
        </defs>
        {#if slide === 1}
          {#each edges as [a, b], e}
            {const active = $derived([0, 2, 7, 9].includes(e))}
            <line
              x1={graph[a][0]}
              y1={graph[a][1]}
              x2={graph[b][0]}
              y2={graph[b][1]}
              stroke={active ? '#76f4d0' : '#ecdaff80'}
              stroke-width={active ? 5 : 2}
            />
          {/each}
          {#each graph as [x, y], i}
            <circle cx={x} cy={y} r="25" fill="#ffffff22" stroke="#eee5ff55" />
            <circle cx={x} cy={y} r="19" fill={[0, 1, 3, 5, 6].includes(i) ? '#99ffe4' : '#e3dbff'} />
            <text {x} y={y + 6} fill="#463091" text-anchor="middle">{i}</text>
          {/each}
        {:else}
          {const values = $derived(slide === 0 ? selected.input : [0, 1, 1, 2, 3, 5, 8, 13, 21])}
          {#each values as v, i}
            {const hot = $derived(i === 8)}
            {const h = $derived(18 + v * (slide === 0 ? 14 : 6))}
            <g transform={'translate(' + (25 + i * 46) + ' ' + (211 - i * 3.4) + ')'}>
              {#if hot}<ellipse cy="-35" rx="73" ry="120" fill="url(#glow)" />{/if}
              <path d="M-5 2L11 11L40 0L71 5L45 15L10 23L-32 12Z" fill="#31159540" />
              <path
                d={'M0 0l24 8v-' + h + 'l-24 -8Z'}
                fill={hot ? 'url(#pivot)' : 'url(#front)'}
                stroke="#fff3"
                stroke-linejoin="round"
              />
              <path
                d={'M24 8l15 -9v-' + h + 'l-15 9Z'}
                fill={hot ? '#2accbd' : 'url(#side)'}
                stroke="#fff3"
                stroke-linejoin="round"
              />
              <path
                transform={'translate(0 -' + h + ')'}
                d="M0 0l15 -9 24 8 -15 9Z"
                fill={hot ? '#dcfff9' : '#f4efff'}
                stroke="#fff7"
                stroke-linejoin="round"
              />
              <text
                x="13"
                y={-h + 23}
                text-anchor="middle"
                fill={hot ? '#07675f' : '#5535af'}
                transform="skewY(12)"
              >
                {v}
              </text>
              {#if hot && slide === 0}
                <path d="M20 -105v-31" stroke="#baffed" stroke-dasharray="3 3" stroke-width="2" />
                <path d="M15 -109l5 5 5-5" stroke="#baffed" stroke-width="2" />
                <rect x="-12" y="-159" width="64" height="25" rx="8" fill="#36279d" stroke="#90f4df88" />
                <text x="20" y="-142" text-anchor="middle" fill="#a6ffe4" font-size="13">pivot</text>
              {/if}
            </g>
          {/each}
        {/if}
      </svg>
    {/key}
  </div>
  <div class="pager">
    <button aria-label="Gợi ý trước" onclick={() => (slide = (slide + picks.length - 1) % picks.length)}>
      <ChevronLeft size={17} />
    </button>
    {#each picks as _, i}<button
        class={['spot', { on: slide === i }]}
        aria-label={'Gợi ý ' + (i + 1)}
        aria-pressed={slide === i}
        onclick={() => (slide = i)}
      ></button>{/each}
    <button aria-label="Gợi ý tiếp" onclick={() => (slide = (slide + 1) % picks.length)}>
      <ChevronRight size={17} />
    </button>
  </div>
</section>

<style>
  .feature {
    isolation: isolate;
    position: relative;
    overflow: hidden;
    border-radius: 22px;
    color: white;
    background:
      radial-gradient(ellipse 70% 135% at 77% 0%, #9572ff99, transparent 77%),
      linear-gradient(111deg, #382486 0%, #5936c9 42%, #7850ed 100%);
    display: flex;
    align-items: center;
    padding: 32px 4%;
    min-height: 260px;
  }
  .feature::before {
    content: '';
    position: absolute;
    inset: -110% -20% -60% 29%;
    background-image:
      linear-gradient(#eee4ff29 1px, transparent 1px),
      linear-gradient(90deg, #eee4ff29 1px, transparent 1px);
    background-size: 51px 51px;
    transform: perspective(500px) rotateX(54deg) rotateZ(-25deg);
    mask-image: radial-gradient(ellipse 55% 52% at center, black, transparent);
    z-index: -1;
  }
  .copy {
    max-width: 48%;
    z-index: 1;
  }
  .eyebrow {
    display: flex;
    align-items: center;
    gap: 8px;
    color: #ede9ff;
    text-transform: uppercase;
    font-size: 11px;
    font-weight: 750;
    letter-spacing: 0.13em;
  }
  .eyebrow :global(svg) {
    color: #c4b5ff;
  }
  h2 {
    font-size: clamp(35px, 4vw, 48px);
    margin: 9px 0 5px;
    font-weight: 800;
    letter-spacing: -0.045em;
  }
  p {
    max-width: 430px;
    font-size: 15px;
    color: #f0eaff;
    line-height: 1.65;
  }
  a {
    margin-top: 23px;
    border-radius: 11px;
    display: inline-flex;
    gap: 15px;
    align-items: center;
    background: white;
    color: #4c30bc;
    font-weight: 750;
    font-size: 14px;
    padding: 12px 20px;
    box-shadow: 0 3px 12px #31198440;
  }
  a:hover {
    background: #f1ecff;
  }
  .art {
    position: absolute;
    inset: 0 6% 0 47%;
    display: grid;
    place-items: center;
  }
  .scene {
    width: 100%;
    height: 100%;
    position: absolute;
    animation: appear 0.3s ease-out;
    font: 700 16px var(--mono);
  }
  @keyframes appear {
    from {
      opacity: 0.1;
      transform: translateY(6px);
    }
  }
  .pager {
    display: flex;
    gap: 2px;
    position: absolute;
    bottom: 20px;
    right: 24px;
    align-items: center;
  }
  button {
    color: white;
    width: 30px;
    height: 30px;
    display: grid;
    place-items: center;
    border: 1px solid #ffffff61;
    border-radius: 50%;
    background: #361f9130;
  }
  button:hover {
    background: #ffffff29;
  }
  .spot {
    background: none;
    border: none;
    width: 13px;
  }
  .spot:nth-child(2) {
    margin-left: 7px;
  }
  .spot:nth-last-child(2) {
    margin-right: 7px;
  }
  .spot::before {
    content: '';
    background: #ffffff66;
    border-radius: 8px;
    width: 6px;
    height: 6px;
  }
  .spot.on::before {
    background: white;
    width: 12px;
  }
  .feature :focus-visible {
    outline-color: white;
  }
  @media (max-width: 900px) {
    .art {
      inset: 0 1% 5% 49%;
    }
    .feature {
      min-height: 240px;
      padding: 25px 4%;
    }
    .pager {
      bottom: 12px;
      right: 16px;
    }
    p {
      font-size: 14px;
    }
  }
  @media (max-width: 640px) {
    .feature {
      border-radius: 17px;
      min-height: 222px;
      padding: 22px;
      align-items: start;
    }
    .eyebrow {
      font-size: 10px;
    }
    .copy {
      max-width: 100%;
      width: 100%;
    }
    .art {
      inset: -7% -1% 38% 56%;
    }
    .feature::before {
      inset: -65% -60% 0 0;
    }
    h2 {
      font-size: clamp(25px, 6.8vw, 34px);
      margin: 10px 0 13px;
    }
    p {
      font-size: 13px;
      max-width: 320px;
      margin-bottom: 20px;
    }
    a {
      padding: 10px 14px;
      gap: 8px;
      font-size: 13px;
      margin: 0;
    }
    .pager {
      bottom: 26px;
      right: 18px;
    }
  }
  @media (max-width: 410px) {
    .art {
      inset: -11% 0 45% 60%;
    }
    .feature {
      padding: 18px;
    }
    .eyebrow {
      font-size: 9px;
    }
    p {
      margin-top: 24px;
    }
    .pager {
      right: 12px;
      bottom: 22px;
    }
    .pager .spot {
      width: 10px;
    }
    .pager .spot.on::before {
      width: 9px;
    }
  }
</style>
