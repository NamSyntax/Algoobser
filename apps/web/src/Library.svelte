<script lang="ts">
  import { Bookmark, Search, X, SearchX, LayoutGrid, ArrowDownWideNarrow, History } from '@lucide/svelte'
  import Hero from './Hero.svelte'
  import Thumbnail from './Thumbnail.svelte'
  import { lookup, normalize, ordered } from './catalog'
  import { categories, type Category } from './types'
  let {
    route,
    saved,
    recent,
    toggle,
  }: { route: string; saved: string[]; recent: string[]; toggle: (key: string) => void } = $props()
  let category = $state<Category | ''>('')
  let query = $state('')
  let search: HTMLInputElement
  let alphabetical = $state(false)
  const title = $derived(
    route === 'saved' ? 'Đã lưu' : route === 'recent' ? 'Đã xem gần đây' : 'Thư viện thuật toán',
  )
  const list = $derived.by(() => {
    const terms = normalize(query).split(/\s+/)
    let found = ordered.filter(
      (l) =>
        (route === 'recent' ? recent.includes(l.id) : route === 'saved' ? saved.includes(l.id) : true) &&
        (!category || l.category === category) &&
        terms.every((q) => lookup.get(l.id)?.includes(q)),
    )
    if (alphabetical) found.sort((a, b) => a.name.localeCompare(b.name))
    else if (route === 'recent') found.sort((a, b) => recent.indexOf(a.id) - recent.indexOf(b.id))
    return found
  })
  function clear() {
    query = ''
    category = ''
  }
  export function focusSearch() {
    search?.focus()
    search?.select()
  }
  const chips = [['', 'Tất cả'], ...Object.entries(categories)] as [Category | '', string][]
</script>

