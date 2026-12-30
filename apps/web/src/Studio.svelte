<script lang="ts">
  import { onMount } from 'svelte'
  import {
    ArrowLeft,
    Bookmark,
    Bug,
    ChartNoAxesColumn,
    Share2,
    SlidersHorizontal,
    Lightbulb,
    X,
    Check,
    ArrowRight,
    Braces,
    CircleHelp,
  } from '@lucide/svelte'
  import { categories, type Lesson, type Run } from './types'
  import { Player } from './player.svelte'
  import { sample, kindNames, parseRoute, shareUrl } from './run'
  import ArrayView from './ArrayView.svelte'
  import GraphView from './GraphView.svelte'
  import TableView from './TableView.svelte'
  import SourceView from './SourceView.svelte'
  import InputEditor from './InputEditor.svelte'
  import Transport from './Transport.svelte'
  import Exercise from './Exercise.svelte'

  let {
    lesson,
    hash,
    back,
    saved,
    toggle,
  }: { lesson: Lesson; hash: string; back: string; saved: boolean; toggle: (id: string) => void } = $props()
  const p = new Player()
  const frame = $derived(p.frame)
  const req = $derived(p.request)
  let editor = $state<InputEditor>()
  let shareDialog: HTMLDialogElement
  let shareValue = $state('')
  let copied = $state(false)
  let quiz: HTMLDialogElement
  let answer = $state('')
  const nextKind = $derived(p.recording?.frames[p.pos + 1]?.kind)
  const recordedKinds = $derived(Array.from(new Set(p.recording?.frames.map((f) => f.kind))))
  const choices = $derived.by(() => {
    if (!nextKind || !p.recording) return []
    const kinds = recordedKinds.filter((k) => k !== nextKind && k !== 'start')
    return [...kinds.slice(0, 2), nextKind].sort()
  })
  onMount(() => {
    try {
      const url = parseRoute(hash, lesson)
      p.load(url.req, url.step)
    } catch (e) {
      p.error = e instanceof Error ? e.message : 'Liên kết không hợp lệ.'
    }
    return () => p.close()
  })
  function apply(request: Run) {
    p.load(request)
  }
  function share() {
    if (!req) return
    p.playing = false
    shareValue = shareUrl(req, p.pos)
    copied = false
    shareDialog.showModal()
  }
  function question() {
    p.playing = false
    answer = ''
    quiz.showModal()
  }
  async function copyUrl() {
    try {
      await navigator.clipboard.writeText(shareValue)
      copied = true
    } catch {
      shareDialog.querySelector('input')?.select()
    }
  }
</script>

<a class="back" href={'#/' + back}>
  <ArrowLeft size={16} />
  {back === 'recent' ? 'Gần đây' : back === 'saved' ? 'Đã lưu' : 'Thư viện'}
</a>
<div class="heading">
  <div>
    <div class="title">
      <h1>{lesson.name}</h1>
      <span class="tag">{categories[lesson.category]}</span>
    </div>
    <div class="complexity">
      Thời gian <code>{lesson.time}</code> <span>·</span> Bộ nhớ <code>{lesson.space}</code>
    </div>
  </div>
  <div class="actions">
    <button
      class="btn"
      title={saved ? 'Bỏ lưu' : 'Lưu thuật toán'}
      aria-label={saved ? 'Bỏ lưu' : 'Lưu thuật toán'}
      aria-pressed={saved}
      onclick={() => toggle(lesson.id)}
    >
      <Bookmark size={17} fill={saved ? 'currentColor' : 'none'} />
    </button>
    <button class="btn" onclick={share} disabled={!req}><Share2 size={16} />Chia sẻ</button>
    <button
      class="btn primary"
      disabled={!req}
      onclick={() => {
        p.playing = false
        editor?.show()
      }}
    >
      <SlidersHorizontal size={16} />Chỉnh dữ liệu
    </button>
  </div>
