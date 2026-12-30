<script lang="ts">
  import { Bookmark, LibraryBig, History, Keyboard, Moon, Sun, X } from '@lucide/svelte'
  import Library from './Library.svelte'
  import { findLesson, loadList, store } from './catalog'

  const nav = [
    { slug: '', name: 'Thư viện', icon: LibraryBig },
    { slug: 'saved', name: 'Đã lưu', icon: Bookmark },
    { slug: 'recent', name: 'Gần đây', icon: History },
  ]
  let hash = $state(location.hash)
  const route = $derived(hash.slice(2).split('?')[0])
  const lesson = $derived(findLesson(route))
  let saved = $state(loadList('saved'))
  let recent = $state(loadList('recent'))
  let dark = $state(document.documentElement.dataset.theme === 'dark')
  let guide: HTMLDialogElement
  let library = $state<Library>()
  let libraryPage = $state('')
  let lastScroll = 0

  $effect(() => {
    document.title = (lesson?.name ?? 'Thư viện thuật toán') + ' · Algoobser'
    if (lesson) {
      const id = lesson.id
      const ids = [id, ...loadList('recent').filter((key) => key !== id)].slice(0, 15)
      recent = ids
      store('recent', JSON.stringify(ids))
    } else {
      libraryPage = route
    }
  })
  function navigate() {
    const previous = !!lesson
    if (!previous) lastScroll = window.scrollY
    hash = location.hash
    const restore = previous && !lesson && route === libraryPage
    requestAnimationFrame(() => window.scrollTo({ top: restore ? lastScroll : 0 }))
  }
  function toggle(id: string) {
    saved = saved.includes(id) ? saved.filter((key) => key !== id) : [id, ...saved]
    store('saved', JSON.stringify(saved))
  }
  function theme() {
    dark = !dark
    const value = dark ? 'dark' : 'light'
    document.documentElement.dataset.theme = value
    store('theme', value)
  }
  function shortcut(e: KeyboardEvent) {
    if (
      e.ctrlKey ||
      e.metaKey ||
      e.altKey ||
      document.querySelector('dialog[open]') ||
      (e.target instanceof HTMLElement && e.target.matches('input,select,textarea,[contenteditable]'))
    )
      return
    if (e.key === '?') {
      e.preventDefault()
      guide.showModal()
    }
    if (e.key === '/' && !lesson) {
      e.preventDefault()
      library?.focusSearch()
    }
  }
</script>