{#if !route}
  <Hero lessons={ordered} />
{/if}
<div class="toolbar">
  <h1>{title}<span aria-live="polite">{list.length}</span></h1>
  <div class="tools">
    <div class="query">
      <Search size={18} />
      <input
        bind:this={search}
        aria-label="Tìm thuật toán"
        placeholder="Tìm thuật toán..."
        maxlength="100"
        bind:value={query}
        onkeydown={(e) => {
          if (e.key === 'Escape') {
            query = ''
            search.blur()
          }
        }}
      />
      {#if query}
        <button
          class="icon"
          aria-label="Xóa từ khóa"
          onclick={() => {
            query = ''
            search.focus()
          }}
        >
          <X size={16} />
        </button>
      {:else}<kbd>/</kbd>{/if}
    </div>
    <button
      class={['btn', { alpha: alphabetical }]}
      aria-label="Sắp xếp theo tên"
      title={alphabetical ? 'Xem theo gợi ý' : 'Sắp xếp theo tên A–Z'}
      aria-pressed={alphabetical}
      onclick={() => (alphabetical = !alphabetical)}
    >
      <ArrowDownWideNarrow size={18} /><span>
        {alphabetical ? 'A–Z' : route === 'recent' ? 'Mới xem' : 'Gợi ý'}
      </span>
    </button>
  </div>
</div>
<div class="filters" role="group" aria-label="Nhóm thuật toán">
  {#each chips as [key, label]}
    <button aria-pressed={category === key} onclick={() => (category = key)}>
      {#if !key}<LayoutGrid size={15} />{:else}<i class={key}></i>{/if}
      {label}
    </button>
  {/each}
</div>
<section class="grid" aria-label={title}>
  {#each list as lesson (lesson.id)}
    {const pinned = $derived(saved.includes(lesson.id))}
    <article class={['lesson-card', 'pane', lesson.category]}>
      <a href={'#/' + lesson.id} aria-label={'Mở ' + lesson.name}>
        <div class="preview"><Thumbnail {lesson} /></div>
        <div class="body">
          <div class="tags"><span>{categories[lesson.category]}</span><code>{lesson.time}</code></div>
          <h2>{lesson.name}</h2>
          <p>{lesson.summary}</p>
        </div>
      </a>
      <button
        class={['pin', 'icon', { pinned }]}
        aria-label={(pinned ? 'Bỏ lưu ' : 'Lưu ') + lesson.name}
        aria-pressed={pinned}
        title={pinned ? 'Bỏ lưu' : 'Lưu thuật toán'}
        onclick={() => toggle(lesson.id)}
      >
        <Bookmark size={17} fill={pinned ? 'currentColor' : 'none'} />
      </button>
    </article>
  {/each}
</section>
{#if !list.length}
  <section class="empty pane">
    {#if category || query}
      <SearchX size={36} />
      <h2>Không có kết quả phù hợp</h2>
      <button class="btn" onclick={clear}>Xóa bộ lọc</button>
    {:else}
      {#if route === 'saved'}<Bookmark size={36} />{:else}<History size={36} />{/if}
      <h2>{route === 'saved' ? 'Bạn chưa lưu thuật toán nào' : 'Chưa có lịch sử xem'}</h2>
      <p>
        {route === 'saved'
          ? 'Dùng nút đánh dấu trên mỗi thẻ để lưu lại bài học.'
          : 'Các bài đã mở sẽ được lưu trên thiết bị này.'}
      </p>
      <a class="btn" href="#/">Khám phá thư viện</a>
    {/if}
  </section>
{/if}

<style>
  .toolbar,
  .tools,
  .filters,
  .filters button,
  .query,
  h1,
  .tags {
    display: flex;
    align-items: center;
  }
  .toolbar {
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
    margin: 34px 0 19px;
  }
  .toolbar:first-child {
    margin-top: 10px;
  }
  h1 {
    font-size: 26px;
    font-weight: 800;
    gap: 12px;
  }
  h1 span {
    font-size: 14px;
    color: var(--accent);
    background: var(--tint);
    font-weight: 750;
    letter-spacing: 0;
    border-radius: 9px;
    padding: 4px 10px;
  }
  .tools {
    gap: 10px;
  }
  .tools .btn {
    min-height: 43px;
    color: var(--muted);
    font-weight: 600;
  }
  .tools .alpha {
    color: var(--accent);
    background: var(--tint);
  }
  .query {
    width: clamp(255px, 23vw, 340px);
    height: 43px;
    border-radius: 11px;
    background: var(--surface);
    border: 1px solid var(--border);
    color: var(--muted);
    padding: 0 11px 0 14px;
    gap: 10px;
  }
  .query:focus-within {
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--tint);
  }
  input {
    font-size: 14px;
    color: var(--ink);
    border: 0;
    outline: none;
    width: 100%;
    min-width: 0;
    background: none;
    padding: 0;
  }
  input::placeholder {
    color: var(--muted);
  }
  .filters {
    gap: 9px;
    flex-wrap: wrap;
    margin-bottom: 24px;
  }
  .filters button {
    gap: 8px;
    padding: 9px 16px;
    border-radius: 24px;
    font-weight: 650;
    font-size: 13px;
    color: var(--muted);
    border: 1px solid var(--border);
    background: var(--surface);
  }
  .filters button:hover {
    background: var(--tint);
    color: var(--accent);
  }
  .filters button[aria-pressed='true'] {
    background: var(--solid);
    color: white;
    border-color: var(--solid);
  }
  .filters i {
    border-radius: 50%;
    width: 8px;
    height: 8px;
    background: var(--paint);
  }
  .filters [aria-pressed='true'] i {
    background: currentColor;
  }
  .sort {
    --paint: #7958f2;
    --tone: var(--accent);
  }
  .search {
    --paint: #ec932d;
    --tone: var(--orange);
  }
  .graph {
    --paint: #10b698;
    --tone: var(--green);
  }
  .dp {
    --paint: #e35791;
    --tone: light-dark(#bf3576, #ff91c3);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 20px;
  }
  .lesson-card {
    position: relative;
    overflow: hidden;
    transition:
      transform 0.2s,
      box-shadow 0.2s,
      border-color 0.2s;
  }
  .lesson-card:hover,
  .lesson-card:focus-within {
    transform: translateY(-3px);
    border-color: color-mix(in srgb, var(--paint), var(--border) 58%);
    box-shadow: 0 7px 23px #29185c12;
  }
  .lesson-card a {
    display: flex;
    flex-direction: column;
    height: 100%;
  }
  .lesson-card a:focus-visible {
    outline-offset: -3px;
    border-radius: 16px;
  }
  .preview {
    position: relative;
    display: grid;
    place-items: center;
    height: 128px;
    color: var(--paint);
    background-color: color-mix(in srgb, var(--paint) 9%, var(--surface));
    background-image: radial-gradient(
      color-mix(in srgb, var(--paint) 14%, transparent) 0.85px,
      transparent 0.85px
    );
    background-size: 14px 14px;
  }
  .pin {
    position: absolute;
    top: 10px;
    right: 10px;
    width: 32px;
    height: 32px;
    background: color-mix(in srgb, var(--surface) 88%, transparent);
    border-radius: 9px;
  }
  .pin.pinned,
  .pin:hover:not(:disabled) {
    color: var(--accent);
    background: var(--surface);
  }
  .body {
    padding: 17px 18px 20px;
  }
  .tags {
    justify-content: space-between;
    gap: 4px;
    flex-wrap: wrap;
  }
  .tags span {
    font-size: 12px;
    color: var(--tone);
    font-weight: 750;
  }
  code {
    font-size: 12px;
    color: var(--muted);
  }
  h2 {
    font-size: 19px;
    font-weight: 780;
    letter-spacing: -0.028em;
    margin: 8px 0;
  }
  p {
    font-size: 13px;
    color: var(--muted);
    line-height: 1.7;
  }
  .empty {
    padding: 56px 15px;
    display: grid;
    justify-items: center;
    text-align: center;
    gap: 8px;
  }
  .empty :global(svg) {
    color: var(--accent);
  }
  .empty .btn {
    margin-top: 10px;
  }
  @media (max-width: 1120px) {
    .grid {
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 16px;
    }
  }
  @media (max-width: 850px) {
    .grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
    .filters button {
      padding: 8px 12px;
    }
    .tools .btn span {
      display: none;
    }
  }
  @media (max-width: 720px) {
    .toolbar {
      margin: 24px 0 14px;
    }
    h1 {
      font-size: 22px;
    }
    .tools {
      width: 100%;
    }
    .query {
      flex: 1;
      width: auto;
    }
    .filters {
      gap: 7px;
      margin-bottom: 16px;
    }
    .filters button {
      font-size: 12px;
      padding: 7px 10px;
    }
    .body {
      padding: 14px;
    }
    h2 {
      font-size: 17px;
    }
    .preview {
      height: 110px;
    }
    kbd {
      display: none;
    }
  }
  @media (max-width: 540px) {
    .grid {
      grid-template-columns: minmax(0, 1fr);
      gap: 14px;
    }
    .body {
      padding: 14px 18px 16px;
    }
    .pin {
      width: 38px;
      height: 38px;
    }
    h2 {
      font-size: 19px;
      margin: 5px 0;
    }
  }
</style>
