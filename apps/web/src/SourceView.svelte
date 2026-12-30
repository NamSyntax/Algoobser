<script lang="ts">
  import { Check, CodeXml, Copy, Maximize2, X } from '@lucide/svelte'
  import { onDestroy } from 'svelte'
  import type { Frame } from './types'

  let {
    code,
    frames,
    pos,
    seek,
  }: {
    code: string[]
    frames: Frame[]
    pos: number
    seek: (at: number) => void
  } = $props()

  let inline: HTMLDivElement
  let expanded: HTMLDivElement
  let dialog: HTMLDialogElement
  let open = $state(false)
  let copied = $state<'ok' | 'error' | null>(null)
  let reset: ReturnType<typeof setTimeout>
  const current = $derived(frames[pos]?.line)
  const keywords = new Set(
    'as break const continue else false fn for if in let loop match mut pub return true use while'.split(
      ' ',
    ),
  )

  // Keep the excerpt as text nodes, including strings, indentation and comments.
  function tokenize(line: string) {
    const tokens: { text: string; kind: string }[] = []
    const words = /\/\/.*$|"(?:[^"\\]|\\.)*"|\b\d[\d_]*(?:\.\d+)?\b|\b[a-zA-Z_]\w*!?/g
    let cursor = 0
    for (const match of line.matchAll(words)) {
      const text = match[0]
      const start = match.index
      let kind: string
      if (text.startsWith('//')) kind = 'comment'
      else if (text.startsWith('"')) kind = 'string'
      else if (/^\d/.test(text)) kind = 'number'
      else if (keywords.has(text)) kind = 'keyword'
      else if (/^[A-Z]|^(?:[ui](?:size|8|16|32|64|128)|bool|str)$/.test(text)) kind = 'type'
      else if (text.endsWith('!') || line[start + text.length] === '(') kind = 'call'
      else continue
      if (cursor < start) tokens.push({ text: line.slice(cursor, start), kind: '' })
      tokens.push({ text, kind })
      cursor = start + text.length
    }
    if (cursor < line.length) tokens.push({ text: line.slice(cursor), kind: '' })
    return tokens
  }

  const rows = $derived.by(() => {
    const result = code.map((line, i) => ({
      line: i + 1,
      indent: line.slice(0, line.length - line.trimStart().length),
      tokens: tokenize(line.trimStart()),
      hits: [] as number[],
    }))
    frames.forEach((frame, step) => result[frame.line - 1]?.hits.push(step))
    return result.map((row) => ({
      ...row,
      title:
        row.hits.length === 1
          ? 'Tới bước thực thi dòng này'
          : 'Tới lần thực thi tiếp theo · ' + row.hits.length + ' lượt',
    }))
  })

  function reveal(view: HTMLDivElement, row: HTMLElement) {
    // scrollIntoView would also scroll the document while the player runs.
    const area = view.getBoundingClientRect()
    const line = row.getBoundingClientRect()
    if (line.top < area.top + 6 || line.bottom > area.top + view.clientHeight - 6) {
      view.scrollTop += line.top - area.top - (view.clientHeight - line.height) / 2
    }
    const text = row.querySelector('.text')!.getBoundingClientRect()
    const gutter = row.querySelector('.gutter')!.getBoundingClientRect()
    const start = text.left - gutter.right - 12
    const width = view.clientWidth - gutter.width - 24
    if (start < 0 || start + text.width > width) {
      view.scrollLeft += start - Math.max(0, width - text.width)
    }
  }

  $effect(() => {
    const viewport = open ? expanded : inline
    const line = viewport.querySelector<HTMLElement>('[data-line="' + current + '"]')
    if (line) reveal(viewport, line)
  })

  function navigate(event: KeyboardEvent) {
    if (event.altKey || event.metaKey || event.ctrlKey) return
    const viewport = open ? expanded : inline
    if (event.key === 'Enter' || event.key === ' ') {
      event.stopPropagation()
      return
    }
    if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
      event.stopPropagation()
      event.preventDefault()
      viewport.scrollLeft += event.key === 'ArrowLeft' ? -72 : 72
      return
    }
    if (!['ArrowUp', 'ArrowDown', 'Home', 'End'].includes(event.key)) return
    event.preventDefault()
    event.stopPropagation()
    const lines = Array.from(viewport.querySelectorAll('button'))
    const at = lines.indexOf(event.currentTarget as HTMLButtonElement)
    const next =
      event.key === 'Home'
        ? 0
        : event.key === 'End'
          ? lines.length - 1
          : at + (event.key === 'ArrowDown' ? 1 : -1)
    if (lines[next]) {
      lines[next].focus({ preventScroll: true })
      reveal(viewport, lines[next])
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(code.join('\n'))
      copied = 'ok'
    } catch {
      copied = 'error'
    }
    clearTimeout(reset)
    reset = setTimeout(() => (copied = null), 2200)
  }

  onDestroy(() => clearTimeout(reset))
