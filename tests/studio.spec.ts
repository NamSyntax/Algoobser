import { expect, test, type Page } from '@playwright/test'
import catalog from '../apps/web/src/wasm/catalog.json' with { type: 'json' }

const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true })
const seek = (page: Page) => page.getByRole('slider', { name: 'Tua đến bước' })
const step = (page: Page) => page.locator('.stage .status')
const values = (page: Page) =>
  page
    .locator('.indices div')
    .evaluateAll((items) => items.map((item) => Number(item.getAttribute('aria-label')?.split(' ').at(-1))))
const input = (page: Page) => page.getByRole('dialog').getByRole('textbox')

test('library loads on its own, supports search, favorites, recents and theme', async ({ page }) => {
  const wasm: string[] = []
  page.on('request', (r) => {
    if (r.url().endsWith('.wasm')) wasm.push(r.url())
  })
  await page.goto('/')
  const cards = page.locator('article:visible')
  await expect(cards).toHaveCount(30)
  await button(page, 'Gợi ý tiếp').click()
  await expect(page.getByRole('heading', { name: 'Dijkstra' }).first()).toBeVisible()
  await button(page, 'Đồ thị').click()
  await expect(cards).toHaveCount(8)
  await button(page, 'Tất cả').click()
  await page.keyboard.press('/')
  await page.keyboard.type('nhi phan')
  await expect(page.getByRole('link', { name: 'Mở Binary Search' })).toBeVisible()
  await expect(cards).toHaveCount(2)
  await button(page, 'Lưu Binary Search').click()
  await page.getByRole('link', { name: 'Đã lưu' }).click()
  await expect(cards).toHaveCount(1)
  expect(wasm).toEqual([])
  await cards.first().getByRole('link').click()
  await expect(seek(page)).toBeVisible()
  expect(wasm.length).toBe(1)
  await page.getByRole('link', { name: 'Gần đây' }).click()
  await expect(cards).toHaveCount(1)
  await button(page, 'Chế độ tối').click()
  await page.reload()
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark')
  await expect(button(page, 'Bỏ lưu Binary Search')).toBeVisible()
})

for (const category of ['sort', 'search', 'graph', 'dp']) {
  test('play each ' + category + ' lesson to its final frame', async ({ page }) => {
    const errors: string[] = []
    page.on('pageerror', (e) => errors.push(e.message))
    for (const lesson of catalog.filter((item) => item.category === category)) {
      await page.goto('/#/' + lesson.id)
      await expect(page.locator('main h1:visible')).toHaveText(lesson.name)
      await expect(seek(page)).toHaveValue('0')
      await button(page, 'Tiến một bước').click()
      await expect(seek(page)).toHaveValue('1')
      await expect(page.locator('.source [aria-current=step]')).toHaveCount(1)
      await button(page, 'Về cuối').click()
      await expect(step(page)).toContainText('Hoàn tất')
      if (category === 'sort') expect(await values(page)).toEqual([...lesson.input].sort((a, b) => a - b))
      await button(page, 'Về đầu').click()
      await expect(seek(page)).toHaveValue('0')
      await expect(page.getByRole('alert')).toHaveCount(0)
    }
    expect(errors).toEqual([])
  })
}

test('edit, predict, change speed, seek by source and restore a shared step', async ({ page }) => {
  await page.goto('/#/bubble-sort')
  await button(page, 'Chỉnh dữ liệu').click()
  await input(page).fill('3,z')
  await button(page, 'Áp dụng').click()
  await expect(page.getByRole('alert')).toBeVisible()
  await input(page).fill('3, -1 0 3')
  await button(page, 'Áp dụng').click()
  await expect.poll(() => values(page)).toEqual([3, -1, 0, 3])
  await button(page, 'Dự đoán bước tiếp').click()
  await page.getByRole('dialog').locator('.options button').first().click()
  await button(page, 'Xem bước tiếp').click()
  await expect(seek(page)).toHaveValue('1')
  await page.locator('.source button.line').last().click()
  await expect(step(page)).toContainText('Hoàn tất')
  await page.getByLabel('Tốc độ phát').selectOption({ label: '16×' })
  await button(page, 'Phát lại').click()
  await expect(step(page)).toContainText('Hoàn tất')
  await page.keyboard.press('Home')
  await page.keyboard.press('ArrowRight')
  await page.keyboard.press('ArrowRight')
  await expect(seek(page)).toHaveValue('2')
  const original = await values(page)
  await button(page, 'Chia sẻ').click()
  const url = await page.getByLabel('Liên kết').inputValue()
  const next = await page.context().newPage()
  await next.goto(url)
  await expect(seek(next)).toHaveValue('2')
  expect(await values(next)).toEqual(original)
  await button(next, 'Về đầu').click()
  expect(await values(next)).toEqual([3, -1, 0, 3])
})

