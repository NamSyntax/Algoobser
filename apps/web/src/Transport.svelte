<script lang="ts">
  import { SkipBack, SkipForward, ChevronLeft, ChevronRight, Play, Pause, RotateCcw } from '@lucide/svelte'
  import type { Player } from './player.svelte'
  let { player: p }: { player: Player } = $props()
  function keyboard(e: KeyboardEvent) {
    if (e.defaultPrevented || e.metaKey || e.ctrlKey || e.altKey || document.querySelector('dialog[open]'))
      return
    if (e.target instanceof HTMLElement && e.target.matches('input,textarea,select,[contenteditable]'))
      return
    switch (e.key) {
      case 'ArrowLeft':
        p.seek(p.pos - 1)
        break
      case 'ArrowRight':
        p.seek(p.pos + 1)
        break
      case 'Home':
        p.seek(0)
        break
      case 'End':
        p.seek(p.last)
        break
      case ' ':
        if (e.target instanceof HTMLButtonElement) return
        p.toggle()
        break
      default:
        return
    }
    e.preventDefault()
  }
</script>

<svelte:window onkeydown={keyboard} />
<svelte:document
  onvisibilitychange={() => {
    if (document.hidden) p.playing = false
  }}
/>
<div class="transport">
  <div class="seek">
    <output>Bước <b>{p.pos}</b> / {p.last}</output>
    <input
      aria-label="Tua đến bước"
      type="range"
      min={0}
      max={p.last}
      value={p.pos}
      oninput={(e) => p.seek(e.currentTarget.valueAsNumber)}
      style:--progress={(100 * p.pos) / (p.last || 1) + '%'}
    />
  </div>
  <div class="controls">
    <div class="buttons">
      <button
        class="icon"
        aria-label="Về đầu"
        title="Về đầu (Home)"
        disabled={p.pos === 0 && !p.playing}
        onclick={() => p.seek(0)}
      >
        <SkipBack size={17} />
      </button>
      <button
        class="icon"
        aria-label="Lùi một bước"
        title="Lùi một bước (←)"
        disabled={p.pos === 0}
        onclick={() => p.seek(p.pos - 1)}
      >
        <ChevronLeft size={21} />
      </button>
      <button
        class="icon primary"
        title="Phát hoặc tạm dừng"
        aria-label={p.playing ? 'Tạm dừng' : p.pos === p.last ? 'Phát lại' : 'Phát'}
        onclick={p.toggle}
      >
        {#if p.playing}<Pause size={18} fill="currentColor" />{:else if p.pos === p.last}<RotateCcw
            size={19}
          />{:else}<Play size={18} fill="currentColor" />{/if}
      </button>
      <button
        class="icon"
        aria-label="Tiến một bước"
        title="Tiến một bước (→)"
        disabled={p.pos === p.last}
        onclick={() => p.seek(p.pos + 1)}
      >
        <ChevronRight size={21} />
      </button>
      <button
        class="icon"
        aria-label="Về cuối"
        title="Về cuối (End)"
        disabled={p.pos === p.last}
        onclick={() => p.seek(p.last)}
      >
        <SkipForward size={17} />
      </button>
    </div>
    <select bind:value={p.speed} aria-label="Tốc độ phát" title="Tốc độ phát">
      {#each [0.25, 0.5, 1, 1.5, 2, 4, 8, 16] as s}<option value={s}>{s}×</option>{/each}
    </select>
  </div>
</div>

<style>
  .transport {
    padding: 11px 20px 16px;
    border-top: 1px solid var(--border);
  }
  .seek,
  .controls,
  .buttons {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .seek {
    margin-bottom: 8px;
  }
  .controls {
    justify-content: center;
    position: relative;
  }
  .buttons {
    gap: 6px;
  }
  .buttons .icon {
    color: var(--ink);
  }
  output {
    font-size: 12px;
    font-weight: 650;
    color: var(--muted);
    white-space: nowrap;
    font-variant-numeric: tabular-nums;
  }
  output b {
    color: var(--ink);
  }
  .buttons .primary,
  .buttons .primary:hover:not(:disabled) {
    width: 43px;
    height: 43px;
    color: white;
    border-radius: 50%;
    background: var(--solid);
  }
  .buttons .primary:hover:not(:disabled) {
    background: #4d34bd;
  }
  select {
    position: absolute;
    right: 0;
    background: var(--soft);
    border-radius: 8px;
    padding: 7px 9px;
    font-weight: 700;
    font-size: 13px;
    border: 1px solid var(--border);
  }
  input {
    margin: 0;
    cursor: pointer;
    flex: 1;
    min-width: 0;
    height: 27px;
    appearance: none;
    background: transparent;
    --track: linear-gradient(to right, var(--solid) var(--progress), var(--border) var(--progress));
  }
  input::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: 6px;
    background: var(--track);
  }
  input::-moz-range-track {
    height: 6px;
    border-radius: 6px;
    background: var(--track);
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--solid);
    border: 2px solid white;
    box-shadow: 0 1px 5px #3332;
    margin-top: -5px;
  }
  input::-moz-range-thumb {
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--solid);
    border: 2px solid white;
  }
  @media (max-width: 1050px) {
    .buttons {
      gap: 2px;
    }
  }
  @media (max-width: 530px) {
    .transport {
      padding: 10px 12px 14px;
    }
    .buttons {
      gap: 0;
    }
    .buttons .icon {
      width: 36px;
    }
    .buttons .primary {
      width: 41px;
      margin: 0 2px;
    }
    .controls {
      justify-content: space-between;
      gap: 5px;
    }
    select {
      position: static;
      padding: 8px 4px;
    }
  }
  @media (prefers-reduced-motion: no-preference) {
    .primary {
      transition: transform 0.2s;
    }
    .primary:active {
      transform: scale(0.92);
    }
  }

  @media (min-width: 881px) and (max-height: 860px) {
    .transport {
      padding: 6px 16px 10px;
    }
    .seek {
      margin-bottom: 3px;
    }
  }
</style>
