<script lang="ts">
  import { Bug, CornerUpLeft, ArrowRight } from '@lucide/svelte'
  import type { Player } from './player.svelte'
  import type { Lesson } from './types'
  import { errorSite } from './run'
  let { player: p, lesson }: { player: Player; lesson: Lesson } = $props()
  const binary = $derived(lesson.id === 'binary-search')
  const failed = $derived(p.recording?.frames.at(-1)?.kind === 'error')
  const cause = $derived(p.recording ? errorSite(p.recording) : -1)
  function fix() {
    if (!p.request || !p.recording) return
    const req = { ...p.request, bug: false }
    p.load(req, failed ? 'fix' : 'end')
  }
</script>

{#if p.request?.bug}
  <section class="exercise pane">
    <h3><Bug size={17} /> Tìm lỗi · {binary ? 'Cận trái không tiến' : 'Bỏ sót phần tử'}</h3>
    <p>{failed ? lesson.bug : 'Đầu vào này chưa làm lộ lỗi. ' + lesson.bug}</p>
    <div class="actions">
      {#if failed}
        <button class="btn" onclick={() => p.seek(p.pos === cause ? p.last : cause)}>
          <CornerUpLeft size={15} />{p.pos === cause ? 'Tới lúc phát hiện' : 'Tới dòng gây lỗi'}
        </button>
      {:else}
        <button
          class="btn"
          onclick={() =>
            p.load({ ...p.request!, input: binary ? [1, 2] : [3, 4], target: binary ? 3 : 0 }, 'end')}
        >
          Thử phản ví dụ
        </button>
      {/if}
      <button class="btn primary" onclick={fix}>
        Sửa thành {binary ? 'lo = mid + 1' : 'end = p'}
        <ArrowRight size={16} />
      </button>
    </div>
  </section>
{:else if p.correction && p.pos === p.correction.at}
  <section class="exercise pane fixed" aria-label="Đối chiếu sau khi sửa">
    <h3><ArrowRight size={16} />{binary ? 'Đã loại vị trí vừa xét' : 'Cùng lần phân hoạch'}</h3>
    {#if binary}
      <p>Trước khi sửa, hai cận không thay đổi. Bản sửa đã thu hẹp khoảng tìm kiếm đến khi rỗng.</p>
    {:else}
      <div class="pairs">
        {#each [p.correction.before, p.correction.after] as f, i}
          <div>
            <span>{i === 0 ? 'Trước' : 'Sau'}</span>
            {#each f.values as value, k}
              <code class={{ changed: p.correction.before.values[k] !== p.correction.after.values[k] }}>
                {value}
              </code>
            {/each}
          </div>
        {/each}
      </div>
    {/if}
    <button class="btn" onclick={() => (p.correction = undefined)}>Đóng đối chiếu</button>
  </section>
{/if}

<style>
  .exercise.fixed {
    border-color: color-mix(in srgb, var(--green) 45%, var(--border));
  }
  .fixed h3 {
    color: var(--green);
  }
  .fixed button {
    grid-column: 2;
    grid-row: 1/3;
    align-self: center;
  }
  .pairs {
    grid-column: 1;
    display: grid;
    gap: 5px;
    margin-top: 6px;
  }
  .pairs div {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 4px;
  }
  .pairs span {
    min-width: 44px;
    font-size: 12px;
    color: var(--muted);
  }
  .pairs code {
    font-size: 13px;
    line-height: 23px;
    min-width: 24px;
    padding-inline: 4px;
    text-align: center;
    background: var(--soft);
    border-radius: 6px;
  }
  .pairs .changed {
    background: color-mix(in srgb, var(--red) 12%, var(--surface));
    color: var(--red);
    font-weight: 700;
  }
  .pairs div + div .changed {
    background: color-mix(in srgb, var(--green) 12%, var(--surface));
    color: var(--green);
  }
  .exercise {
    margin-bottom: 16px;
    padding: 16px 20px;
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 5px 15px;
    border-color: color-mix(in srgb, var(--orange) 45%, var(--border));
  }
  h3,
  .actions {
    display: flex;
    align-items: center;
    gap: 9px;
    flex-wrap: wrap;
  }
  h3 {
    color: var(--orange);
    font-size: 15px;
  }
  p {
    grid-column: 1;
    color: var(--muted);
    font-size: 13px;
  }
  .actions {
    grid-column: 2;
    grid-row: 1/3;
  }
  .btn {
    font-size: 13px;
  }
  @media (max-width: 960px) {
    .exercise.fixed {
      border-color: color-mix(in srgb, var(--green) 45%, var(--border));
    }
    .fixed h3 {
      color: var(--green);
    }
    .fixed button {
      grid-column: 2;
      grid-row: 1/3;
      align-self: center;
    }
    .pairs {
      grid-column: 1;
      display: grid;
      gap: 5px;
      margin-top: 6px;
    }
    .pairs div {
      display: flex;
      align-items: center;
      flex-wrap: wrap;
      gap: 4px;
    }
    .pairs span {
      min-width: 44px;
      font-size: 12px;
      color: var(--muted);
    }
    .pairs code {
      font-size: 13px;
      line-height: 23px;
      min-width: 24px;
      padding-inline: 4px;
      text-align: center;
      background: var(--soft);
      border-radius: 6px;
    }
    .pairs .changed {
      background: color-mix(in srgb, var(--red) 12%, var(--surface));
      color: var(--red);
      font-weight: 700;
    }
    .pairs div + div .changed {
      background: color-mix(in srgb, var(--green) 12%, var(--surface));
      color: var(--green);
    }
    .exercise {
      display: flex;
      flex-direction: column;
    }
    .actions {
      margin-top: 8px;
    }
  }
</style>