<svelte:window onhashchange={navigate} onkeydown={shortcut} />
<header class={{ compact: !!lesson }}>
  <div class="wrap bar">
    <a class="brand" href="#/" aria-label="Algoobser · Trang chủ">
      <img src="./mark.svg" width="36" height="36" alt="" />Algoobser
    </a>
    <nav aria-label="Điều hướng chính">
      {#each nav as item}
        <a
          href={'#/' + item.slug}
          aria-label={item.name}
          aria-current={route === item.slug ? 'page' : undefined}
        >
          <item.icon size={18} /><span>{item.name}</span>
        </a>
      {/each}
    </nav>
    <div class="actions">
      <button
        class="icon keys"
        title="Phím tắt (?)"
        aria-label="Phím tắt"
        onclick={() => guide.showModal()}
      >
        <Keyboard size={20} />
      </button>
      <button
        class="icon"
        title="Đổi giao diện"
        aria-label={dark ? 'Chế độ sáng' : 'Chế độ tối'}
        onclick={theme}
      >
        {#if dark}<Sun size={20} />{:else}<Moon size={19} />{/if}
      </button>
    </div>
  </div>
</header>
<main class={['wrap', { compact: !!lesson }]}>
  <div hidden={!!lesson}>
    {#key libraryPage}
      <Library bind:this={library} route={libraryPage} {saved} {recent} {toggle} />
    {/key}
  </div>
  {#if lesson}
    {#key hash}
      {#await import('./Studio.svelte')}
        <p role="status">Đang mở bài…</p>
      {:then mod}
        <mod.default {lesson} {hash} back={libraryPage} saved={saved.includes(lesson.id)} {toggle} />
      {:catch}
        <p role="alert">Không tải được bài. Vui lòng tải lại trang.</p>
      {/await}
    {/key}
  {:else if !nav.some((item) => item.slug === route)}
    <a href="#/" class="btn">Về trang chủ</a>
  {/if}
</main>
<dialog bind:this={guide} aria-label="Phím tắt">
  <div class="dialog-title">
    <h2>Phím tắt</h2>
    <button class="icon" aria-label="Đóng" onclick={() => guide.close()}><X size={18} /></button>
  </div>
  {#each [['Tìm trong thư viện', '/'], ['Xem phím tắt', '?'], ['Chạy hoặc tạm dừng', 'Space'], ['Lùi hoặc tiến một bước', '←', '→'], ['Về đầu hoặc cuối', 'Home', 'End'], ['Đóng hộp thoại', 'Esc']] as row}
    <div class="binding">
      <span>{row[0]}</span>{#each row.slice(1) as key}<kbd>{key}</kbd>{/each}
    </div>
  {/each}
</dialog>

<style>
  header {
    background: var(--surface);
    border-bottom: 1px solid var(--border);
  }
  .bar,
  .brand,
  nav,
  nav a,
  .actions,
  .binding {
    display: flex;
    align-items: center;
  }
  .bar {
    height: 72px;
    gap: clamp(22px, 5vw, 76px);
  }
  .brand {
    font-size: 22px;
    font-weight: 800;
    letter-spacing: -0.055em;
    gap: 9px;
  }
  nav {
    height: 100%;
    gap: 31px;
  }
  nav a {
    position: relative;
    height: 100%;
    font-size: 14px;
    font-weight: 650;
    gap: 8px;
    color: var(--muted);
    white-space: nowrap;
  }
  nav a[aria-current],
  nav a:hover {
    color: var(--accent);
  }
  nav a[aria-current]::after {
    position: absolute;
    content: '';
    height: 3px;
    inset: auto 0 0;
    border-radius: 3px 3px 0 0;
    background: var(--accent);
  }
  .actions {
    margin-left: auto;
    gap: 8px;
  }
  .actions button {
    border: 1px solid var(--border);
    color: var(--ink);
    border-radius: 11px;
  }
  .binding {
    gap: 8px;
    font-size: 14px;
    border-top: 1px solid var(--border);
    padding: 12px 0;
  }
  .binding span {
    flex: 1;
  }
  main {
    padding: 30px 0 58px;
  }
  @media (max-width: 760px) {
    .bar {
      height: 62px;
      gap: 18px;
    }
    nav {
      gap: 15px;
    }
    nav a {
      font-size: 13px;
      gap: 5px;
    }
    .brand {
      font-size: 19px;
    }
    .brand img {
      width: 31px;
      height: 31px;
    }
    .actions {
      gap: 4px;
    }
    .actions button {
      border: 0;
    }
    main {
      padding-top: 17px;
    }
  }
  @media (max-width: 670px) {
    nav {
      margin-left: auto;
      gap: 0;
    }
    nav a {
      justify-content: center;
      width: 40px;
    }
    nav a[aria-current]::after {
      inset-inline: 6px;
    }
    nav span,
    .keys {
      display: none;
    }
    .bar {
      gap: 3px;
    }
    .actions {
      margin-left: 0;
    }
  }
  @media (max-width: 360px) {
    .brand {
      font-size: 17px;
      gap: 4px;
    }
    nav a {
      width: 35px;
    }
  }

  @media (min-width: 881px) and (max-height: 860px) {
    .compact .bar {
      height: 56px;
    }
    main.compact {
      padding-top: 12px;
    }
  }
</style>