</script>

{#snippet header(zoom: boolean)}
  <header>
    <CodeXml size={18} color="var(--accent)" aria-hidden="true" />
    <h3>Mã nguồn</h3>
    <span class="language">Rust</span>
    <button class="icon copy" title="Sao chép đoạn mã" aria-label="Sao chép đoạn mã" onclick={copy}>
      {#if copied === 'ok'}<Check size={17} color="var(--green)" />{:else}<Copy size={16} />{/if}
    </button>
    {#if zoom}
      <button class="icon" title="Đóng" aria-label="Đóng mã nguồn" onclick={() => dialog.close()}>
        <X size={19} />
      </button>
    {:else}
      <button
        class="icon"
        title="Mở rộng mã nguồn"
        aria-label="Mở rộng mã nguồn"
        onclick={() => {
          open = true
          dialog.showModal()
        }}
      >
        <Maximize2 size={16} />
      </button>
    {/if}
  </header>
{/snippet}

{#snippet listing()}
  <div class="lines">
    {#each rows as row}
      {#snippet content()}
        <span class="gutter" aria-hidden="true">{row.line}</span>
        <code>
          {row.indent}<span class="text">
            {#each row.tokens as token}<span class={token.kind}>{token.text}</span>{/each}
          </span>
        </code>
      {/snippet}
      {#if row.hits.length}
        <button
          class={['line', { active: current === row.line }]}
          data-line={row.line}
          aria-current={current === row.line ? 'step' : undefined}
          title={row.title}
          aria-label={'Dòng ' + row.line + ', ' + code[row.line - 1] + '. ' + row.title}
          onclick={() => seek(row.hits.find((step) => step > pos) ?? row.hits[0])}
          onkeydown={navigate}
        >
          {@render content()}
        </button>
      {:else}
        <div class="line">{@render content()}</div>
      {/if}
    {/each}
  </div>
{/snippet}

{#snippet footer()}
  <footer>
    <span role="status" class={{ failed: copied === 'error' }}>
      {#if copied === 'ok'}
        Đã sao chép đoạn mã
      {:else if copied === 'error'}
        Trình duyệt chặn sao chép
      {:else}
        Chọn dòng có <span class="dot" aria-hidden="true"></span><span class="sr-only">dấu chấm</span> để tua
      {/if}
    </span>
    <span>Dòng {current}/{code.length}</span>
  </footer>
{/snippet}

<section class="pane source" aria-label="Trích đoạn mã nguồn Rust">
  {@render header(false)}
  <div class="area">
    <div class="viewport" bind:this={inline}>{@render listing()}</div>
  </div>
  {@render footer()}
</section>

<dialog aria-label="Trích đoạn mã nguồn Rust" bind:this={dialog} onclose={() => (open = false)}>
  {@render header(true)}
  <div class="area">
    <div class="viewport" bind:this={expanded}>
      {#if open}{@render listing()}{/if}
    </div>
  </div>
  {@render footer()}
</dialog>

<style>
  .source,
  dialog[open] {
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
  }
  .source {
    min-height: 390px;
  }
  dialog {
    width: min(880px, 94%);
    height: min(790px, 90dvh);
    padding: 0;
  }
  header,
  footer {
    display: flex;
    align-items: center;
    flex-shrink: 0;
  }
  header {
    gap: 9px;
    padding: 10px 12px 10px 18px;
    border-bottom: 1px solid var(--border);
  }
  h3 {
    font-size: 16px;
  }
  .language {
    font: 600 11px/1.6 var(--mono);
    color: var(--muted);
    background: var(--soft);
    padding: 2px 7px;
    border-radius: 6px;
  }
  .copy {
    margin-left: auto;
  }
  .icon {
    width: 33px;
    height: 33px;
  }
  .icon + .icon {
    margin-left: -6px;
  }
  .area {
    position: relative;
    flex: 1;
    min-height: 0;
  }
  .viewport {
    position: absolute;
    inset: 0;
    overflow: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--border) transparent;
  }
  .lines {
    padding: 12px 0;
    min-width: 100%;
    width: max-content;
  }
  .line {
    --row: var(--surface);
    display: flex;
    align-items: center;
    width: 100%;
    font: 500 13px/26px var(--mono);
    min-height: 26px;
    white-space: pre;
    text-align: left;
    background: var(--row);
    transition: none;
  }
  dialog .line {
    font-size: 14px;
    line-height: 29px;
  }
  button.line:not(.active):hover {
    --row: var(--soft);
  }
  .line:focus-visible {
    outline-offset: -2px;
    outline-width: 2px;
  }
  .line.active {
    --row: var(--tint);
  }
  .gutter {
    display: inline-block;
    position: sticky;
    left: 0;
    width: 47px;
    flex-shrink: 0;
    text-align: right;
    padding-right: 9px;
    color: var(--muted);
    font-size: 12px;
    background: var(--row);
    border-right: 1px solid var(--border);
    user-select: none;
  }
  .line.active .gutter {
    color: var(--accent);
    font-weight: 700;
    box-shadow: inset 3px 0 var(--accent);
  }
  .dot,
  button.line .gutter::before {
    display: inline-block;
    width: 5px;
    height: 5px;
    background: var(--accent);
    border-radius: 50%;
  }
  button.line .gutter::before {
    content: '';
    position: absolute;
    left: 9px;
    top: 50%;
    transform: translateY(-50%);
    opacity: 0.65;
  }
  button.line.active .gutter::before {
    width: 0;
    height: 0;
    background: transparent;
    border-radius: 0;
    border: 4px solid transparent;
    border-left: 6px solid currentColor;
    opacity: 1;
  }
  code {
    padding: 0 12px;
  }
  .keyword {
    color: var(--accent);
    font-weight: 600;
  }
  .call {
    color: light-dark(#175cac, #88c2ff);
  }
  .type,
  .string {
    color: var(--green);
  }
  .number {
    color: var(--orange);
  }
  .comment {
    color: var(--muted);
    font-style: italic;
  }
  footer {
    justify-content: space-between;
    gap: 6px;
    padding: 11px 16px;
    border-top: 1px solid var(--border);
    color: var(--muted);
    font-size: 12px;
  }
  footer > span:last-child {
    font-family: var(--mono);
    white-space: nowrap;
  }
  .dot {
    vertical-align: middle;
    margin: 0 1px;
  }
  .failed {
    color: var(--red);
  }
  @media (max-width: 880px) {
    .source {
      height: 320px;
      min-height: 0;
    }
    header {
      padding: 8px 11px 8px 15px;
      gap: 7px;
    }
    .icon {
      width: 38px;
      height: 38px;
    }
    .line {
      min-height: 29px;
    }
  }
</style>