test('diagnose partition error and fix the same input', async ({ page }) => {
  await page.goto('/#/quick-sort')
  await button(page, 'Chỉnh dữ liệu').click()
  await input(page).fill('7, 2, 5, 3, 4')
  await button(page, 'Áp dụng').click()
  await expect.poll(() => values(page)).toEqual([7, 2, 5, 3, 4])
  await button(page, 'Thử bản lỗi').click()
  await expect(step(page)).toContainText('Phát hiện lỗi')
  expect(await values(page)).toEqual([2, 4, 5, 3, 7])
  await button(page, 'Tới dòng gây lỗi').click()
  await expect(page.locator('.source [aria-current=step]')).toContainText('req.bug')
  await button(page, 'Sửa thành end = p').click()
  await expect(step(page)).toContainText('Phân hoạch đúng')
  expect(await values(page)).toEqual([2, 3, 4, 7, 5])
  await expect(page.getByRole('region', { name: 'Đối chiếu sau khi sửa' })).toBeVisible()
})

test('binary search progress check has a counterexample', async ({ page }) => {
  await page.goto('/#/binary-search')
  await button(page, 'Thử bản lỗi').click()
  await button(page, 'Thử phản ví dụ').click()
  await expect(step(page)).toContainText('không thu hẹp')
  await button(page, 'Sửa thành lo = mid + 1').click()
  await expect(step(page)).toContainText('không chứa')
})

test('edit graph edge costs and DP capacities on mobile', async ({ page }) => {
  await page.setViewportSize({ width: 350, height: 790 })
  await page.goto('/#/dijkstra')
  await button(page, 'Chỉnh dữ liệu').click()
  const numbers = page.getByRole('spinbutton')
  await expect(numbers).toHaveCount(11)
  await numbers.nth(0).fill('0')
  await numbers.nth(1).fill('0')
  await button(page, 'Áp dụng').click()
  await button(page, 'Về cuối').click()
  await expect(step(page)).toContainText(/không có|không tới|không thể/i)
  await page.goto('/#/knapsack')
  await button(page, 'Chỉnh dữ liệu').click()
  await numbers.first().fill('0')
  await button(page, 'Áp dụng').click()
  await button(page, 'Về cuối').click()
  await expect(step(page)).toContainText('0')
  await button(page, 'Mở rộng mã nguồn').click()
  await expect(page.getByRole('dialog')).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(page.getByRole('dialog')).toHaveCount(0)
})

test('narrow views fit without page-level horizontal scrolling', async ({ page }) => {
  await page.setViewportSize({ width: 320, height: 760 })
  for (const id of [
    '',
    'binary-search',
    'quick-sort',
    'coin-change',
    'bellman-ford',
    'lis',
    'edit-distance',
    'bfs',
  ]) {
    await page.goto('/#/' + id)
    if (id) {
      await expect(seek(page)).toBeVisible()
      await button(page, 'Về cuối').click()
      await expect(step(page)).toContainText('Hoàn tất')
    } else await expect(page.locator('article:visible')).toHaveCount(30)
    await page.evaluate(() => document.fonts.ready)
    expect(await page.evaluate(() => document.documentElement.scrollWidth), id).toBeLessThanOrEqual(320)
  }
})

test('invalid shared trace can recover with the sample', async ({ page }) => {
  await page.goto('/#/quick-sort?v=1&a=3,2&t=0&s=99999&b=0')
  await expect(page.getByRole('alert')).toBeVisible()
  await button(page, 'Tải dữ liệu mẫu').click()
  await expect(seek(page)).toHaveValue('0')
})

test('laptop transport stays in view and long negative keys remain legible', async ({ page }) => {
  await page.setViewportSize({ width: 1366, height: 768 })
  for (const id of ['dijkstra', 'bfs', 'knapsack', 'quick-sort']) {
    await page.goto('/#/' + id)
    const play = button(page, 'Phát')
    await expect(play).toBeVisible()
    const rect = await play.boundingBox()
    expect(rect!.y + rect!.height, id).toBeLessThanOrEqual(768)
  }
  await button(page, 'Chỉnh dữ liệu').click()
  await input(page).fill(Array(32).fill('-99').join(','))
  await button(page, 'Áp dụng').click()
  const labels = page.locator('.bar strong')
  await expect(labels).toHaveCount(32)
  const overlap = await labels.evaluateAll((ns) => {
    const boxes = ns.map((n) => n.getBoundingClientRect())
    return boxes.some((b, i) => i > 0 && boxes[i - 1].right > b.left)
  })
  expect(overlap).toBe(false)
})