</div>
{#if p.error}
  <div class="pane notice" role="alert">
    {p.error}
    <button class="btn" onclick={() => apply(sample(lesson))}>Tải dữ liệu mẫu</button>
  </div>
{/if}
{#if p.recording && req && frame}
  <InputEditor {lesson} request={req} {apply} bind:this={editor} />
  {#if lesson.bug}<Exercise player={p} {lesson} />{/if}
  <div class="workspace" aria-busy={p.loading}>
    <section class="pane stage">
      <header>
        <ChartNoAxesColumn color="var(--accent)" size={18} />
        <h2>Mô phỏng</h2>
        {#if lesson.category === 'search'}<span class="target">Tìm {req.target}</span>{/if}
        {#if lesson.bug}
          <button
            class={['exercise', { enabled: req.bug }]}
            aria-pressed={req.bug}
            onclick={() => p.load({ ...req, bug: !req.bug }, req.bug ? 0 : 'end')}
          >
            <Bug size={16} />{req.bug ? 'Bản chuẩn' : 'Thử bản lỗi'}
          </button>
        {/if}
      </header>
      <div class={['visual', { fast: p.playing && p.speed > 2 }]}>
        {#if lesson.category === 'graph'}
          <GraphView {frame} />
        {:else if lesson.category === 'dp'}
          <TableView {frame} />
        {:else}
          <ArrayView {frame} search={lesson.category === 'search'} />
        {/if}
      </div>
      <div class="variables">
        <Braces size={17} />
        {#each frame.vars as [name, value]}
          <code>{name} = <b>{value}</b></code>
        {:else}<span>Chưa có biến</span>{/each}
      </div>
      <div class={['status', frame.kind]} role="status">
        <b>{kindNames[frame.kind] ?? frame.kind}</b>
        <p>{frame.message}</p>
      </div>
      <Transport player={p} />
    </section>
    <SourceView code={p.recording.code} frames={p.recording.frames} pos={p.pos} seek={p.seek} />
  </div>
  <div class="lesson pane">
    <div class="about">
      <h2><Lightbulb color="var(--accent)" size={18} />Ý tưởng</h2>
      <p>{lesson.idea}</p>
    </div>
    {#if choices.length > 1}
      <button class="btn" onclick={question}><CircleHelp size={16} />Dự đoán bước tiếp</button>
    {/if}
  </div>
{:else if !p.error}
  <div class="pane notice" role="status">Đang tải mô phỏng…</div>
{/if}

<dialog bind:this={shareDialog} aria-label="Chia sẻ bước">
  <div class="dialog-title">
    <h2>Chia sẻ bước {p.pos}</h2>
    <button class="icon" aria-label="Đóng" onclick={() => shareDialog.close()}><X size={17} /></button>
  </div>
  <p>Liên kết chứa dữ liệu hiện tại và mở {lesson.name} ở đúng bước bạn đang xem.</p>
  <input readonly aria-label="Liên kết" value={shareValue} onclick={(e) => e.currentTarget.select()} />
  <button class="btn primary" onclick={copyUrl}>
    {#if copied}<Check size={16} />Đã sao chép{:else}Sao chép liên kết{/if}
  </button>
</dialog>
<dialog bind:this={quiz} aria-label="Dự đoán bước tiếp">
  <div class="dialog-title">
    <h2>Thao tác nào sẽ diễn ra tiếp?</h2>
    <button class="icon" aria-label="Đóng" onclick={() => quiz.close()}><X size={17} /></button>
  </div>
  <p>{frame?.message}</p>
  <div class="options">
    {#each choices as choice}
      <button class="btn" aria-pressed={choice === answer} onclick={() => (answer = choice)}>
        {kindNames[choice] ?? choice}
      </button>
    {/each}
  </div>
  {#if answer && nextKind}
    <p role="status">
      {answer === nextKind
        ? 'Chính xác!'
        : 'Bước tiếp theo là “' + (kindNames[nextKind] ?? nextKind) + '”.'}
      {p.recording?.frames[p.pos + 1].message}
    </p>
    <button
      class="btn primary"
      onclick={() => {
        quiz.close()
        p.seek(p.pos + 1)
      }}
    >
      Xem bước tiếp <ArrowRight size={16} />
    </button>
  {/if}
</dialog>

<style>
  .back,
  .heading,
  .actions,
  .title,
  .complexity,
  .lesson,
  h2,
  header,
  .variables,
  .notice,
  .options,
  .exercise {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .back {
    width: fit-content;
    color: var(--muted);
    font-size: 13px;
    font-weight: 650;
    gap: 7px;
  }
  .back:hover {
    color: var(--accent);
  }
  .heading,
  .lesson,
  .notice {
    justify-content: space-between;
    flex-wrap: wrap;
  }
  .heading {
    margin: 12px 0 23px;
    gap: 16px;
  }
  .title,
  .complexity,
  .actions,
  .options {
    flex-wrap: wrap;
  }
  .tag,
  .target {
    color: var(--accent);
    background: var(--tint);
    padding: 4px 10px;
    border-radius: 8px;
    font-size: 12px;
    font-weight: 700;
  }
  .complexity {
    font-size: 13px;
    color: var(--muted);
    margin-top: 7px;
    gap: 7px;
  }
  code {
    color: var(--ink);
    font-size: 13px;
  }
  .btn[aria-pressed='true'] {
    background: var(--tint);
    color: var(--accent);
    border-color: var(--accent);
  }
  .workspace {
    display: grid;
    gap: 18px;
    grid-template-columns: minmax(0, 1.55fr) minmax(320px, 1fr);
  }
  .stage {
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  header {
    padding: 10px 20px;
    min-height: 54px;
    border-bottom: 1px solid var(--border);
  }
  h2 {
    font-size: 16px;
  }
  .exercise {
    margin-left: auto;
    font-size: 13px;
    font-weight: 700;
    color: var(--accent);
    border-radius: 8px;
    padding: 7px;
    gap: 6px;
  }
  .exercise:hover,
  .exercise.enabled {
    background: var(--tint);
  }
  .visual {
    padding: 14px 22px;
    min-height: 320px;
    display: flex;
    flex-direction: column;
    justify-content: center;
    flex: 1;
  }
  .variables {
    flex-wrap: wrap;
    min-height: 51px;
    padding: 10px 20px;
    border-top: 1px solid var(--border);
    font-size: 13px;
    color: var(--muted);
  }
  .variables code {
    font-size: 12px;
    padding: 4px 8px;
    border-radius: 6px;
    background: var(--soft);
    overflow-wrap: anywhere;
  }
  b {
    color: var(--accent);
  }
  .status {
    padding: 13px 20px;
    background: var(--tint);
    display: flex;
    align-items: baseline;
    gap: 12px;
    min-height: 70px;
    font-size: 14px;
  }
  .status b {
    white-space: nowrap;
    font-size: 13px;
  }
  .status.finish,
  .status.check {
    background: color-mix(in srgb, var(--green) 9%, var(--surface));
  }
  .finish b,
  .check b {
    color: var(--green);
  }
  .status.error {
    background: color-mix(in srgb, var(--red) 10%, var(--surface));
  }
  .error b,
  [role='alert'] {
    color: var(--red);
  }
  .lesson,
  .notice {
    padding: 20px 23px;
    margin-top: 18px;
    gap: 16px;
  }
  .about {
    flex: 1;
    min-width: min(100%, 360px);
  }
  .lesson p,
  dialog p {
    font-size: 14px;
    line-height: 1.75;
    color: var(--muted);
  }
  .lesson p {
    margin-top: 8px;
  }
  .notice {
    margin: 15px 0;
  }
  .options,
  input {
    margin: 18px 0;
  }
  dialog p + .btn {
    margin-top: 18px;
  }
  input {
    width: 100%;
    padding: 12px;
    border-radius: 10px;
    border: 1px solid var(--border);
    background: var(--soft);
    font-size: 14px;
  }
  @media (max-width: 880px) {
    .workspace {
      grid-template-columns: 1fr;
    }
    .lesson {
      margin-top: 15px;
    }
  }
  @media (max-width: 620px) {
    .heading {
      margin-bottom: 16px;
      gap: 12px;
    }
    .actions {
      gap: 7px;
    }
    .actions .btn {
      font-size: 12px;
      gap: 6px;
    }
    .visual {
      min-height: 230px;
      padding: 10px 12px;
    }
    header {
      padding: 7px 12px;
      gap: 6px;
    }
    .variables {
      padding: 9px 12px;
      gap: 6px;
    }
    .exercise,
    .target {
      font-size: 11px;
      padding: 6px;
    }
    .status {
      padding: 11px 13px;
      gap: 4px;
      flex-direction: column;
      font-size: 13px;
      min-height: 85px;
    }
    .complexity {
      font-size: 12px;
    }
  }

  @media (min-width: 881px) and (max-height: 860px) {
    .heading {
      margin: 4px 0 12px;
    }
    h1 {
      font-size: 26px;
    }
    .complexity {
      margin-top: 3px;
    }
    .visual {
      min-height: 220px;
      padding: 8px 18px;
    }
    .status {
      padding: 9px 16px;
      min-height: 62px;
    }
    .variables {
      padding: 7px 16px;
      min-height: 43px;
    }
    header {
      min-height: 46px;
      padding-block: 6px;
    }
  }
  @media (max-width: 420px) {
    .variables {
      min-height: 66px;
      gap: 4px 6px;
    }
    .variables code {
      font-size: 11px;
      padding: 3px 6px;
    }
    .status {
      min-height: 102px;
    }
    .heading {
      gap: 10px;
    }
  }

  .fast :global(.bar) {
    transition: none !important;
  }
</style>
